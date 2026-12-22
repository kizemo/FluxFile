// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use serde::Serialize;
use tokio_util::sync::CancellationToken;

use super::approvals::authorize_write;
use super::auth;
use super::permission::AgentMode;
use super::tools::AlphaMcpServer;
use super::MCP_RUNTIME;

/// MCP 端口区间。
///
/// 刻意**不用** `lan_share` 的 `HTTP_DEFAULT_PORT = 80`：Windows 上绑 80 要管理员权限，
/// 而且会和 LAN 共享撞车。这里取 LAN 共享区间（55000–55999）的一个子段。
pub const MCP_PORT_RANGE_START: u16 = 55100;
pub const MCP_PORT_RANGE_END: u16 = 55199;

/// 一个客户端「算还连着」的观察窗口。
///
/// 这是估算而不是精确计数 —— stateless 传输下服务端拿不到「连接」这个概念，
/// 只能按「最近多久内有过请求的客户端指纹」推断。宁可少报也不要虚报：
/// 状态栏写「3 个 agent 已连接」而实际只有 1 个，会让人以为有人在动他的文件。
pub const CLIENT_ACTIVITY_WINDOW: Duration = Duration::from_secs(300);

/// 允许的 `Origin`。只放行本机 —— MCP Inspector 跑在 `http://localhost:6274`。
const ALLOWED_ORIGINS: &[&str] = &["http://localhost:*", "http://127.0.0.1:*"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    pub running: bool,
    pub mode: String,
    pub port: Option<u16>,
    pub endpoint: Option<String>,
    pub token: Option<String>,
    /// 本机还有请求活动的客户端数量（估算值，见 `CLIENT_ACTIVITY_WINDOW`）。
    pub active_clients: usize,
    pub total_requests: u64,
}

impl McpStatus {
    fn stopped(mode: AgentMode) -> Self {
        Self {
            running: false,
            mode: mode.as_str().to_string(),
            port: None,
            endpoint: None,
            token: None,
            active_clients: 0,
            total_requests: 0,
        }
    }
}

/// 客户端活动追踪。按 User-Agent 指纹去重。
#[derive(Default)]
struct ClientTracker {
    last_seen: std::collections::HashMap<String, Instant>,
    total_requests: u64,
}

impl ClientTracker {
    fn observe(&mut self, fingerprint: &str) {
        let now = Instant::now();
        self.total_requests += 1;
        self.last_seen.insert(fingerprint.to_string(), now);
        self.prune(now);
    }

    fn prune(&mut self, now: Instant) {
        self.last_seen
            .retain(|_, seen_at| now.duration_since(*seen_at) <= CLIENT_ACTIVITY_WINDOW);
    }

    fn snapshot(&mut self) -> (usize, u64) {
        self.prune(Instant::now());
        (self.last_seen.len(), self.total_requests)
    }
}

/// 单例：服务重启后计数不该归零，但也不能跨进程残留。
static CLIENT_TRACKER: once_cell::sync::Lazy<Arc<Mutex<ClientTracker>>> =
    once_cell::sync::Lazy::new(|| Arc::new(Mutex::new(ClientTracker::default())));

#[derive(Clone)]
struct ServerState {
    token: String,
    runtime: Arc<super::McpRuntime>,
}

struct ActiveServer {
    shutdown: CancellationToken,
    task: tokio::task::JoinHandle<()>,
    port: u16,
}

static ACTIVE_MCP_SERVER: once_cell::sync::Lazy<Arc<tokio::sync::Mutex<Option<ActiveServer>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(tokio::sync::Mutex::new(None)));

/// 在给定区间里找一个能绑定的端口。只在回环上试。
pub fn find_available_port_in_range(start: u16, end: u16) -> Result<u16, String> {
    for port in start..=end {
        if let Ok(listener) = std::net::TcpListener::bind(("127.0.0.1", port)) {
            let actual = listener
                .local_addr()
                .map_err(|error| format!("读取端口信息失败: {error}"))?
                .port();
            // 立刻 drop，真正 bind 时再抢一次。中间有极小的竞态窗口，
            // 真撞上了 start() 会报错、用户重试即可 —— 不值得引入端口预留机制。
            drop(listener);
            return Ok(actual);
        }
    }
    Err(format!("在端口区间 {start}-{end} 内找不到可用端口"))
}

/// 鉴权中间件：token 不对就 401。
///
/// 放在 rmcp 服务**之前**：不让未鉴权的请求进入协议层，也避免任何工具被执行。
async fn require_token(State(state): State<ServerState>, request: Request, next: Next) -> Response {
    let provided = auth::extract_bearer(request.headers())
        .or_else(|| auth::extract_query_token(request.uri().query()));
    let authorized = provided
        .as_deref()
        .is_some_and(|token| auth::token_matches(token, &state.token));

    if !authorized {
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({
                "error": "MCP 鉴权失败",
                "hint": "请把 FluxFile 设置页显示的 token 填进客户端配置的 Authorization: Bearer 头",
            })),
        )
            .into_response();
    }

    let fingerprint = request
        .headers()
        .get(axum::http::header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unknown")
        .to_string();
    if let Ok(mut tracker) = CLIENT_TRACKER.lock() {
        tracker.observe(&fingerprint);
    }

    next.run(request).await
}

