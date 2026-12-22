// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 批次 83：Everything 兼容搜索语法层（**纯解析层**，不碰索引、不做 IO）。
//!
//! # 这一层负责什么
//!
//! 把用户输入的查询串拆成「自由文本」+「结构化过滤条件」两半：
//!
//! - 自由文本（[`ParsedEverythingQuery::text`]）继续走原有的 tantivy 查询 +
//!   相似度打分链路 —— **老查询的行为一个字都不变**。
//! - 过滤条件（[`ParsedEverythingQuery::filters`]）由调用方在**物化阶段**
//!   逐条比对（[`matches_filters`]）。
//!
//! # 为什么放在后端而不是前端
//!
//! 前端只做 `.trim()`，查询文本原样进后端。语法放在后端 ⇒ 一处定义语义，
//! 本地索引 / 云盘索引 / 优先路径 / MCP 四条链路自动继承同一套语法，
//! 不会出现「前端认得 `type:`、后端不认」的分裂。
//!
//! # 兼容口径（Everything 1.4）
//!
//! - 过滤条件之间一律 **AND**；同一类过滤条件的多个取值一律 **OR**
//!   （`ext:pdf ext:docx` = 两种扩展名都算命中）。
//! - `size:` 的常量档位与 Everything 一致（**1024 进制**）：
//!   `tiny` ≤10KiB / `small` ≤100KiB / `medium` ≤1MiB / `large` ≤16MiB /
//!   `huge` ≤128MiB / `gigantic` >128MiB / `empty` = 0 字节。
//! - `dm:` 支持 `today` / `yesterday` / `thisweek` / `lastweek` / `thismonth` /
//!   `lastmonth` / `thisyear` / `lastyear`、相对量 `7d` / `4w` / `3m` / `2y`、
//!   绝对量 `2026` / `2026-12` / `2026-12-18`，以及 `a..b` 区间。
//!   日/周/月边界按**本地时区**算（见 `super::local_time`）。
//!
//! # 不支持的算子：**报错，不静默忽略**
//!
//! `content:`（全文检索）、`dc:`（创建时间）、`da:`（访问时间）、`attrib:`、
//! `dupe:`、`child:`、`len:`、`stem:`、`startwith:`、`endwith:` …
//! 一律记进 [`ParsedEverythingQuery::unsupported_operators`]，
//! 由调用方转成带 `SEARCH_OPERATOR_UNSUPPORTED:` 前缀的错误，
//! 让用户在界面上看到「这个算子现在还不支持」，而不是以为筛选生效了。
//!
//! # 未知算子：**退回自由文本**
//!
//! `foo:bar` 里的 `foo` 不是已知算子 ⇒ 整条 token 原样退回自由文本，
//! 行为与加这个层之前**逐字一致**（Windows 路径 `C:\Users\x` 也走这条路）。
//!
//! # 许可
//!
//! Arke（`docs/search.md`）是 AGPL-3.0；本仓库是 GPL-3.0-or-later。
//! 本文件是按公开文档描述**行为对齐**的 clean-room 实现，未复制 Arke 源码。

use std::collections::HashMap;
use std::sync::OnceLock;

use super::local_time::{
    civil_from_days, days_from_civil, days_in_month, local_utc_offset_minutes,
};

/// 错误前缀：算子当前不支持（前端据此做本地化渲染）。
pub(super) const UNSUPPORTED_OPERATOR_PREFIX: &str = "SEARCH_OPERATOR_UNSUPPORTED:";

/// 错误前缀：算子的取值非法。
pub(super) const INVALID_OPERAND_PREFIX: &str = "SEARCH_OPERATOR_INVALID:";

/// 一天的毫秒数。
const MILLIS_PER_DAY: i64 = 86_400_000;

/// 条目类型分类（`type:` 的取值，与 Arke 的语法表一致）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryCategory {
    Folder,
    Document,
    Image,
    Audio,
    Video,
    Archive,
    Code,
    App,
}

impl EntryCategory {
    /// 解析 `type:` 的取值。`None` = 不认识的类型名。
    pub(super) fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "folder" | "dir" | "directory" => Some(Self::Folder),
            "document" | "doc" => Some(Self::Document),
            "image" | "picture" => Some(Self::Image),
            "audio" | "sound" | "music" => Some(Self::Audio),
            "video" | "movie" => Some(Self::Video),
            "archive" | "compressed" => Some(Self::Archive),
            "code" | "source" => Some(Self::Code),
            "app" | "application" | "program" => Some(Self::App),
            _ => None,
        }
    }
}

/// 扩展名 → 类型分类的对照表。
///
/// **顺序即优先级**：同一个扩展名出现在多张表里时，**先出现的赢**
/// （`HashMap::entry().or_insert()` 语义）。
const CATEGORY_EXTENSIONS: &[(EntryCategory, &[&str])] = &[
    (
        EntryCategory::Document,
        &[
            "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "rtf", "txt",
            "md", "csv", "tsv", "epub", "mobi", "azw3", "djvu", "xlsb", "one", "wpd", "pages",
            "numbers", "key", "tex",
        ],
    ),
    (
        EntryCategory::Image,
        &[
            "png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "tif", "tiff", "ico", "heic", "heif",
            "avif", "psd", "psb", "raw", "cr2", "cr3", "nef", "arw", "dng", "orf", "rw2",
        ],
    ),
    (
        EntryCategory::Audio,
        &[
            "mp3", "wav", "flac", "aac", "ogg", "oga", "m4a", "wma", "aiff", "aif", "opus", "ape",
            "mid", "midi", "amr",
        ],
    ),
    (
        EntryCategory::Video,
        &[
            "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "ts", "m2ts",
            "3gp", "rm", "rmvb", "vob", "ogv",
        ],
    ),
    (
        EntryCategory::Archive,
        &[
            "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "lz", "lzma", "iso", "cab", "tgz",
            "txz", "tbz", "lz4", "wim",
        ],
    ),
    (
        EntryCategory::Code,
        &[
            "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "java", "kt", "kts", "c", "h",
            "cpp", "hpp", "cc", "cs", "go", "rb", "php", "swift", "scala", "sh", "bash", "zsh",
            "ps1", "sql", "html", "htm", "css", "scss", "sass", "less", "vue", "svelte", "json",
            "xml", "yaml", "yml", "toml", "ini", "cfg", "conf", "lua", "pl", "r", "dart", "ex",
            "exs", "erl", "hs", "clj", "groovy",
        ],
    ),
    (
        EntryCategory::App,
        &[
            "exe", "msi", "msix", "appx", "appinstaller", "lnk", "com", "scr", "bat", "cmd",
            "deb", "rpm", "appimage", "dmg", "pkg", "jar", "war", "apk", "ipa",
        ],
    ),
];

