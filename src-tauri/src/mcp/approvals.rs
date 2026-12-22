// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

//! MCP 写操作的「每次审批」队列。
//!
//! `AgentMode::AskEachTime` 的语义是：每个写操作都要用户单独确认一次。
//! 这里不保存「一次批准、以后都放行」的授权 —— 批准只绑定到**同一个工具 +
//! 同一组参数**，消费一次即失效，并有 TTL。这样：
//!
//! 1. agent 不能拿一次批准去做别的操作（参数指纹不匹配）；
//! 2. 批准不能长期留存（TTL 到期自动清理）；
//! 3. 同一个待审批请求重复调用会复用同一条记录，不会刷屏。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::permission::{denial_payload, AgentMode};

/// 待审批请求的有效期：2 分钟。足够用户切到设置页点确认，又不会长期挂着。
pub const APPROVAL_TTL_MS: u128 = 120_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteApproval {
    pub id: String,
    pub tool: String,
    pub summary: String,
    /// 工具 + 规范化参数的指纹。批准只对同一个指纹生效。
    pub args_fingerprint: String,
    pub created_at_ms: u128,
    pub expires_at_ms: u128,
    pub status: ApprovalStatus,
}

#[derive(Default)]
pub struct ApprovalQueue {
    entries: Mutex<Vec<WriteApproval>>,
    counter: AtomicU64,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

impl ApprovalQueue {
    pub fn new() -> Self {
        Self::default()
    }

    fn prune_at(entries: &mut Vec<WriteApproval>, now: u128) {
        entries.retain(|entry| {
            entry.expires_at_ms > now && entry.status != ApprovalStatus::Denied
        });
    }

    fn request_at(
        &self,
        tool: &str,
        args_fingerprint: &str,
        summary: &str,
        now: u128,
        ttl_ms: u128,
    ) -> WriteApproval {
        let mut entries = self.entries.lock().unwrap_or_else(|error| error.into_inner());
        Self::prune_at(&mut entries, now);

        if let Some(existing) = entries
            .iter()
            .find(|entry| {
                entry.status == ApprovalStatus::Pending
                    && entry.tool == tool
                    && entry.args_fingerprint == args_fingerprint
            })
            .cloned()
        {
            return existing;
        }

        let sequence = self.counter.fetch_add(1, Ordering::Relaxed);
        let approval = WriteApproval {
            id: format!("apr-{now}-{sequence}"),
            tool: tool.to_string(),
            summary: summary.to_string(),
            args_fingerprint: args_fingerprint.to_string(),
            created_at_ms: now,
            expires_at_ms: now.saturating_add(ttl_ms),
            status: ApprovalStatus::Pending,
        };
        entries.push(approval.clone());
        approval
    }

    pub fn request(&self, tool: &str, args_fingerprint: &str, summary: &str) -> WriteApproval {
        self.request_at(tool, args_fingerprint, summary, now_ms(), APPROVAL_TTL_MS)
    }

    pub fn list_pending(&self) -> Vec<WriteApproval> {
        let now = now_ms();
        let mut entries = self.entries.lock().unwrap_or_else(|error| error.into_inner());
        Self::prune_at(&mut entries, now);
        entries
            .iter()
            .filter(|entry| entry.status == ApprovalStatus::Pending)
            .cloned()
            .collect()
    }

    /// 批准或拒绝一条待审批请求。已过期 / 不存在 / 已处理过的请求返回错误。
    pub fn resolve(&self, id: &str, approved: bool) -> Result<WriteApproval, String> {
        let now = now_ms();
        let mut entries = self.entries.lock().unwrap_or_else(|error| error.into_inner());
        Self::prune_at(&mut entries, now);

        let entry = entries
            .iter_mut()
            .find(|entry| entry.id == id && entry.status == ApprovalStatus::Pending)
            .ok_or_else(|| format!("待审批请求不存在或已过期: {id}"))?;

        entry.status = if approved {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Denied
        };
        let resolved = entry.clone();

        // 拒绝的请求直接丢掉，不留占位。
        if !approved {
            entries.retain(|candidate| candidate.id != id);
        }

        Ok(resolved)
    }

    /// 消费一条已批准、且与当前工具 + 参数指纹完全匹配的授权。
    /// 消费即删除 —— 一次批准只能执行一次。
    pub fn consume_approved(&self, tool: &str, args_fingerprint: &str) -> Option<WriteApproval> {
        let now = now_ms();
        let mut entries = self.entries.lock().unwrap_or_else(|error| error.into_inner());
        Self::prune_at(&mut entries, now);

        let index = entries.iter().position(|entry| {
            entry.status == ApprovalStatus::Approved
                && entry.tool == tool
                && entry.args_fingerprint == args_fingerprint
        })?;
        Some(entries.remove(index))
    }