fn build_router(runtime: Arc<super::McpRuntime>, token: String) -> axum::Router {
    let config = StreamableHttpServerConfig::default()
        // 2026-07-28 起是 stateless：不开 session 就没有 `Mcp-Session-Id` 要客户端回传。
        .with_legacy_session_mode(false)
        // 简单请求直接回 application/json；只有工具真的推通知时才退回 SSE。
        .with_json_response(true)
        .with_sse_keep_alive(None)
        // Host 默认只允许 localhost / 127.0.0.1 / ::1。
        .with_allowed_hosts(["localhost", "127.0.0.1", "::1"])
        .with_allowed_origins(ALLOWED_ORIGINS.iter().copied())
        .enforce_origin_validation();

    let service: StreamableHttpService<AlphaMcpServer, LocalSessionManager> =
        StreamableHttpService::new(
            {
                let runtime = runtime.clone();
                move || Ok(AlphaMcpServer::new(runtime.clone()))
            },
            Arc::new(LocalSessionManager::default()),
            config,
        );

    let state = ServerState { token, runtime };

    axum::Router::new()
        .nest_service("/mcp", service)
        .route("/api/v1/status", axum::routing::get(api_status))
        .route("/api/v1/commands", axum::routing::get(api_commands))
        .route("/api/v1/list", axum::routing::get(api_list))
        .route("/api/v1/search", axum::routing::get(api_search))
        .route("/api/v1/drives", axum::routing::get(api_drives))
        .route("/api/v1/devices", axum::routing::get(api_devices))
        .route("/api/v1/size", axum::routing::get(api_size))
        .route("/api/v1/favorites", axum::routing::get(api_favorites))
        .route("/api/v1/open", axum::routing::post(api_open))
        .route("/api/v1/copy", axum::routing::post(api_copy))
        .route("/api/v1/move", axum::routing::post(api_move))
        .fallback(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                "FluxFile 的 MCP 端点位于 /mcp；启动器 JSON 端点在 /api/v1/*",
            )
        })
        .layer(axum::middleware::from_fn_with_state(state.clone(), require_token))
        .with_state(state)
}

fn json_error(status: axum::http::StatusCode, payload: serde_json::Value) -> Response {
    (status, axum::Json(payload)).into_response()
}

fn read_only_denial(tool: &str, mode: AgentMode) -> serde_json::Value {
    super::permission::denial_payload(tool, "readOnly", mode)
}

async fn api_status(State(state): State<ServerState>) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_status", mode),
        );
    }

    axum::Json(serde_json::json!({
        "name": "FluxFile",
        "version": env!("CARGO_PKG_VERSION"),
        "mode": mode.as_str(),
        "endpoints": {
            "mcp": "/mcp",
            "api": "/api/v1",
            "list": "/api/v1/list",
            "search": "/api/v1/search",
            "drives": "/api/v1/drives",
            "devices": "/api/v1/devices",
            "size": "/api/v1/size",
            "favorites": "/api/v1/favorites",
            "copy": "/api/v1/copy",
            "move": "/api/v1/move",
        },
        "capabilities": {
            "read": true,
            "write": mode.allows_write(),
            "askEachTime": mode.requires_write_approval(),
            "commandTree": true,
            "drives": true,
            "devices": true,
            "directorySize": true,
            "favorites": true,
            "copy": mode.allows_write(),
            "move": mode.allows_write(),
        },
    }))
    .into_response()
}

async fn api_commands(State(state): State<ServerState>) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_commands", mode),
        );
    }

    let commands = state.runtime.command_tree();
    axum::Json(serde_json::json!({
        "count": commands.len(),
        "commands": commands,
    }))
    .into_response()
}

async fn api_drives(State(state): State<ServerState>) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_drives", mode),
        );
    }

    match tokio::task::spawn_blocking(crate::dir_reader::get_system_drives_blocking).await {
        Ok(Ok(drives)) => {
            let items: Vec<serde_json::Value> = drives
                .iter()
                .map(|drive| {
                    serde_json::json!({
                        "name": drive.name,
                        "path": drive.path,
                        "mountPoint": drive.mount_point,
                        "fileSystem": drive.file_system,
                        "driveType": drive.drive_type,
                        "totalSpace": drive.total_space,
                        "availableSpace": drive.available_space,
                        "usedSpace": drive.used_space,
                        "percentUsed": drive.percent_used,
                        "isRemovable": drive.is_removable,
                        "isMounted": drive.is_mounted,
                    })
                })
                .collect();
            axum::Json(serde_json::json!({
                "count": items.len(),
                "drives": items,
            }))
            .into_response()
        }
        Ok(Err(error)) => json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": error }),
        ),
        Err(error) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "error": format!("任务失败: {error}") }),
        ),
    }
}