/// 查扩展名对应的类型分类（查不到 = 无分类）。
fn category_of_extension(extension: &str) -> Option<EntryCategory> {
    static EXTENSION_MAP: OnceLock<HashMap<&'static str, EntryCategory>> = OnceLock::new();

    let map = EXTENSION_MAP.get_or_init(|| {
        let mut map = HashMap::new();
        for (category, extensions) in CATEGORY_EXTENSIONS {
            for extension in *extensions {
                map.entry(*extension).or_insert(*category);
            }
        }
        map
    });

    map.get(extension).copied()
}

/// 大小比较符。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeComparator {
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
    Equal,
}

/// 大小常量档位（与 Everything 1.4 一致，1024 进制）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeClass {
    Empty,
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gigantic,
}

impl SizeClass {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "empty" => Some(Self::Empty),
            "tiny" => Some(Self::Tiny),
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            "huge" => Some(Self::Huge),
            "gigantic" => Some(Self::Gigantic),
            _ => None,
        }
    }

    /// 档位命中判定（`size` 为字节数）。
    fn matches(self, size: u64) -> bool {
        const KIB: u64 = 1024;
        const MIB: u64 = 1024 * 1024;

        match self {
            Self::Empty => size == 0,
            Self::Tiny => size > 0 && size <= 10 * KIB,
            Self::Small => size > 10 * KIB && size <= 100 * KIB,
            Self::Medium => size > 100 * KIB && size <= MIB,
            Self::Large => size > MIB && size <= 16 * MIB,
            Self::Huge => size > 16 * MIB && size <= 128 * MIB,
            Self::Gigantic => size > 128 * MIB,
        }
    }
}

/// 大小过滤条件。
#[derive(Clone, Copy, Debug)]
pub(super) enum SizeFilter {
    Compare { comparator: SizeComparator, bytes: u64 },
    Range { lower: u64, upper: u64 },
    Named(SizeClass),
}

impl SizeFilter {
    fn matches(self, size: u64) -> bool {
        match self {
            Self::Compare { comparator, bytes } => match comparator {
                SizeComparator::Greater => size > bytes,
                SizeComparator::GreaterOrEqual => size >= bytes,
                SizeComparator::Less => size < bytes,
                SizeComparator::LessOrEqual => size <= bytes,
                SizeComparator::Equal => size == bytes,
            },
            Self::Range { lower, upper } => size >= lower && size <= upper,
            Self::Named(class) => class.matches(size),
        }
    }
}

/// 修改时间过滤条件（UTC 毫秒，闭区间）。
#[derive(Clone, Copy, Debug)]
pub(super) struct DateFilter {
    pub(super) lower_ms: u64,
    pub(super) upper_ms: u64,
}

/// 一组过滤条件。
#[derive(Clone, Debug, Default)]
pub(super) struct SearchFilters {
    /// 类型分类（多个之间 OR）。
    pub(super) categories: Vec<EntryCategory>,
    /// 扩展名（多个之间 OR）。
    pub(super) extensions: Vec<String>,
    /// 大小条件（多个之间 AND）。
    pub(super) sizes: Vec<SizeFilter>,
    /// 修改时间条件（多个之间 AND）。
    pub(super) modified: Vec<DateFilter>,
    /// 只保留文件。
    pub(super) require_file: bool,
    /// 只保留文件夹。
    pub(super) require_directory: bool,
    /// 完整路径包含。
    pub(super) path_contains: Option<String>,
    /// 父目录路径包含。
    pub(super) parent_contains: Option<String>,
    /// 文件名包含。
    pub(super) name_contains: Option<String>,
    /// 必须以**整词**出现的词（`'` 前缀）。
    pub(super) exact_words: Vec<String>,
    /// 必须以**整串**出现的短语（`"..."` 引号）。
    pub(super) exact_phrases: Vec<String>,
    /// 文件名通配符模式（`*` / `?`）。
    pub(super) wildcard_patterns: Vec<String>,
}

impl SearchFilters {
    /// 是否「一条过滤条件都没有」（用于跳过逐条比对的热路径）。
    pub(super) fn is_empty(&self) -> bool {
        self.categories.is_empty()
            && self.extensions.is_empty()
            && self.sizes.is_empty()
            && self.modified.is_empty()
            && !self.require_file
            && !self.require_directory
            && self.path_contains.is_none()
            && self.parent_contains.is_none()
            && self.name_contains.is_none()
            && self.exact_words.is_empty()
            && self.exact_phrases.is_empty()
            && self.wildcard_patterns.is_empty()
    }
}

/// 解析结果。
#[derive(Clone, Debug, Default)]
pub(super) struct ParsedEverythingQuery {
    /// 剥离算子后的自由文本（用于建 tantivy 查询与相似度打分）。
    pub(super) text: String,
    /// 过滤条件。
    pub(super) filters: SearchFilters,
    /// 当前不支持的算子名（去重、保序）。
    pub(super) unsupported_operators: Vec<String>,
    /// 取值非法的算子 token（去重、保序）。
    pub(super) invalid_operands: Vec<String>,
}

impl ParsedEverythingQuery {
    /// 有没有需要报给用户的问题。
    pub(super) fn error_message(&self) -> Option<String> {
        if !self.unsupported_operators.is_empty() {
            return Some(format!(
                "{UNSUPPORTED_OPERATOR_PREFIX}{}",
                self.unsupported_operators.join(",")
            ));
        }
        if !self.invalid_operands.is_empty() {
            return Some(format!(
                "{INVALID_OPERAND_PREFIX}{}",
                self.invalid_operands.join(",")
            ));
        }
        None
    }
}

/// 已知但**当前不支持**的算子（前端会把算子名列出来告诉用户）。
const UNSUPPORTED_OPERATORS: &[&str] = &[
    "content",
    "utf8content",
    "utf16content",
    "utf16becontent",
    "dc",
    "datecreated",
    "da",
    "dateaccessed",
    "attrib",
    "dupe",
    "sizedupe",
    "child",
    "childcount",
    "len",
    "stem",
    "startwith",
    "endwith",
    "pic",
    "audio",
    "video",
    "archive",
    "doc",
    "exe",
    "empty",
    "depth",
    "infolder",
    "shell",
    "tags",
];