    pub fn clear(&self) {
        let mut entries = self.entries.lock().unwrap_or_else(|error| error.into_inner());
        entries.clear();
    }
}

/// 写操作授权判定（工具与启动器端点共用同一套口径）。
///
/// - 只读 / 关闭档：返回权限不足载荷；
/// - 可写档：直接放行；
/// - 每次审批档：只有消费到匹配的已批准授权才放行，否则登记一条待审批并返回
///   `approvalRequired` 载荷。
pub fn authorize_write(
    queue: &ApprovalQueue,
    mode: AgentMode,
    tool: &str,
    args_fingerprint: &str,
    summary: &str,
) -> Result<(), serde_json::Value> {
    if !mode.allows_write() {
        return Err(denial_payload(tool, "writable", mode));
    }

    if mode.requires_write_approval() && queue.consume_approved(tool, args_fingerprint).is_none() {
        let approval = queue.request(tool, args_fingerprint, summary);
        return Err(serde_json::json!({
            "error": format!("MCP 写操作需要用户确认：{tool}"),
            "approvalRequired": true,
            "requestId": approval.id,
            "tool": tool,
            "summary": summary,
            "expiresAt": approval.expires_at_ms,
            "hint": "请在 FluxFile 设置页的 MCP 面板批准后，用相同参数重试本次调用",
        }));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_request_can_be_approved_and_consumed_exactly_once() {
        let queue = ApprovalQueue::new();
        let pending = queue.request("copy_entries", "fp-1", "copy a -> b");
        assert_eq!(pending.status, ApprovalStatus::Pending);
        assert_eq!(queue.list_pending().len(), 1);

        let resolved = queue.resolve(&pending.id, true).unwrap();
        assert_eq!(resolved.status, ApprovalStatus::Approved);
        assert!(queue.list_pending().is_empty());

        assert!(queue.consume_approved("copy_entries", "fp-1").is_some());
        assert!(
            queue.consume_approved("copy_entries", "fp-1").is_none(),
            "一次批准只能消费一次"
        );
    }

    #[test]
    fn approval_is_bound_to_tool_and_arguments_fingerprint() {
        let queue = ApprovalQueue::new();
        let pending = queue.request("copy_entries", "fp-1", "copy a -> b");
        queue.resolve(&pending.id, true).unwrap();

        assert!(queue.consume_approved("copy_entries", "fp-2").is_none());
        assert!(queue.consume_approved("move_entries", "fp-1").is_none());
        assert!(queue.consume_approved("copy_entries", "fp-1").is_some());
    }

    #[test]
    fn denied_request_is_dropped_and_never_consumable() {
        let queue = ApprovalQueue::new();
        let pending = queue.request("copy_entries", "fp-1", "copy a -> b");
        queue.resolve(&pending.id, false).unwrap();

        assert!(queue.list_pending().is_empty());
        assert!(queue.consume_approved("copy_entries", "fp-1").is_none());
        assert!(queue.resolve(&pending.id, true).is_err());
    }

    #[test]
    fn duplicate_request_for_same_tool_and_args_reuses_the_pending_entry() {
        let queue = ApprovalQueue::new();
        let first = queue.request("copy_entries", "fp-1", "copy a -> b");
        let second = queue.request("copy_entries", "fp-1", "copy a -> b");
        assert_eq!(first.id, second.id);
        assert_eq!(queue.list_pending().len(), 1);
    }

    #[test]
    fn expired_requests_are_pruned_and_cannot_be_approved() {
        let queue = ApprovalQueue::new();
        let expired = queue.request_at("copy_entries", "fp-1", "copy", 1_000, 500);
        // 真实时钟早已越过 1500ms，resolve / consume 会先清理过期项。
        assert!(queue.resolve(&expired.id, true).is_err());
        assert!(queue.list_pending().is_empty());
        assert!(queue.consume_approved("copy_entries", "fp-1").is_none());

        // 新请求不会复用被清理掉的过期项。
        let fresh = queue.request("copy_entries", "fp-1", "copy");
        assert_ne!(fresh.id, expired.id);
    }

    #[test]
    fn read_only_mode_denies_writes_without_creating_an_approval() {
        let queue = ApprovalQueue::new();
        let payload =
            authorize_write(&queue, AgentMode::ReadOnly, "copy_entries", "fp", "copy").unwrap_err();
        assert_eq!(payload["requiredMode"], "writable");
        assert_eq!(payload["currentMode"], "readOnly");
        assert!(queue.list_pending().is_empty());
    }

    #[test]
    fn writable_mode_allows_without_approval() {
        let queue = ApprovalQueue::new();
        assert!(authorize_write(&queue, AgentMode::Writable, "copy_entries", "fp", "copy").is_ok());
        assert!(queue.list_pending().is_empty());
    }

    #[test]
    fn ask_each_time_requires_approval_then_allows_once() {
        let queue = ApprovalQueue::new();
        let first =
            authorize_write(&queue, AgentMode::AskEachTime, "copy_entries", "fp", "copy").unwrap_err();
        assert_eq!(first["approvalRequired"], true);
        let id = first["requestId"].as_str().unwrap().to_string();

        queue.resolve(&id, true).unwrap();
        assert!(authorize_write(&queue, AgentMode::AskEachTime, "copy_entries", "fp", "copy").is_ok());

        let again =
            authorize_write(&queue, AgentMode::AskEachTime, "copy_entries", "fp", "copy").unwrap_err();
        assert_eq!(again["approvalRequired"], true);
    }
}