async fn api_devices(State(state): State<ServerState>) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_devices", mode),
        );
    }

    match crate::dir_reader::get_mountable_devices() {
        Ok(devices) => {
            let items: Vec<serde_json::Value> = devices
                .iter()
                .map(|device| {
                    serde_json::json!({
                        "name": device.name,
                        "devicePath": device.device_path,
                        "fileSystem": device.file_system,
                        "size": device.size,
                    })
                })
                .collect();
            axum::Json(serde_json::json!({
                "count": items.len(),
                "devices": items,
            }))
            .into_response()
        }
        Err(error) => json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": error }),
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct SizeQuery {
    path: Option<String>,
}

async fn api_size(
    State(state): State<ServerState>,
    axum::extract::Query(query): axum::extract::Query<SizeQuery>,
) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_size", mode),
        );
    }

    let path = query.path.unwrap_or_default().trim().to_string();
    if path.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "path 不能为空" }),
        );
    }

    // 与 MCP get_directory_size 同源：走无事件发射的内部入口，带 120 秒上限。
    let result = crate::dir_size::get_dir_size_internal(path, Some(120_000)).await;
    axum::Json(serde_json::json!({
        "path": result.path,
        "size": result.size,
        "status": result.status,
        "fileCount": result.file_count,
        "dirCount": result.dir_count,
        "error": result.error,
        "timedOut": result.status == crate::dir_size::SizeStatus::Error && result.size == 0,
    }))
    .into_response()
}

async fn api_favorites(State(state): State<ServerState>) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_favorites", mode),
        );
    }

    let categories = state.runtime.favorites();
    let items: Vec<serde_json::Value> = categories
        .iter()
        .map(|category| {
            serde_json::json!({
                "id": category.id,
                "name": category.name,
                "items": category.items,
                "itemCount": category.items.len(),
            })
        })
        .collect();
    axum::Json(serde_json::json!({
        "count": items.len(),
        "categories": items,
    }))
    .into_response()
}

#[derive(Debug, serde::Deserialize)]
struct ListQuery {
    path: Option<String>,
}

async fn api_list(
    State(state): State<ServerState>,
    axum::extract::Query(query): axum::extract::Query<ListQuery>,
) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_list", mode),
        );
    }

    let path = query.path.unwrap_or_default().trim().to_string();
    if path.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "path 不能为空" }),
        );
    }

    match tokio::task::spawn_blocking(move || crate::dir_reader::read_dir_blocking(path, None)).await {
        Ok(Ok(contents)) => match serde_json::to_value(contents) {
            Ok(value) => axum::Json(value).into_response(),
            Err(error) => json_error(
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({ "error": format!("序列化目录内容失败: {error}") }),
            ),
        },
        Ok(Err(error)) => json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": error }),
        ),
        Err(error) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "error": format!("任务失败: {error}") }),
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct SearchQuery {
    query: Option<String>,
    q: Option<String>,
    directory: Option<String>,
    limit: Option<u32>,
}

async fn api_search(
    State(state): State<ServerState>,
    axum::extract::Query(query): axum::extract::Query<SearchQuery>,
) -> Response {
    let mode = state.runtime.mode();
    if !mode.allows_read() {
        return json_error(
            axum::http::StatusCode::FORBIDDEN,
            read_only_denial("api_search", mode),
        );
    }

    let search_term = query
        .query
        .or(query.q)
        .unwrap_or_default()
        .trim()
        .to_string();
    if search_term.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "query 不能为空" }),
        );
    }

    let limit = super::tools::clamp_result_limit(query.limit);
    let Some(index_base_dir) = state.runtime.index_base_dir() else {
        return json_error(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            serde_json::json!({ "error": "FluxFile 正在启动，搜索暂不可用，请稍后重试" }),
        );
    };

    let directory = query
        .directory
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let scope = directory.clone().unwrap_or_else(|| "<全局索引>".to_string());

    let results = match directory {
        Some(directory) => {
            let search_query = search_term.clone();
            tokio::task::spawn_blocking(move || {
                crate::global_search::search_directory_recursive_blocking(
                    directory,
                    search_query,
                    super::tools::SEARCH_DEFAULT_DEPTH,
                    limit as u32,
                    false,
                    index_base_dir,
                )
            })
            .await
        }
        None => {
            let options = crate::global_search::GlobalSearchQueryOptions {
                limit,
                include_files: true,
                include_directories: true,
                exact_match: false,
                typo_tolerance: false,
                min_score_threshold: None,
            };
            let search_query = search_term.clone();
            tokio::task::spawn_blocking(move || {
                crate::global_search::global_search_query_blocking(index_base_dir, search_query, options)
            })
            .await
        }
    };

    match results {
        Ok(Ok(entries)) => axum::Json(serde_json::json!({
            "query": search_term,
            "scope": scope,
            "count": entries.len(),
            "results": entries.iter().take(limit).map(|entry| serde_json::json!({
                "name": entry.name,
                "path": entry.path,
                "isDir": entry.is_dir,
                "size": entry.size,
                "modifiedTime": entry.modified_time,
                "score": entry.score,
            })).collect::<Vec<_>>(),
        }))
        .into_response(),
        Ok(Err(error)) => json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": error }),
        ),
        Err(error) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "error": format!("任务失败: {error}") }),
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct OpenBody {
    path: Option<String>,
}