/// 解析入口（用系统当前时间与本地时区）。
pub(super) fn parse_everything_query(query: &str) -> ParsedEverythingQuery {
    let now_ms = super::state::now_millis();
    let offset_minutes = local_utc_offset_minutes(now_ms);
    parse_everything_query_at(query, now_ms, offset_minutes)
}

/// 解析入口（时间与时区偏移由调用方给定 ⇒ 测试可完全确定）。
pub(super) fn parse_everything_query_at(
    query: &str,
    now_ms: u64,
    utc_offset_minutes: i32,
) -> ParsedEverythingQuery {
    let mut parsed = ParsedEverythingQuery::default();
    let mut free_text: Vec<String> = Vec::new();

    for token in tokenize(query) {
        if token.text.is_empty() {
            continue;
        }

        // `'` 前缀 = 整词精确匹配（Everything 语法）。先剥前缀，
        // 否则 `'name:foo` 会被当成算子名 `'name`。
        let (token_text, exact_word) = match token.text.strip_prefix('\'') {
            Some(rest) if !rest.is_empty() => (rest.to_string(), true),
            _ => (token.text.clone(), false),
        };

        // 整串被引号包住 = 字面短语（Everything 语法）。
        //
        // 只有**整串**在引号里才算短语；`content:"secret"` 这种「算子 + 引号取值」
        // 要落到下面的算子分支去，否则会被误当成短语、算子就静默失效了。
        if token.fully_quoted {
            let phrase = token_text.trim().to_lowercase();
            if !phrase.is_empty() {
                parsed.filters.exact_phrases.push(phrase.clone());
                free_text.push(phrase);
            }
            continue;
        }

        // `*.ext` 形式的通配扩展名（Arke 语法表里的 `*.`）。
        if let Some(extension) = wildcard_extension(&token_text) {
            parsed.filters.extensions.push(extension);
            continue;
        }

        // `folder\subpath`（Arke 语法表里的 `folder\name`）。
        let lowered = token_text.to_lowercase();
        if lowered.starts_with("folder\\") {
            let sub_path = token_text["folder\\".len()..].trim().to_lowercase();
            if !sub_path.is_empty() {
                parsed.filters.path_contains = Some(sub_path);
                continue;
            }
        }

        // `op:value`。
        if let Some(colon_index) = token_text.find(':') {
            let operator = token_text[..colon_index].trim().to_lowercase();
            let operand = token_text[colon_index + 1..].trim().to_string();

            if UNSUPPORTED_OPERATORS.contains(&operator.as_str()) {
                push_unique(&mut parsed.unsupported_operators, operator);
                continue;
            }

            match operator.as_str() {
                "type" => match EntryCategory::parse(&operand) {
                    Some(category) => {
                        if !parsed.filters.categories.contains(&category) {
                            parsed.filters.categories.push(category);
                        }
                    }
                    None => push_unique(&mut parsed.invalid_operands, token_text.clone()),
                },
                "ext" => {
                    let mut any = false;
                    for extension in operand
                        .split([',', ';', '|'])
                        .map(|piece| piece.trim().trim_start_matches('.').to_lowercase())
                        .filter(|piece| !piece.is_empty())
                    {
                        if extension.chars().all(|character| character.is_alphanumeric() || character == '.')
                        {
                            parsed.filters.extensions.push(extension);
                            any = true;
                        }
                    }
                    if !any {
                        push_unique(&mut parsed.invalid_operands, token_text.clone());
                    }
                }
                "size" => match parse_size_filter(&operand) {
                    Some(filter) => parsed.filters.sizes.push(filter),
                    None => push_unique(&mut parsed.invalid_operands, token_text.clone()),
                },
                "dm" | "datemodified" => {
                    match parse_date_filter(&operand, now_ms, utc_offset_minutes) {
                        Some(filter) => parsed.filters.modified.push(filter),
                        None => push_unique(&mut parsed.invalid_operands, token_text.clone()),
                    }
                }
                "path" => {
                    let needle = operand.to_lowercase();
                    if needle.is_empty() {
                        push_unique(&mut parsed.invalid_operands, token_text.clone());
                    } else {
                        parsed.filters.path_contains = Some(needle);
                    }
                }
                "parent" => {
                    let needle = operand.to_lowercase();
                    if needle.is_empty() {
                        push_unique(&mut parsed.invalid_operands, token_text.clone());
                    } else {
                        parsed.filters.parent_contains = Some(needle);
                    }
                }
                "name" => {
                    let needle = operand.to_lowercase();
                    if needle.is_empty() {
                        push_unique(&mut parsed.invalid_operands, token_text.clone());
                    } else {
                        parsed.filters.name_contains = Some(needle);
                    }
                }
                "file" => {
                    parsed.filters.require_file = true;
                    if !operand.is_empty() {
                        free_text.push(operand);
                    }
                }
                "folder" => {
                    parsed.filters.require_directory = true;
                    let operand = operand.trim_end_matches('\\');
                    if !operand.is_empty() {
                        free_text.push(operand.to_string());
                    }
                }
                _ => {
                    // **未知算子** ⇒ 整条 token 原样退回自由文本，
                    // 保证老查询（含 Windows 路径 `C:\Users\x`）行为逐字不变。
                    free_text.push(token_text);
                }
            }

            continue;
        }

        // `*` / `?` 通配符：名字维度按通配符比对，
        // 候选池则用「去掉通配符后的词干」去找（否则候选池恒空）。
        if token_text.contains('*') || token_text.contains('?') {
            parsed
                .filters
                .wildcard_patterns
                .push(token_text.to_lowercase());
            let stem: String = token_text.chars().filter(|c| *c != '*' && *c != '?').collect();
            if !stem.is_empty() {
                free_text.push(stem);
            }
            continue;
        }

        if exact_word {
            parsed.filters.exact_words.push(lowered.clone());
        }

        free_text.push(token_text);
    }

    parsed.text = free_text.join(" ");
    parsed
}

/// 往列表里追加一个不重复的值（保序）。
fn push_unique(target: &mut Vec<String>, value: String) {
    if !target.contains(&value) {
        target.push(value);
    }
}