async fn api_open(
    State(state): State<ServerState>,
    axum::Json(body): axum::Json<OpenBody>,
) -> Response {
    let path = body.path.unwrap_or_default().trim().to_string();
    if path.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "path 不能为空" }),
        );
    }
    if !std::path::Path::new(&path).exists() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": format!("路径不存在: {path}") }),
        );
    }

    let mode = state.runtime.mode();
    let fingerprint = serde_json::json!({ "tool": "api_open", "path": path }).to_string();
    if let Err(payload) = authorize_write(
        state.runtime.approvals(),
        mode,
        "api_open",
        &fingerprint,
        &path,
    ) {
        return json_error(axum::http::StatusCode::FORBIDDEN, payload);
    }

    let opened_path = path.clone();
    match tokio::task::spawn_blocking(move || crate::open_with::open_local_path_with_default(&opened_path)).await {
        Ok(result) if result.success => {
            axum::Json(serde_json::json!({ "success": true, "path": path })).into_response()
        }
        Ok(result) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({
                "success": false,
                "error": result.error.unwrap_or_else(|| "打开失败".to_string()),
            }),
        ),
        Err(error) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "success": false, "error": format!("任务失败: {error}") }),
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct TransferBody {
    #[serde(rename = "sourcePaths", alias = "source_paths", alias = "sources", default)]
    source_paths: Vec<String>,
    #[serde(rename = "destinationPath", alias = "destination_path", alias = "destination", default)]
    destination_path: Option<String>,
    #[serde(rename = "conflictResolution", alias = "conflict_resolution", alias = "conflict", default)]
    conflict_resolution: Option<String>,
}

async fn api_copy(
    State(state): State<ServerState>,
    axum::Json(body): axum::Json<TransferBody>,
) -> Response {
    run_transfer(state, body, "api_copy", true).await
}

async fn api_move(
    State(state): State<ServerState>,
    axum::Json(body): axum::Json<TransferBody>,
) -> Response {
    run_transfer(state, body, "api_move", false).await
}

async fn run_transfer(
    state: ServerState,
    body: TransferBody,
    tool: &'static str,
    is_copy: bool,
) -> Response {
    let sources: Vec<String> = body
        .source_paths
        .into_iter()
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty())
        .collect();
    if sources.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "sourcePaths 不能为空" }),
        );
    }
    let destination = body.destination_path.unwrap_or_default().trim().to_string();
    if destination.is_empty() {
        return json_error(
            axum::http::StatusCode::BAD_REQUEST,
            serde_json::json!({ "error": "destinationPath 不能为空" }),
        );
    }
    let resolution = body
        .conflict_resolution
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("auto-rename")
        .to_string();

    let summary = format!("{} 项 -> {}", sources.len(), destination);
    let fingerprint = serde_json::json!({
        "tool": tool,
        "sources": &sources,
        "destination": destination,
        "conflict": resolution,
    })
    .to_string();
    if let Err(payload) = authorize_write(
        state.runtime.approvals(),
        state.runtime.mode(),
        tool,
        &fingerprint,
        &summary,
    ) {
        return json_error(axum::http::StatusCode::FORBIDDEN, payload);
    }

    let joined = tokio::task::spawn_blocking(move || {
        let mut progress: Option<&mut dyn FnMut(u32, String, Option<u64>, Option<u64>)> = None;
        if is_copy {
            crate::file_operations::copy_items_impl(
                sources,
                destination,
                Some(resolution),
                None,
                None,
                &mut progress,
            )
        }
        else {
            crate::file_operations::move_items_impl(
                sources,
                destination,
                Some(resolution),
                None,
                None,
                &mut progress,
            )
        }
    })
    .await;

    match joined {
        Ok((result, _)) if result.success => axum::Json(serde_json::json!({
            "success": true,
            "copiedCount": result.copied_count.unwrap_or(0),
            "failedCount": result.failed_count.unwrap_or(0),
            "skippedCount": result.skipped_count.unwrap_or(0),
            "movedPaths": result.moved_paths,
        }))
        .into_response(),
        Ok((result, _)) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({
                "success": false,
                "error": result.error.unwrap_or_else(|| "操作失败".to_string()),
            }),
        ),
        Err(error) => json_error(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({ "success": false, "error": format!("任务失败: {error}") }),
        ),
    }
}

/// 启动 MCP 服务。
///
/// `mode` 必须是 `Off` 以外的档位 —— 「关闭」档的语义是**不监听端口**，
/// 不是「监听但拒绝」，后者会让本机任何进程都能探测到端口开着。
pub async fn start(mode: AgentMode, app_data_dir: PathBuf) -> Result<McpStatus, String> {
    if !mode.allows_read() {
        return Err("MCP 权限档位为「关闭」，不启动服务".to_string());
    }

    let mut guard = ACTIVE_MCP_SERVER.lock().await;
    if let Some(active) = guard.as_ref() {
        return Ok(status_for(active.port, mode, None));
    }

    let port = find_available_port_in_range(MCP_PORT_RANGE_START, MCP_PORT_RANGE_END)?;
    let token = auth::load_or_create_token_in(&app_data_dir)?;

    let router = build_router(MCP_RUNTIME.clone(), token.clone());

    // 只绑回环。lan_share 那里是 0.0.0.0 —— 对外共享需要，MCP 不能。
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|error| format!("绑定 127.0.0.1:{port} 失败: {error}"))?;

    let shutdown = CancellationToken::new();
    let shutdown_signal = shutdown.clone();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                shutdown_signal.cancelled_owned().await;
            })
            .await;
    });

    *guard = Some(ActiveServer {
        shutdown,
        task,
        port,
    });

    log::info!("MCP server listening on http://127.0.0.1:{port}/mcp");
    Ok(status_for(port, mode, Some(token)))
}