/// 分词结果：`text` 是词元文本，`quoted` 表示它来自 `"..."` 引号片段。
/// 分词结果。
///
/// `fully_quoted` 表示**整串**落在引号里（`"foo bar"`）——
/// 与「只是取值带引号」（`content:"secret"`）区分开：
/// 前者是字面短语，后者是「算子 + 引号取值」。
struct Token {
    text: String,
    fully_quoted: bool,
}

/// 引号感知分词。
///
/// 返回的每个 token 带一个 `fully_quoted` 标记：`"..."` 包裹的整串是一个 token。
fn tokenize(query: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    // 本 token 里出现过引号（不区分是整串还是取值）。
    let mut quoted = false;
    // 本 token 是**从引号里开始**的 —— 配合「引号已闭合」即可判定整串引号。
    let mut started_in_quotes = false;

    for character in query.chars() {
        if character == '"' {
            if !in_quotes {
                if current.is_empty() && !quoted {
                    started_in_quotes = true;
                }
                in_quotes = true;
            } else {
                in_quotes = false;
            }
            quoted = true;
            continue;
        }

        if character.is_whitespace() && !in_quotes {
            if !current.is_empty() || quoted {
                tokens.push(Token {
                    text: std::mem::take(&mut current),
                    fully_quoted: quoted && started_in_quotes && !in_quotes,
                });
                quoted = false;
                started_in_quotes = false;
            }
            continue;
        }

        current.push(character);
    }

    if !current.is_empty() || quoted {
        tokens.push(Token {
            text: current,
            fully_quoted: quoted && started_in_quotes && !in_quotes,
        });
    }

    tokens
}

/// `*.ext` ⇒ `ext`（小写、无点）。
fn wildcard_extension(token: &str) -> Option<String> {
    let lowered = token.to_lowercase();
    if !lowered.starts_with("*.") {
        return None;
    }

    let extension = &lowered[2..];
    if extension.is_empty() {
        return None;
    }
    if !extension
        .chars()
        .all(|character| character.is_alphanumeric() || character == '.')
    {
        return None;
    }

    Some(extension.to_string())
}

/// 解析 `size:` 的取值。
fn parse_size_filter(raw: &str) -> Option<SizeFilter> {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }

    if let Some(class) = SizeClass::parse(&text) {
        return Some(SizeFilter::Named(class));
    }

    // 区间：`1mb..10mb`。
    if let Some((lower_text, upper_text)) = text.split_once("..") {
        let lower = parse_size_bytes(lower_text)?;
        let upper = parse_size_bytes(upper_text)?;
        if lower > upper {
            return None;
        }
        return Some(SizeFilter::Range { lower, upper });
    }

    // 比较符：`>10mb` / `>=10mb` / `<10mb` / `<=10mb` / `=10mb`。
    let (comparator, remainder) = if let Some(rest) = text.strip_prefix(">=") {
        (SizeComparator::GreaterOrEqual, rest)
    } else if let Some(rest) = text.strip_prefix("<=") {
        (SizeComparator::LessOrEqual, rest)
    } else if let Some(rest) = text.strip_prefix('>') {
        (SizeComparator::Greater, rest)
    } else if let Some(rest) = text.strip_prefix('<') {
        (SizeComparator::Less, rest)
    } else if let Some(rest) = text.strip_prefix('=') {
        (SizeComparator::Equal, rest)
    } else {
        (SizeComparator::Equal, text.as_str())
    };

    let bytes = parse_size_bytes(remainder)?;
    Some(SizeFilter::Compare { comparator, bytes })
}

/// 解析带单位的字节数（**1024 进制**，与仓库既有的快速搜索数值口径一致）。
///
/// 支持 `b` / `k` / `kb` / `kib` / `m` / `mb` / `mib` / `g` / `gb` / `gib` /
/// `t` / `tb` / `tib`，允许小数（`1.5mb`）。
fn parse_size_bytes(raw: &str) -> Option<u64> {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }

    let split_at = text
        .find(|character: char| !(character.is_ascii_digit() || character == '.'))
        .unwrap_or(text.len());
    let (number_text, unit_text) = text.split_at(split_at);

    let number: f64 = number_text.parse().ok()?;
    if !number.is_finite() || number < 0.0 {
        return None;
    }

    let multiplier: u64 = match unit_text.trim() {
        "" | "b" => 1,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        "t" | "tb" | "tib" => 1024u64 * 1024 * 1024 * 1024,
        _ => return None,
    };

    let bytes = (number * multiplier as f64).round();
    if bytes < 0.0 || bytes > u64::MAX as f64 {
        return None;
    }
    Some(bytes as u64)
}

/// 解析 `dm:` 的取值。
fn parse_date_filter(raw: &str, now_ms: u64, utc_offset_minutes: i32) -> Option<DateFilter> {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }

    // 区间：`2026-01..2026-06`。
    if let Some((lower_text, upper_text)) = text.split_once("..") {
        let lower = resolve_date_point(lower_text.trim(), now_ms, utc_offset_minutes)?;
        let upper = resolve_date_point(upper_text.trim(), now_ms, utc_offset_minutes)?;
        if lower.1 < upper.0 {
            return None;
        }
        return Some(DateFilter {
            lower_ms: lower.0,
            upper_ms: upper.1,
        });
    }

    let (lower_ms, upper_ms) = resolve_date_point(&text, now_ms, utc_offset_minutes)?;
    Some(DateFilter {
        lower_ms,
        upper_ms,
    })
}

/// 把一个日期字面量解析成 UTC 毫秒闭区间。
fn resolve_date_point(
    text: &str,
    now_ms: u64,
    utc_offset_minutes: i32,
) -> Option<(u64, u64)> {
    let day_index = local_day_index(now_ms, utc_offset_minutes);
    let (year, month, _day) = civil_from_days(day_index);

    match text.trim().to_lowercase().as_str() {
        "today" | "今天" => {
            let (start, end) = local_day_range(day_index, utc_offset_minutes);
            Some((start, end))
        }
        "yesterday" | "昨天" => {
            let (start, end) = local_day_range(day_index - 1, utc_offset_minutes);
            Some((start, end))
        }
        "tomorrow" | "明天" => {
            let (start, end) = local_day_range(day_index + 1, utc_offset_minutes);
            Some((start, end))
        }
        "thisweek" | "本周" | "thisweek:" => {
            let start_day = week_start_day_index(day_index);
            let (start, _) = local_day_range(start_day, utc_offset_minutes);
            let (_, end) = local_day_range(start_day + 6, utc_offset_minutes);
            Some((start, end))
        }
        "lastweek" | "上周" => {
            let start_day = week_start_day_index(day_index) - 7;
            let (start, _) = local_day_range(start_day, utc_offset_minutes);
            let (_, end) = local_day_range(start_day + 6, utc_offset_minutes);
            Some((start, end))
        }
        "thismonth" | "本月" => {
            let (start, end) = month_range(year, month, utc_offset_minutes);
            Some((start, end))
        }
        "lastmonth" | "上月" => {
            let (previous_year, previous_month) = if month == 1 {
                (year - 1, 12)
            } else {
                (year, month - 1)
            };
            let (start, end) = month_range(previous_year, previous_month, utc_offset_minutes);
            Some((start, end))
        }
        "thisyear" | "今年" => {
            let (start, end) = year_range(year, utc_offset_minutes);
            Some((start, end))
        }
        "lastyear" | "去年" => {
            let (start, end) = year_range(year - 1, utc_offset_minutes);
            Some((start, end))
        }
        _ => {
            if let Some(relative) = parse_relative_duration(text) {
                let (unit, amount) = relative;
                let start = match unit {
                    RelativeUnit::Day => now_ms.saturating_sub(amount as u64 * 86_400_000),
                    RelativeUnit::Week => now_ms.saturating_sub(amount as u64 * 7 * 86_400_000),
                    RelativeUnit::Month => {
                        let (y, m, d) = civil_from_days(day_index);
                        let (y2, m2, d2) = subtract_months((y, m, d), amount as i64);
                        local_day_range(days_from_civil(y2, m2, d2), utc_offset_minutes).0
                    }
                    RelativeUnit::Year => {
                        let (y, m, d) = civil_from_days(day_index);
                        let (y2, m2, d2) = subtract_months((y, m, d), amount as i64 * 12);
                        local_day_range(days_from_civil(y2, m2, d2), utc_offset_minutes).0
                    }
                };
                return Some((start, now_ms));
            }

            parse_absolute_date(text, utc_offset_minutes)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RelativeUnit {
    Day,
    Week,
    Month,
    Year,
}

/// 解析相对时长：`7d` / `4w` / `3m` / `2y`（也接受 `7days` / `3months` 这种写法）。
fn parse_relative_duration(text: &str) -> Option<(RelativeUnit, u32)> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let split_at = trimmed.find(|character: char| !character.is_ascii_digit())?;
    let (amount_text, unit_text) = trimmed.split_at(split_at);
    let amount: u32 = amount_text.parse().ok()?;
    if amount == 0 {
        return None;
    }

    let unit = match unit_text.trim().to_ascii_lowercase().as_str() {
        "d" | "day" | "days" => RelativeUnit::Day,
        "w" | "week" | "weeks" => RelativeUnit::Week,
        "m" | "month" | "months" => RelativeUnit::Month,
        "y" | "year" | "years" => RelativeUnit::Year,
        _ => return None,
    };

    Some((unit, amount))
}

/// 解析绝对日期：`2026` / `2026-12` / `2026-12-18` / `20261218`。
fn parse_absolute_date(text: &str, utc_offset_minutes: i32) -> Option<(u64, u64)> {
    let trimmed = text.trim();

    if let Some((year, month, day)) = parse_ymd(trimmed) {
        let day_index = days_from_civil(year, month, day);
        let (start, end) = local_day_range(day_index, utc_offset_minutes);
        return Some((start, end));
    }

    if let Some((year, month)) = parse_ym(trimmed) {
        let (start, end) = month_range(year, month, utc_offset_minutes);
        return Some((start, end));
    }

    if let Ok(year) = trimmed.parse::<i64>() {
        if (1..=9999).contains(&year) {
            let (start, end) = year_range(year, utc_offset_minutes);
            return Some((start, end));
        }
    }

    None
}

/// 解析 `YYYY-MM-DD` / `YYYYMMDD`。
fn parse_ymd(text: &str) -> Option<(i64, u32, u32)> {
    let digits: String = text.chars().filter(|character| character.is_ascii_digit()).collect();

    if digits.len() == 8 && (text.contains('-') || text.contains('/')) {
        let year = digits[0..4].parse::<i64>().ok()?;
        let month = digits[4..6].parse::<u32>().ok()?;
        let day = digits[6..8].parse::<u32>().ok()?;
        if valid_ymd(year, month, day) {
            return Some((year, month, day));
        }
        return None;
    }

    if digits.len() == 8 && !text.contains('-') && !text.contains('/') {
        let year = digits[0..4].parse::<i64>().ok()?;
        let month = digits[4..6].parse::<u32>().ok()?;
        let day = digits[6..8].parse::<u32>().ok()?;
        if valid_ymd(year, month, day) {
            return Some((year, month, day));
        }
    }

    None
}

/// 解析 `YYYY-MM`。
fn parse_ym(text: &str) -> Option<(i64, u32)> {
    let trimmed = text.trim();
    if trimmed.len() != 7 {
        return None;
    }
    let mut parts = trimmed.split('-');
    let year_text = parts.next()?;
    let month_text = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let year = year_text.parse::<i64>().ok()?;
    let month = month_text.parse::<u32>().ok()?;
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    Some((year, month))
}

fn valid_ymd(year: i64, month: u32, day: u32) -> bool {
    (1..=9999).contains(&year) && (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

/// 本地日历日序号（自 1970-01-01 起的天数）。
fn local_day_index(now_ms: u64, utc_offset_minutes: i32) -> i64 {
    let local_ms = now_ms as i64 + utc_offset_minutes as i64 * 60_000;
    local_ms.div_euclid(MILLIS_PER_DAY)
}

/// 本地日历日序号 ⇒ UTC 毫秒闭区间。
fn local_day_range(day_index: i64, utc_offset_minutes: i32) -> (u64, u64) {
    let start = day_index * MILLIS_PER_DAY - utc_offset_minutes as i64 * 60_000;
    let end = start + MILLIS_PER_DAY - 1;
    (start.max(0) as u64, end.max(0) as u64)
}

/// 本周起始日（**周一**为一周之始）。
fn week_start_day_index(day_index: i64) -> i64 {
    // 1970-01-01（day 0）是周四 ⇒ weekday（0 = 周日）= (day + 4) % 7。
    let weekday = (day_index + 4).rem_euclid(7);
    day_index - ((weekday + 6) % 7)
}

/// 某个月 ⇒ UTC 毫秒闭区间。
fn month_range(year: i64, month: u32, utc_offset_minutes: i32) -> (u64, u64) {
    let start_day = days_from_civil(year, month, 1);
    let end_day = start_day + days_in_month(year, month) as i64 - 1;
    (
        local_day_range(start_day, utc_offset_minutes).0,
        local_day_range(end_day, utc_offset_minutes).1,
    )
}

/// 某一年 ⇒ UTC 毫秒闭区间。
fn year_range(year: i64, utc_offset_minutes: i32) -> (u64, u64) {
    let start_day = days_from_civil(year, 1, 1);
    let end_day = start_day + days_in_year(year) - 1;
    (
        local_day_range(start_day, utc_offset_minutes).0,
        local_day_range(end_day, utc_offset_minutes).1,
    )
}

/// 某一年有多少天（365 或 366）。
///
/// 不能用 `days_in_month(year, 12)` 顶替 —— 那是**十二月**的天数（31 天），
/// 用它算出来的「整年区间」只有一个月长。
fn days_in_year(year: i64) -> i64 {
    if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
        366
    } else {
        365
    }
}

/// 月份回退（日期溢出时夹到当月最后一天）。
fn subtract_months(civil: (i64, u32, u32), months: i64) -> (i64, u32, u32) {
    let (year, month, day) = civil;
    let total = year * 12 + (month as i64 - 1) - months;
    let new_year = total.div_euclid(12);
    let new_month = total.rem_euclid(12) as u32 + 1;
    let new_day = day.min(days_in_month(new_year, new_month));
    (new_year, new_month, new_day)
}

/// 参与过滤比对的候选条目。
pub(super) struct FilterCandidate<'a> {
    pub(super) name: &'a str,
    pub(super) path: &'a str,
    pub(super) ext: Option<&'a str>,
    pub(super) is_file: bool,
    pub(super) is_dir: bool,
    pub(super) size: u64,
    pub(super) modified_time: u64,
}

/// 逐条比对过滤条件。**全部满足**才算命中。
pub(super) fn matches_filters(filters: &SearchFilters, candidate: &FilterCandidate<'_>) -> bool {
    if filters.is_empty() {
        return true;
    }

    if filters.require_file && !candidate.is_file {
        return false;
    }
    if filters.require_directory && !candidate.is_dir {
        return false;
    }
    if filters.require_file && filters.require_directory {
        return false;
    }

    if !filters.categories.is_empty() {
        let matched = filters
            .categories
            .iter()
            .any(|category| matches_category(*category, candidate));
        if !matched {
            return false;
        }
    }

    if !filters.extensions.is_empty() {
        let name_lower = candidate.name.to_lowercase();
        let matched = filters
            .extensions
            .iter()
            .any(|extension| matches_extension(extension, candidate.ext, &name_lower));
        if !matched {
            return false;
        }
    }

    for filter in &filters.sizes {
        if !filter.matches(candidate.size) {
            return false;
        }
    }

    for filter in &filters.modified {
        // 修改时间取不到（0）时**不算命中** —— 否则「今天修改过」会把
        // 全部时间未知的条目都捞进来。
        if candidate.modified_time == 0 {
            return false;
        }
        if candidate.modified_time < filter.lower_ms || candidate.modified_time > filter.upper_ms {
            return false;
        }
    }

    if let Some(needle) = &filters.path_contains {
        if !candidate.path.to_lowercase().contains(needle) {
            return false;
        }
    }

    if let Some(needle) = &filters.parent_contains {
        let parent = parent_path_lower(candidate.path);
        if !parent.contains(needle) {
            return false;
        }
    }

    if let Some(needle) = &filters.name_contains {
        if !candidate.name.to_lowercase().contains(needle) {
            return false;
        }
    }

    let name_lower = candidate.name.to_lowercase();

    for word in &filters.exact_words {
        if !contains_exact_word(&name_lower, word) {
            return false;
        }
    }

    for phrase in &filters.exact_phrases {
        if !name_lower.contains(phrase.as_str()) {
            return false;
        }
    }

    for pattern in &filters.wildcard_patterns {
        if !glob_matches(pattern, &name_lower) {
            return false;
        }
    }

    true
}

/// 类型分类是否命中。
fn matches_category(category: EntryCategory, candidate: &FilterCandidate<'_>) -> bool {
    match category {
        EntryCategory::Folder => candidate.is_dir,
        _ => {
            if !candidate.is_file {
                return false;
            }
            match candidate.ext {
                Some(extension) => {
                    category_of_extension(extension.to_lowercase().as_str()) == Some(category)
                }
                None => false,
            }
        }
    }
}

/// 扩展名是否命中。
///
/// 单段扩展名（`pdf`）比对 `ext` 字段；**多段扩展名**（`tar.gz`）比对文件名后缀
/// —— 因为索引里只有最后一段扩展名（`path_extension_lowercase`）。
fn matches_extension(filter: &str, extension: Option<&str>, name_lower: &str) -> bool {
    if filter.contains('.') {
        return name_lower.ends_with(filter) && {
            // `ends_with("tar.gz")` 会把 `xtar.gz` 也算命中 ⇒ 补一个边界判定。
            let boundary = name_lower.len() - filter.len();
            boundary == 0 || !name_lower.as_bytes()[boundary - 1].is_ascii_alphanumeric()
        };
    }

    match extension {
        Some(extension) => extension.eq_ignore_ascii_case(filter),
        None => false,
    }
}

/// 父目录路径（小写）。
fn parent_path_lower(path: &str) -> String {
    match std::path::Path::new(path).parent() {
        Some(parent) => parent.to_string_lossy().to_lowercase(),
        None => String::new(),
    }
}

/// 名字里是否出现**整词**命中。
fn contains_exact_word(name_lower: &str, word_lower: &str) -> bool {
    name_lower
        .split(|character: char| !character.is_alphanumeric())
        .any(|segment| segment == word_lower)
}

/// 通配符匹配（`*` = 零个或多个字符，`?` = 单个字符），大小写不敏感。
fn glob_matches(pattern_lower: &str, text_lower: &str) -> bool {
    let pattern: Vec<char> = pattern_lower.chars().collect();
    let text: Vec<char> = text_lower.chars().collect();

    let mut matched = vec![vec![false; text.len() + 1]; pattern.len() + 1];
    matched[0][0] = true;

    for pattern_index in 1..=pattern.len() {
        if pattern[pattern_index - 1] == '*' {
            matched[pattern_index][0] = matched[pattern_index - 1][0];
        }
    }

    for pattern_index in 1..=pattern.len() {
        for text_index in 1..=text.len() {
            matched[pattern_index][text_index] = if pattern[pattern_index - 1] == '*' {
                matched[pattern_index - 1][text_index] || matched[pattern_index][text_index - 1]
            } else if pattern[pattern_index - 1] == '?'
                || pattern[pattern_index - 1] == text[text_index - 1]
            {
                matched[pattern_index - 1][text_index - 1]
            } else {
                false
            };
        }
    }

    matched[pattern.len()][text.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 固定「现在」：2026-12-18 12:00:00 UTC（东八区 = 20:00 本地）。
    const NOW_MS: u64 = 1_797_595_200_000;
    const OFFSET: i32 = 480;

    fn parse(query: &str) -> ParsedEverythingQuery {
        parse_everything_query_at(query, NOW_MS, OFFSET)
    }

    #[test]
    fn plain_query_keeps_its_text_untouched() {
        let parsed = parse("report 2026");
        assert_eq!(parsed.text, "report 2026");
        assert!(parsed.filters.is_empty());
        assert!(parsed.error_message().is_none());
    }

    #[test]
    fn unknown_operator_falls_back_to_free_text() {
        let parsed = parse("foo:bar baz");
        assert_eq!(parsed.text, "foo:bar baz");
        assert!(parsed.filters.is_empty());
        assert!(parsed.error_message().is_none());
    }

    #[test]
    fn windows_path_is_not_treated_as_an_operator() {
        let parsed = parse("C:\\Users\\kizemo\\notes.txt");
        assert_eq!(parsed.text, "C:\\Users\\kizemo\\notes.txt");
        assert!(parsed.filters.is_empty());
    }

    #[test]
    fn type_operator_is_parsed() {
        let parsed = parse("type:folder");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.filters.categories, vec![EntryCategory::Folder]);
    }

    #[test]
    fn unknown_type_value_is_reported_as_invalid() {
        let parsed = parse("type:banana");
        assert_eq!(parsed.invalid_operands, vec!["type:banana".to_string()]);
        assert!(parsed
            .error_message()
            .unwrap()
            .starts_with(INVALID_OPERAND_PREFIX));
    }

    #[test]
    fn unsupported_operator_is_reported() {
        let parsed = parse("content:\"secret\"");
        assert_eq!(parsed.unsupported_operators, vec!["content".to_string()]);
        assert!(parsed
            .error_message()
            .unwrap()
            .starts_with(UNSUPPORTED_OPERATOR_PREFIX));
    }

    #[test]
    fn extension_operator_and_wildcard_extension_are_parsed() {
        let parsed = parse("ext:pdf *.docx");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.filters.extensions, vec!["pdf", "docx"]);
    }

    #[test]
    fn multiple_extensions_use_or_semantics() {
        let parsed = parse("ext:pdf,docx");
        assert_eq!(parsed.filters.extensions, vec!["pdf", "docx"]);
    }

    #[test]
    fn size_comparison_and_range_are_parsed() {
        let parsed = parse("size:>10mb size:1mb..10mb");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.filters.sizes.len(), 2);
    }

    #[test]
    fn size_named_class_is_parsed() {
        let parsed = parse("size:large");
        assert_eq!(parsed.filters.sizes.len(), 1);
        assert!(matches!(parsed.filters.sizes[0], SizeFilter::Named(SizeClass::Large)));
    }

    #[test]
    fn size_units_use_1024_base() {
        assert_eq!(parse_size_bytes("1kb"), Some(1024));
        assert_eq!(parse_size_bytes("1mb"), Some(1024 * 1024));
        assert_eq!(parse_size_bytes("1.5mb"), Some(1_572_864));
        assert_eq!(parse_size_bytes("10"), Some(10));
        assert_eq!(parse_size_bytes("abc"), None);
    }

    #[test]
    fn date_keywords_are_parsed() {
        let parsed = parse("dm:today dm:7d");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.filters.modified.len(), 2);
    }

    #[test]
    fn today_range_covers_exactly_one_local_day() {
        let parsed = parse("dm:today");
        let filter = parsed.filters.modified[0];
        let span_ms = filter.upper_ms - filter.lower_ms + 1;
        assert_eq!(span_ms, MILLIS_PER_DAY as u64);
    }

    #[test]
    fn absolute_month_range_covers_the_whole_month() {
        let parsed = parse("dm:2026-11");
        let filter = parsed.filters.modified[0];
        let span_ms = filter.upper_ms - filter.lower_ms + 1;
        assert_eq!(span_ms, 30 * MILLIS_PER_DAY as u64);
    }

    #[test]
    fn absolute_year_range_covers_the_whole_year() {
        let parsed = parse("dm:2026");
        let filter = parsed.filters.modified[0];
        let span_ms = filter.upper_ms - filter.lower_ms + 1;
        assert_eq!(span_ms, 365 * MILLIS_PER_DAY as u64);
    }

    #[test]
    fn relative_month_offset_uses_calendar_months() {
        let parsed = parse("dm:3m");
        let filter = parsed.filters.modified[0];
        // 2026-12-18 往前 3 个月 = 2026-09-18。
        let (year, month, day) = civil_from_days(local_day_index(filter.lower_ms, OFFSET));
        assert_eq!((year, month, day), (2026, 9, 18));
    }

    #[test]
    fn path_and_parent_operators_are_parsed() {
        let parsed = parse("path:downloads parent:projects");
        assert_eq!(parsed.filters.path_contains.as_deref(), Some("downloads"));
        assert_eq!(
            parsed.filters.parent_contains.as_deref(),
            Some("projects")
        );
    }

    #[test]
    fn file_and_folder_operators_restrict_the_entry_type() {
        let parsed = parse("file:report");
        assert!(parsed.filters.require_file);
        assert!(!parsed.filters.require_directory);
        assert_eq!(parsed.text, "report");

        let parsed = parse("folder:report");
        assert!(parsed.filters.require_directory);
        assert_eq!(parsed.text, "report");
    }

    #[test]
    fn exact_prefix_is_recorded_as_whole_word() {
        let parsed = parse("'report");
        assert_eq!(parsed.filters.exact_words, vec!["report".to_string()]);
        assert_eq!(parsed.text, "report");
    }

    #[test]
    fn quoted_phrase_is_recorded_as_exact_phrase() {
        let parsed = parse("\"年度 总结\"");
        assert_eq!(parsed.filters.exact_phrases, vec!["年度 总结".to_string()]);
    }

    #[test]
    fn wildcard_keeps_the_stem_as_free_text() {
        let parsed = parse("repor*");
        assert_eq!(parsed.filters.wildcard_patterns, vec!["repor*".to_string()]);
        assert_eq!(parsed.text, "repor");
    }

    #[test]
    fn folder_backslash_form_is_parsed_as_path_contains() {
        let parsed = parse("folder\\downloads");
        assert_eq!(parsed.filters.path_contains.as_deref(), Some("downloads"));
    }

    #[test]
    fn filters_match_by_type_and_extension() {
        let filters = SearchFilters {
            categories: vec![EntryCategory::Image],
            extensions: vec!["png".to_string()],
            ..SearchFilters::default()
        };

        let png = FilterCandidate {
            name: "photo.png",
            path: "C:\\pics\\photo.png",
            ext: Some("png"),
            is_file: true,
            is_dir: false,
            size: 1024,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&filters, &png));

        let jpg = FilterCandidate {
            name: "photo.jpg",
            ext: Some("jpg"),
            ..png
        };
        assert!(!matches_filters(&filters, &jpg));

        let folder = FilterCandidate {
            name: "pics",
            path: "C:\\pics",
            ext: None,
            is_file: false,
            is_dir: true,
            size: 0,
            modified_time: NOW_MS,
        };
        assert!(!matches_filters(&filters, &folder));
    }

    #[test]
    fn size_filter_rejects_out_of_range_entries() {
        let filters = SearchFilters {
            sizes: vec![SizeFilter::Compare {
                comparator: SizeComparator::Greater,
                bytes: 10 * 1024 * 1024,
            }],
            ..SearchFilters::default()
        };

        let big = FilterCandidate {
            name: "big.bin",
            path: "C:\\big.bin",
            ext: Some("bin"),
            is_file: true,
            is_dir: false,
            size: 20 * 1024 * 1024,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&filters, &big));

        let small = FilterCandidate {
            size: 1024,
            ..big
        };
        assert!(!matches_filters(&filters, &small));
    }

    #[test]
    fn date_filter_rejects_entries_outside_the_window() {
        let parsed = parse("dm:today");
        let filters = parsed.filters;
        let inside = FilterCandidate {
            name: "a.txt",
            path: "C:\\a.txt",
            ext: Some("txt"),
            is_file: true,
            is_dir: false,
            size: 1,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&filters, &inside));

        let outside = FilterCandidate {
            modified_time: NOW_MS - 10 * MILLIS_PER_DAY as u64,
            ..inside
        };
        assert!(!matches_filters(&filters, &outside));

        let unknown = FilterCandidate {
            modified_time: 0,
            ..inside
        };
        assert!(!matches_filters(&filters, &unknown));
    }

    #[test]
    fn glob_matching_handles_star_and_question_mark() {
        assert!(glob_matches("report*", "report.docx"));
        assert!(glob_matches("*.png", "logo.png"));
        assert!(!glob_matches("*.png", "logo.jpg"));
        assert!(glob_matches("rep?rt", "report"));
        assert!(!glob_matches("rep?rt", "repor"));
    }

    #[test]
    fn multi_part_extension_matches_the_file_name_suffix() {
        let filters = SearchFilters {
            extensions: vec!["tar.gz".to_string()],
            ..SearchFilters::default()
        };

        let archive = FilterCandidate {
            name: "backup.tar.gz",
            path: "C:\\backup.tar.gz",
            ext: Some("gz"),
            is_file: true,
            is_dir: false,
            size: 10,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&filters, &archive));

        let other = FilterCandidate {
            name: "xtar.gz",
            ext: Some("gz"),
            ..archive
        };
        assert!(!matches_filters(&filters, &other));
    }

    #[test]
    fn exact_word_filter_requires_whole_word() {
        let filters = SearchFilters {
            exact_words: vec!["report".to_string()],
            ..SearchFilters::default()
        };

        let hit = FilterCandidate {
            name: "monthly report.docx",
            path: "C:\\monthly report.docx",
            ext: Some("docx"),
            is_file: true,
            is_dir: false,
            size: 1,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&filters, &hit));

        let miss = FilterCandidate {
            name: "reporter.docx",
            ..hit
        };
        assert!(!matches_filters(&filters, &miss));
    }

    #[test]
    fn parsed_question_mark_wildcard_matches_a_single_character() {
        let parsed = parse("rep?rt*.docx");
        assert_eq!(parsed.filters.wildcard_patterns, vec!["rep?rt*.docx".to_string()]);

        let hit = FilterCandidate {
            name: "report.docx",
            path: "C:\\report.docx",
            ext: Some("docx"),
            is_file: true,
            is_dir: false,
            size: 1,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&parsed.filters, &hit));

        // `?` 只顶一个字符：少一个字符就不该命中。
        let miss = FilterCandidate {
            name: "repor.docx",
            ..hit
        };
        assert!(!matches_filters(&parsed.filters, &miss));
    }

    #[test]
    fn parsed_exact_word_and_quoted_phrase_match_end_to_end() {
        let parsed = parse("\"年度 总结\" 'report");
        assert_eq!(parsed.filters.exact_phrases, vec!["年度 总结".to_string()]);
        assert_eq!(parsed.filters.exact_words, vec!["report".to_string()]);

        let hit = FilterCandidate {
            name: "report 年度 总结.docx",
            path: "C:\\report 年度 总结.docx",
            ext: Some("docx"),
            is_file: true,
            is_dir: false,
            size: 1,
            modified_time: NOW_MS,
        };
        assert!(matches_filters(&parsed.filters, &hit));

        // 精确前缀只认整词：`reporter` 不该命中。
        let miss_word = FilterCandidate {
            name: "reporter 年度 总结.docx",
            ..hit
        };
        assert!(!matches_filters(&parsed.filters, &miss_word));

        // 引号短语要保持空格：短语中间少了空格就不命中。
        let miss_phrase = FilterCandidate {
            name: "report 年度总结.docx",
            ..hit
        };
        assert!(!matches_filters(&parsed.filters, &miss_phrase));
    }
}