fn status_for(port: u16, mode: AgentMode, token: Option<String>) -> McpStatus {
    let (active_clients, total_requests) = CLIENT_TRACKER
        .lock()
        .map(|mut tracker| tracker.snapshot())
        .unwrap_or((0, 0));

    McpStatus {
        running: true,
        mode: mode.as_str().to_string(),
        port: Some(port),
        endpoint: Some(format!("http://127.0.0.1:{port}/mcp")),
        token,
        active_clients,
        total_requests,
    }
}

pub async fn stop() -> Result<(), String> {
    let mut guard = ACTIVE_MCP_SERVER.lock().await;
    if let Some(active) = guard.take() {
        active.shutdown.cancel();
        let _ = active.task.await;
    }
    Ok(())
}

pub async fn status() -> McpStatus {
    let mode = MCP_RUNTIME.mode();
    let guard = ACTIVE_MCP_SERVER.lock().await;
    match guard.as_ref() {
        Some(active) => status_for(active.port, mode, None),
        None => McpStatus::stopped(mode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_search_stays_inside_the_declared_range() {
        let port = find_available_port_in_range(MCP_PORT_RANGE_START, MCP_PORT_RANGE_END).unwrap();
        assert!(
            (MCP_PORT_RANGE_START..=MCP_PORT_RANGE_END).contains(&port),
            "端口 {port} 越界"
        );
    }

    /// 硬要求：MCP 端点绝不绑 0.0.0.0。
    /// 这条测试盯的是「端口查找只试回环」这件事本身 ——
    /// `bind(("127.0.0.1", port))` 一旦被改成 `0.0.0.0`，这里仍会绿，
    /// 所以真正的兜底在 `start()` 里的 `SocketAddr::from(([127,0,0,1], port))`，
    /// 两者都要在。
    #[test]
    fn port_search_never_hands_back_a_privileged_port() {
        let port = find_available_port_in_range(MCP_PORT_RANGE_START, MCP_PORT_RANGE_END).unwrap();
        assert_ne!(port, 80, "绝不能复用 LAN 共享的 80 端口");
        assert_ne!(port, 443);
    }

    #[test]
    fn client_tracker_counts_distinct_user_agents() {
        let mut tracker = ClientTracker::default();
        tracker.observe("claude-desktop");
        tracker.observe("claude-desktop");
        tracker.observe("mcp-inspector");

        assert_eq!(tracker.snapshot(), (2, 3));
    }

    #[test]
    fn stopped_status_reports_the_mode_but_no_endpoint_or_token() {
        let status = McpStatus::stopped(AgentMode::ReadOnly);
        assert!(!status.running);
        assert_eq!(status.mode, "readOnly");
        assert!(status.endpoint.is_none());
        assert!(status.token.is_none());
    }

    #[tokio::test]
    async fn off_mode_refuses_to_start() {
        let error = start(AgentMode::Off, std::env::temp_dir()).await.unwrap_err();
        assert!(error.contains("关闭"));
    }

    /// 端到端：真的起一个 HTTP 服务，真的用 JSON-RPC 打进去。
    ///
    /// 这条测试守的是「`tools/list` 与 `tools/call` 真的接上了」，
    /// 而不只是「能编译」。`tool_router` 字段被宏生成代码读取时，
    /// rustc 的 dead-code 分析经常报 never read —— 只看编译输出会以为接线断了，
    /// 也可能反过来：接线真断了而编译照样绿。
    #[tokio::test]
    async fn initialize_list_tools_and_call_a_tool_over_http() {
        let runtime = std::sync::Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);

        const TOKEN: &str = "test-token-123";
        let router = build_router(runtime.clone(), TOKEN.to_string());

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let shutdown = CancellationToken::new();
        let signal = shutdown.clone();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    signal.cancelled_owned().await;
                })
                .await;
        });

        let url = format!("http://{address}/mcp");
        let client = reqwest::Client::new();

        async fn post(client: &reqwest::Client, url: &str, token: &str, body: &str) -> String {
            let response = client
                .post(url)
                .header("Authorization", format!("Bearer {token}"))
                .header("Content-Type", "application/json")
                .header("Accept", "application/json, text/event-stream")
                .body(body.to_string())
                .send()
                .await
                .expect("request should send");
            assert!(
                response.status().is_success(),
                "HTTP {} for {body}",
                response.status()
            );
            response.text().await.expect("body should read")
        }

        let initialize = post(
            &client,
            &url,
            TOKEN,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"probe","version":"1.0"}}}"#,
        )
        .await;
        assert!(
            initialize.contains("protocolVersion"),
            "initialize 没有返回协议版本: {initialize}"
        );

        let listed = post(
            &client,
            &url,
            TOKEN,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        )
        .await;
        for tool in [
            "list_directory",
            "get_drives",
            "get_mountable_devices",
            "search_files",
            "get_directory_size",
            "get_favorites",
        ] {
            assert!(
                listed.contains(tool),
                "tools/list 里没有 {tool}: {listed}"
            );
        }

        // 用临时目录而不是 C:\Windows：目录越大越慢，而且断言不该依赖系统目录的内容。
        let listing_dir = std::env::temp_dir().display().to_string();
        let call_body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "list_directory",
                "arguments": { "path": listing_dir },
            },
        })
        .to_string();

        let called = post(&client, &url, TOKEN, &call_body).await;

        // 注意：工具返回的 JSON 是被塞进 text content 的，所以整段是**转义**过的，
        // 断言不能直接找 `"entries"`（那会永远不匹配，且看起来像「工具没返回数据」）。
        assert!(
            called.contains("entries") && called.contains("totalCount"),
            "list_directory 没有返回目录内容: {called}"
        );
        assert!(
            called.contains("isError\":false") || called.contains("isError\": false"),
            "tools/call 应当成功: {called}"
        );

        shutdown.cancel();
        let _ = task.await;
    }

    /// 阳性对照：token 不对必须被挡在协议层之前。
    /// 没有这条，上面那条测试即使鉴权 middleware 整个失效也照样绿。
    #[tokio::test]
    async fn requests_without_a_valid_token_are_rejected() {
        let runtime = std::sync::Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);
        let router = build_router(runtime, "the-real-token".to_string());

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let shutdown = CancellationToken::new();
        let signal = shutdown.clone();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    signal.cancelled_owned().await;
                })
                .await;
        });

        let url = format!("http://{address}/mcp");
        let client = reqwest::Client::new();

        let anonymous = client
            .post(&url)
            .header("Content-Type", "application/json")
            .body("{}")
            .send()
            .await
            .unwrap();
        assert_eq!(anonymous.status(), 401);

        let wrong = client
            .post(&url)
            .header("Authorization", "Bearer not-the-token")
            .header("Content-Type", "application/json")
            .body("{}")
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), 401);

        shutdown.cancel();
        let _ = task.await;
    }

    /// 关闭档下工具必须被拒 —— 且要返回结构化错误，让 agent 知道该让用户切哪一档。
    /// （这条断言放在 `tools.rs` 的测试里：宏生成的方法是私有的，
    /// 跨模块调不到，而门控本身也住在 `tools.rs`。）
    #[tokio::test]
    async fn closed_mode_never_starts_the_service() {
        assert!(!AgentMode::Off.allows_read());
        let error = start(AgentMode::Off, std::env::temp_dir()).await.unwrap_err();
        assert!(error.contains("关闭"));
    }

    async fn spawn_test_router(
        runtime: Arc<super::super::McpRuntime>,
        token: &str,
    ) -> (String, CancellationToken, tokio::task::JoinHandle<()>) {
        let router = build_router(runtime, token.to_string());
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let shutdown = CancellationToken::new();
        let signal = shutdown.clone();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    signal.cancelled_owned().await;
                })
                .await;
        });
        (format!("http://{address}"), shutdown, task)
    }

    #[tokio::test]
    async fn launcher_status_requires_a_token_and_reports_capabilities() {
        let runtime = Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::Writable);
        let (base, shutdown, task) = spawn_test_router(runtime, "launcher-token").await;
        let client = reqwest::Client::new();

        let anonymous = client
            .get(format!("{base}/api/v1/status"))
            .send()
            .await
            .unwrap();
        assert_eq!(anonymous.status(), 401);

        let authorized = client
            .get(format!("{base}/api/v1/status"))
            .header("Authorization", "Bearer launcher-token")
            .send()
            .await
            .unwrap();
        assert_eq!(authorized.status(), 200);
        let body: serde_json::Value = serde_json::from_str(&authorized.text().await.unwrap()).unwrap();
        assert_eq!(body["name"], "FluxFile");
        assert_eq!(body["mode"], "writable");
        assert_eq!(body["capabilities"]["write"], true);
        assert_eq!(body["capabilities"]["commandTree"], true);

        shutdown.cancel();
        let _ = task.await;
    }

    #[tokio::test]
    async fn launcher_accepts_the_token_in_the_query_string() {
        let runtime = Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);
        let (base, shutdown, task) = spawn_test_router(runtime, "query-token").await;

        let response = reqwest::Client::new()
            .get(format!("{base}/api/v1/status?token=query-token"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let body: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(body["capabilities"]["write"], false);

        let wrong = reqwest::Client::new()
            .get(format!("{base}/api/v1/status?token=wrong"))
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.status(), 401);

        shutdown.cancel();
        let _ = task.await;
    }

    #[tokio::test]
    async fn launcher_commands_returns_the_synced_command_tree() {
        let runtime = Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);
        runtime.set_command_tree(vec![super::super::CommandTreeEntry {
            id: "toggleCommandPalette".to_string(),
            title: "Open command palette".to_string(),
            extension_id: "sigma".to_string(),
            shortcut: Some("Ctrl+K".to_string()),
            source: Some("builtin".to_string()),
        }]);
        let (base, shutdown, task) = spawn_test_router(runtime, "commands-token").await;

        let response = reqwest::Client::new()
            .get(format!("{base}/api/v1/commands"))
            .header("Authorization", "Bearer commands-token")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let body: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(body["count"], 1);
        assert_eq!(body["commands"][0]["id"], "toggleCommandPalette");
        assert_eq!(body["commands"][0]["shortcut"], "Ctrl+K");

        shutdown.cancel();
        let _ = task.await;
    }

    #[tokio::test]
    async fn launcher_read_only_endpoints_cover_drives_devices_size_and_favorites() {
        let runtime = Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);
        runtime.set_favorites(vec![super::super::tools::FavoriteCategory {
            id: "photos".to_string(),
            name: "照片".to_string(),
            items: vec![r"D:\photos".to_string()],
        }]);
        let (base, shutdown, task) = spawn_test_router(runtime, "readonly-token").await;
        let client = reqwest::Client::new();

        let drives = client
            .get(format!("{base}/api/v1/drives"))
            .header("Authorization", "Bearer readonly-token")
            .send()
            .await
            .unwrap();
        assert_eq!(drives.status(), 200);
        let drives_body: serde_json::Value =
            serde_json::from_str(&drives.text().await.unwrap()).unwrap();
        assert!(
            drives_body["drives"].is_array(),
            "应返回盘符数组: {drives_body}"
        );
        assert_eq!(
            drives_body["count"].as_u64().unwrap() as usize,
            drives_body["drives"].as_array().unwrap().len()
        );

        let size_dir = tempfile::tempdir().unwrap();
        std::fs::write(size_dir.path().join("payload.bin"), b"12345").unwrap();
        let encoded = size_dir.path().display().to_string().replace('\\', "%5C");
        let size = client
            .get(format!("{base}/api/v1/size?path={encoded}"))
            .header("Authorization", "Bearer readonly-token")
            .send()
            .await
            .unwrap();
        assert_eq!(size.status(), 200);
        let size_body: serde_json::Value =
            serde_json::from_str(&size.text().await.unwrap()).unwrap();
        assert_eq!(size_body["size"], 5, "目录大小应统计真实字节数: {size_body}");
        assert_eq!(size_body["fileCount"], 1);

        let missing_path = client
            .get(format!("{base}/api/v1/size"))
            .header("Authorization", "Bearer readonly-token")
            .send()
            .await
            .unwrap();
        assert_eq!(missing_path.status(), 400);

        let favorites = client
            .get(format!("{base}/api/v1/favorites"))
            .header("Authorization", "Bearer readonly-token")
            .send()
            .await
            .unwrap();
        assert_eq!(favorites.status(), 200);
        let favorites_body: serde_json::Value =
            serde_json::from_str(&favorites.text().await.unwrap()).unwrap();
        assert_eq!(favorites_body["count"], 1);
        assert_eq!(favorites_body["categories"][0]["name"], "照片");
        assert_eq!(favorites_body["categories"][0]["itemCount"], 1);

        let devices = client
            .get(format!("{base}/api/v1/devices"))
            .header("Authorization", "Bearer readonly-token")
            .send()
            .await
            .unwrap();
        assert!(
            devices.status() == 200 || devices.status() == 400,
            "设备端点不应 404: {}",
            devices.status()
        );
        if devices.status() == 200 {
            let devices_body: serde_json::Value =
                serde_json::from_str(&devices.text().await.unwrap()).unwrap();
            assert!(
                devices_body["devices"].is_array(),
                "应返回设备数组: {devices_body}"
            );
        }

        shutdown.cancel();
        let _ = task.await;

        // 关闭档：四个新端点都必须统一返回 403，而不是漏做权限检查。
        let off_runtime = Arc::new(super::super::McpRuntime::new());
        off_runtime.set_mode(AgentMode::Off);
        let (base, shutdown, task) = spawn_test_router(off_runtime, "off-token").await;
        for endpoint in ["drives", "devices", "favorites", "size?path=x"] {
            let response = client
                .get(format!("{base}/api/v1/{endpoint}"))
                .header("Authorization", "Bearer off-token")
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), 403, "关闭档下 {endpoint} 必须被拒绝");
        }
        shutdown.cancel();
        let _ = task.await;
    }

    #[tokio::test]
    async fn launcher_list_reads_a_real_directory() {
        let runtime = Arc::new(super::super::McpRuntime::new());
        runtime.set_mode(AgentMode::ReadOnly);
        let (base, shutdown, task) = spawn_test_router(runtime, "list-token").await;
        let dir = std::env::temp_dir();
        let encoded = dir.display().to_string().replace('\\', "%5C");

        let response = reqwest::Client::new()
            .get(format!("{base}/api/v1/list?path={encoded}"))
            .header("Authorization", "Bearer list-token")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        let body: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert!(body["entries"].is_array(), "应返回目录条目数组: {body}");

        shutdown.cancel();
        let _ = task.await;
    }

    #[tokio::test]
    async fn launcher_open_respects_read_only_and_ask_each_time_modes() {
        let file = std::env::temp_dir().join(format!(
            "fluxfile-mcp-open-probe-{}.txt",
            std::process::id()
        ));
        std::fs::write(&file, b"probe").unwrap();
        let file_path = file.display().to_string();

        let read_only = Arc::new(super::super::McpRuntime::new());
        read_only.set_mode(AgentMode::ReadOnly);
        let (base, shutdown, task) = spawn_test_router(read_only, "open-token").await;
        let response = reqwest::Client::new()
            .post(format!("{base}/api/v1/open"))
            .header("Authorization", "Bearer open-token")
            .header("Content-Type", "application/json")
            .body(serde_json::json!({ "path": file_path }).to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 403);
        let body: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(body["requiredMode"], "writable");
        shutdown.cancel();
        let _ = task.await;

        let ask_mode = Arc::new(super::super::McpRuntime::new());
        ask_mode.set_mode(AgentMode::AskEachTime);
        let (base, shutdown, task) = spawn_test_router(ask_mode.clone(), "ask-token").await;
        let response = reqwest::Client::new()
            .post(format!("{base}/api/v1/open"))
            .header("Authorization", "Bearer ask-token")
            .header("Content-Type", "application/json")
            .body(serde_json::json!({ "path": file_path }).to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 403);
        let body: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(body["approvalRequired"], true);
        assert_eq!(ask_mode.approvals().list_pending().len(), 1);
        shutdown.cancel();
        let _ = task.await;

        let _ = std::fs::remove_file(&file);
    }

    #[tokio::test]
    async fn launcher_copy_and_move_respect_read_only_and_ask_each_time_modes() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source.txt");
        let dest = temp.path().join("dest");
        std::fs::write(&source, b"payload").unwrap();
        std::fs::create_dir_all(&dest).unwrap();
        let body = serde_json::json!({
            "sourcePaths": [source.display().to_string()],
            "destinationPath": dest.display().to_string(),
        })
        .to_string();

        // 只读档：必须 403，且不能创建任何目标文件。
        let read_only = Arc::new(super::super::McpRuntime::new());
        read_only.set_mode(AgentMode::ReadOnly);
        let (base, shutdown, task) = spawn_test_router(read_only, "transfer-ro-token").await;
        let response = reqwest::Client::new()
            .post(format!("{base}/api/v1/copy"))
            .header("Authorization", "Bearer transfer-ro-token")
            .header("Content-Type", "application/json")
            .body(body.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 403);
        let payload: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(payload["requiredMode"], "writable");
        assert!(!dest.join("source.txt").exists());
        shutdown.cancel();
        let _ = task.await;

        // 每次审批档：首次必须要求审批并登记待审批，不执行文件操作。
        let ask_mode = Arc::new(super::super::McpRuntime::new());
        ask_mode.set_mode(AgentMode::AskEachTime);
        let (base, shutdown, task) = spawn_test_router(ask_mode.clone(), "transfer-ask-token").await;
        let response = reqwest::Client::new()
            .post(format!("{base}/api/v1/move"))
            .header("Authorization", "Bearer transfer-ask-token")
            .header("Content-Type", "application/json")
            .body(body.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 403);
        let payload: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
        assert_eq!(payload["approvalRequired"], true);
        assert_eq!(ask_mode.approvals().list_pending().len(), 1);
        assert!(source.exists());
        shutdown.cancel();
        let _ = task.await;

        // 可写档：真实复制，再真实移动。
        let writable = Arc::new(super::super::McpRuntime::new());
        writable.set_mode(AgentMode::Writable);
        let (base, shutdown, task) = spawn_test_router(writable, "transfer-rw-token").await;
        let copied = reqwest::Client::new()
            .post(format!("{base}/api/v1/copy"))
            .header("Authorization", "Bearer transfer-rw-token")
            .header("Content-Type", "application/json")
            .body(body.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(copied.status(), 200);
        let payload: serde_json::Value = serde_json::from_str(&copied.text().await.unwrap()).unwrap();
        assert_eq!(payload["success"], true);
        assert_eq!(payload["copiedCount"], 1);
        assert_eq!(std::fs::read(dest.join("source.txt")).unwrap(), b"payload");

        let move_dest = temp.path().join("move-dest");
        std::fs::create_dir_all(&move_dest).unwrap();
        let move_body = serde_json::json!({
            "source_paths": [source.display().to_string()],
            "destination_path": move_dest.display().to_string(),
        })
        .to_string();
        let moved = reqwest::Client::new()
            .post(format!("{base}/api/v1/move"))
            .header("Authorization", "Bearer transfer-rw-token")
            .header("Content-Type", "application/json")
            .body(move_body)
            .send()
            .await
            .unwrap();
        assert_eq!(moved.status(), 200);
        let payload: serde_json::Value = serde_json::from_str(&moved.text().await.unwrap()).unwrap();
        assert_eq!(payload["success"], true);
        assert!(!source.exists());
        assert_eq!(std::fs::read(move_dest.join("source.txt")).unwrap(), b"payload");
        shutdown.cancel();
        let _ = task.await;
    }
}
