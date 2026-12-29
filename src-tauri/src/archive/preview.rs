// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// FORK-MODIFICATION 2026-12-28（批次 195）：归档内文件的只读文本预览。
//
// 只读、不落盘、不解压到临时目录：正文直接从归档流里读出来再解码，
// 格式无关（zip / tar / tar.gz / tar.bz2 / tar.xz / 7z / rar 都走同一条路）。
//
// FORK-MODIFICATION 2026-12-28（批次 197）：预览的边界。
//
//   · 二进制判定不只看 `0x00`：除 `\t \r \n` 外的控制字符占比过高也算二进制；
//   · 编码判定换了顺序与判据：UTF-8 严格 → Shift_JIS 假名预判 → GBK → Big5
//     → GB18030 → Windows-1252（GB18030 几乎接受任意字节序列，排前面会把
//     日文与繁体一并吞掉）；
//   · 条目被读取上限切在半截多字节字符上时，允许丢掉末尾 1–4 个字节再解，
//     不再退化成一串 Windows-1252 乱码；
//   · 正文显示上限 8 K 字符 / 500 行：几百 KB 的正文丢进带 `word-wrap` 的
//     文本控件会把排版算崩（实测 Slint 在 euclid 的 `cast().unwrap()` panic，
//     窗口随即变成 0×0），所以正文与提示文案都按实际截断原因生成。
//
// FORK-MODIFICATION 2026-12-28（批次 198）：预览分页。
//
//   · 8 K 字符 / 500 行从「整篇的显示上限」变成「一页的预算」，翻页可以
//     看到后面的内容；
//   · 切页按字符预算走（必要时在行中间切），所以一行几十万字符的文件
//     也不会再把排版算崩 —— 批次 197 的崩溃正是这么来的；
//   · 读取上限从 512 KB 提到 4 MB：能翻页的文件才算真的能翻；读不满的
//     条目照实提示「只预览了开头一部分」。
//   · 解码结果（`PreviewContent`）与分页（`ArchivePreview`）拆成两层，
//     翻页时不必重新读一遍归档。

use std::path::Path;

use encoding_rs::Encoding;

/// 预览一次最多读取的字节数（超出的部分丢弃并在界面上提示）。
pub const MAX_PREVIEW_BYTES: usize = 4 * 1024 * 1024;

/// 一页正文最多显示多少个字符（超出的部分切到下一页）。
///
/// 归档里可能有几十兆的文本；整段丢进界面里的文本控件会让排版变很久，
/// 几百 KB 时更会直接算崩（`euclid` 的 `cast().unwrap()` panic）。
/// 所以一页显示到这里为止，剩下的切到下一页。
pub const MAX_DISPLAY_CHARS: usize = 8 * 1024;

/// 一页正文最多显示多少行（超出的部分切到下一页）。
///
/// 每行只有一个字符的文本在字符上限之内也能有几十万行，
/// 排版高度同样会算崩，所以行数也要封顶。
pub const MAX_DISPLAY_LINES: usize = 500;

/// 二进制嗅探只看开头这么多字节。
const BINARY_SNIFF_BYTES: usize = 8 * 1024;

/// 控制字符占比超过这个百分比就判二进制（`\t` / `\r` / `\n` 不算）。
const BINARY_CONTROL_RATIO_PERCENT: usize = 5;

/// UTF-8 之外的解码候选；顺序即优先级。
const DECODE_CANDIDATES: &[(&str, &str)] = &[
    ("gbk", "GBK"),
    ("big5", "Big5"),
    ("gb18030", "GB18030"),
    ("windows-1252", "Windows-1252"),
];

/// 归档条目的解码结果（还没有分页）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewContent {
    /// 条目名（含扩展名，不含目录）。
    pub name: String,
    /// 归档协议路径（`<archive>/<inner>`）。
    pub path: String,
    /// 解码后的完整正文；二进制条目为空。
    pub text: String,
    /// 实际使用的字符编码名称。
    pub encoding: String,
    /// 条目的原始大小（字节）。
    pub size: u64,
    /// 条目是否大于读取上限（正文没有覆盖全文）。
    pub truncated: bool,
    /// 条目是否为二进制（没有文本正文）。
    pub binary: bool,
}

/// 一个归档条目的只读预览结果（其中一页）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivePreview {
    /// 条目名（含扩展名，不含目录）。
    pub name: String,
    /// 归档协议路径（`<archive>/<inner>`）。
    pub path: String,
    /// 本页正文；二进制条目为空。
    pub text: String,
    /// 实际使用的字符编码名称。
    pub encoding: String,
    /// 条目的原始大小（字节）。
    pub size: u64,
    /// 条目是否大于读取上限（正文没有覆盖全文）。
    pub truncated: bool,
    /// 条目是否为二进制（没有文本正文）。
    pub binary: bool,
    /// 提示（为空表示没有提示）；文案按实际发生的事生成。
    pub note: String,
    /// 当前页（0 基）。
    pub page: usize,
    /// 总页数（至少 1）。
    pub page_count: usize,
    /// 正文总行数。
    pub total_lines: usize,
    /// 正文字符总数。
    pub total_chars: usize,
}

/// 读取归档内一个文件条目的解码结果（还没有分页）。
///
/// `path` 是归档协议路径（`<archive>/<inner>`），必须指向文件条目。
/// 读取失败返回错误信息（调用方弹提示），二进制与读不满不是错误。
pub fn read_preview_content(path: &str) -> Result<PreviewContent, String> {
    read_preview_content_with_password(path, None)
}

/// Batch 201: `read_preview_content` with the password of an encrypted zip /
/// 7z / rar archive. `password = None` keeps the old behaviour.
pub fn read_preview_content_with_password(
    path: &str,
    password: Option<&str>,
) -> Result<PreviewContent, String> {
    let entry = crate::archive::browse::read_archive_entry_bytes_with_password(
        path,
        Some(MAX_PREVIEW_BYTES),
        password,
    )?;
    let size = crate::archive::browse::stat_archive_entry_with_password(path, password)
        .map(|stat| stat.size)
        .unwrap_or(entry.bytes.len() as u64);
    let name = Path::new(path)
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());

    if looks_binary(&entry.bytes) {
        return Ok(PreviewContent {
            name,
            path: path.to_string(),
            text: String::new(),
            encoding: String::new(),
            size,
            truncated: entry.truncated,
            binary: true,
        });
    }

    let (text, encoding) = decode_text(&entry.bytes);
    Ok(PreviewContent {
        name,
        path: path.to_string(),
        text,
        encoding,
        size,
        truncated: entry.truncated,
        binary: false,
    })
}

/// 读取归档内一个文件条目的第 `page` 页预览（`page` 从 0 起）。
pub fn preview_archive_entry_page(path: &str, page: usize) -> Result<ArchivePreview, String> {
    let content = read_preview_content(path)?;
    Ok(paginate(&content, page))
}

/// 读取归档内一个文件条目的第一页预览。
pub fn preview_archive_entry(path: &str) -> Result<ArchivePreview, String> {
    preview_archive_entry_page(path, 0)
}

/// 把解码后的正文切出指定的一页。
///
/// `page` 超出范围时落在最后一页。文案按实际发生的事生成：读不满的条目
/// 才给提示，其余情况下提示交给翻页条。
pub fn paginate(content: &PreviewContent, page: usize) -> ArchivePreview {
    let pages = split_into_pages(&content.text);
    let page_count = pages.len().max(1);
    let page = page.min(page_count - 1);
    let text = pages
        .get(page)
        .map(|value| value.trim_end_matches('\n').to_string())
        .unwrap_or_default();
    let note = if content.truncated {
        format!(
            "内容较长，仅预览了前 {} 的内容。",
            human_bytes(MAX_PREVIEW_BYTES)
        )
    }
    else {
        String::new()
    };

    ArchivePreview {
        name: content.name.clone(),
        path: content.path.clone(),
        text,
        encoding: content.encoding.clone(),
        size: content.size,
        truncated: content.truncated,
        binary: content.binary,
        note,
        page,
        page_count,
        total_lines: content.text.lines().count(),
        total_chars: content.text.chars().count(),
    }
}

/// 把正文切成若干页：每页最多 `MAX_DISPLAY_CHARS` 个字符、最多
/// `MAX_DISPLAY_LINES` 行。
///
/// 字符预算先到就在行中间切 —— 一行几十万字符的文件因此也不会把排版算崩；
/// 行预算先到就在行尾切。返回每一页的正文。
fn split_into_pages(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut pages: Vec<&str> = Vec::new();
    let mut start = 0usize;
    let mut chars = 0usize;
    let mut lines = 0usize;
    for (offset, ch) in text.char_indices() {
        let end = offset + ch.len_utf8();
        chars += 1;
        let is_newline = ch == '\n';
        if is_newline {
            lines += 1;
        }
        if chars >= MAX_DISPLAY_CHARS {
            pages.push(&text[start..end]);
            start = end;
            chars = 0;
            lines = 0;
        }
        else if is_newline && lines >= MAX_DISPLAY_LINES {
            pages.push(&text[start..end]);
            start = end;
            chars = 0;
            lines = 0;
        }
    }
    if start < text.len() {
        pages.push(&text[start..]);
    }
    pages
}

/// 把字节数写成人类看得懂的量（只用于提示文案）。
///
/// 单位写法与 `native_ui::format_size` 保持一致（KB / MB，一位小数）。
fn human_bytes(bytes: usize) -> String {
    const UNITS: [&str; 2] = ["KB", "MB"];
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{:.1} {}", value, UNITS[unit])
}

/// 二进制判定：开头 8 KB 里有 `0x00`，或者控制字符占比过高。
fn looks_binary(bytes: &[u8]) -> bool {
    let sniff = &bytes[..bytes.len().min(BINARY_SNIFF_BYTES)];
    if sniff.is_empty() {
        return false;
    }
    if sniff.contains(&0u8) {
        return true;
    }
    let control = sniff.iter().filter(|byte| is_control_byte(**byte)).count();
    control * 100 > sniff.len() * BINARY_CONTROL_RATIO_PERCENT
}

/// 是不是控制字符（`\t` / `\r` / `\n` 不算，它们在文本里很常见）。
fn is_control_byte(byte: u8) -> bool {
    match byte {
        0x09 | 0x0A | 0x0D => false,
        0x00..=0x1F | 0x7F => true,
        _ => false,
    }
}

/// 按优先级解码正文：UTF-8 严格 → Shift_JIS（假名预判）→ GBK → Big5
/// → GB18030 → Windows-1252。
///
/// 全部候选都失败时返回空正文与空编码名（调用方按「无法解码」处理）。
fn decode_text(bytes: &[u8]) -> (String, String) {
    match std::str::from_utf8(bytes) {
        Ok(text) => return (text.to_string(), "UTF-8".to_string()),
        // 只是末尾被截断（多字节字符被切了一半）：保留有效前缀即可。
        Err(error) if error.error_len().is_none() => {
            let prefix = &bytes[..error.valid_up_to()];
            return (
                String::from_utf8_lossy(prefix).into_owned(),
                "UTF-8".to_string(),
            );
        }
        Err(_) => {}
    }

    // 日文预判：GBK 与 Big5 的字节常常也能被对方无错解出「像中文」的正文，
    // 只有真正的 Shift_JIS 文本才会解出假名，所以先看这一条。
    // 这一步不做尾部裁剪：宁可漏判日文，也不要因为裁掉一个字节而误判。
    if let Some(text) = decode_with_candidate(bytes, "shift_jis", false) {
        if contains_kana(&text) {
            return (text, "Shift_JIS".to_string());
        }
    }

    for (label, display_name) in DECODE_CANDIDATES.iter().copied() {
        if let Some(text) = decode_with_candidate(bytes, label, true) {
            return (text, display_name.to_string());
        }
    }

    (String::new(), String::new())
}

/// 用一个候选编码解码正文。
///
/// `allow_trim` 为真时允许把末尾最多 4 个字节切掉再解（多字节字符最多 4 字节）：
/// 条目被读取上限切在半截字符上、或文件本身就是半截字符时，
/// 不裁掉这几字节就会退化成一串 Windows-1252 乱码。
fn decode_with_candidate(bytes: &[u8], label: &str, allow_trim: bool) -> Option<String> {
    let Some(encoding) = Encoding::for_label(label.as_bytes()) else {
        return None;
    };
    let mut candidate = bytes;
    let mut trimmed = 0usize;
    loop {
        let (text, _, had_errors) = encoding.decode(candidate);
        if !had_errors {
            return Some(text.into_owned());
        }
        if !allow_trim || trimmed >= 4 || candidate.is_empty() {
            return None;
        }
        candidate = &candidate[..candidate.len() - 1];
        trimmed += 1;
    }
}

/// 正文里有没有全角假名（半角片假名不算）。
fn contains_kana(text: &str) -> bool {
    text.chars().any(|value| {
        let code = value as u32;
        (0x3040..=0x30FF).contains(&code) || (0x31F0..=0x31FF).contains(&code)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn build_zip(dir: &tempfile::TempDir, name: &str, content: &[u8]) -> String {
        let path = dir.path().join(name);
        let mut writer = ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = SimpleFileOptions::default();
        writer.start_file("docs/readme.txt", options).unwrap();
        writer.write_all(content).unwrap();
        writer.finish().unwrap();
        path.to_string_lossy().replace('\\', "/")
    }

    fn preview_of(archive: &str) -> ArchivePreview {
        preview_archive_entry(&format!("{archive}/docs/readme.txt")).unwrap()
    }

    fn page_of(archive: &str, page: usize) -> ArchivePreview {
        preview_archive_entry_page(&format!("{archive}/docs/readme.txt"), page).unwrap()
    }

    #[test]
    fn preview_reads_utf8_text() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = build_zip(&dir, "demo.zip", b"hello\nworld\n");
        let preview = preview_of(&archive);
        assert_eq!(preview.text, "hello\nworld");
        assert_eq!(preview.encoding, "UTF-8");
        assert_eq!(preview.name, "readme.txt");
        assert!(!preview.binary);
        assert!(!preview.truncated);
        assert!(preview.note.is_empty());
        assert_eq!(preview.page, 0);
        assert_eq!(preview.page_count, 1);
        assert_eq!(preview.total_lines, 2);
    }

    #[test]
    fn preview_reports_binary_entries() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = build_zip(&dir, "demo.zip", &[0u8, 1, 2, 3]);
        let preview = preview_of(&archive);
        assert!(preview.binary);
        assert!(preview.text.is_empty());
    }

    #[test]
    fn preview_reports_control_heavy_entries_as_binary() {
        let dir = tempfile::TempDir::new().unwrap();
        // 没有 `0x00`，但控制字符占了大部分：仍然是二进制。
        let mut content = Vec::new();
        for _ in 0..64 {
            content.extend_from_slice(&[0x01, 0x02, 0x03, 0x04]);
        }
        let archive = build_zip(&dir, "demo.zip", &content);
        let preview = preview_of(&archive);
        assert!(preview.binary);
        assert!(preview.text.is_empty());
    }

    #[test]
    fn preview_reports_empty_entries() {
        let dir = tempfile::TempDir::new().unwrap();
        let archive = build_zip(&dir, "demo.zip", b"");
        let preview = preview_of(&archive);
        assert!(preview.text.is_empty());
        assert!(!preview.binary);
        assert!(!preview.truncated);
        assert_eq!(preview.size, 0);
        assert_eq!(preview.page_count, 1);
        assert_eq!(preview.total_chars, 0);
    }

    #[test]
    fn preview_paginates_by_character_budget() {
        let dir = tempfile::TempDir::new().unwrap();
        // 一行到底：字符预算先到，就在行中间切。
        let content = "a".repeat(MAX_DISPLAY_CHARS + 1024);
        let archive = build_zip(&dir, "demo.zip", content.as_bytes());
        let preview = preview_of(&archive);
        assert_eq!(preview.text.chars().count(), MAX_DISPLAY_CHARS);
        assert_eq!(preview.page_count, 2);
        assert_eq!(preview.total_chars, MAX_DISPLAY_CHARS + 1024);
        // 读满了就没有截断提示，翻页条负责说明还有多少。
        assert!(!preview.truncated);
        assert!(preview.note.is_empty());

        let second = page_of(&archive, 1);
        assert_eq!(second.text.chars().count(), 1024);
        assert_eq!(second.page, 1);
    }

    #[test]
    fn preview_paginates_by_line_budget() {
        let dir = tempfile::TempDir::new().unwrap();
        // 每行只有一个字符：字符数没超上限，但行数超了。
        // 1100 行 ⇒ 500 / 500 / 100 三页。
        let content = "x\n".repeat(MAX_DISPLAY_LINES * 2 + 100);
        let archive = build_zip(&dir, "demo.zip", content.as_bytes());
        let preview = preview_of(&archive);
        assert_eq!(preview.text.lines().count(), MAX_DISPLAY_LINES);
        assert_eq!(preview.page_count, 3);
        assert_eq!(preview.total_lines, MAX_DISPLAY_LINES * 2 + 100);
        assert!(preview.note.is_empty());

        let middle = page_of(&archive, 1);
        assert_eq!(middle.text.lines().count(), MAX_DISPLAY_LINES);
        assert_eq!(middle.page, 1);

        let last = page_of(&archive, 2);
        assert_eq!(last.text.lines().count(), 100);
    }

    #[test]
    fn preview_clamps_out_of_range_pages() {
        let dir = tempfile::TempDir::new().unwrap();
        let content = "x\n".repeat(MAX_DISPLAY_LINES * 2 + 100);
        let archive = build_zip(&dir, "demo.zip", content.as_bytes());
        let preview = page_of(&archive, 99);
        assert_eq!(preview.page, 2);
        assert_eq!(preview.page_count, 3);
    }

    #[test]
    fn preview_reports_entries_beyond_the_read_limit() {
        let dir = tempfile::TempDir::new().unwrap();
        // 比读取上限还大：正文没有覆盖全文，必须照实提示。
        let content = "a".repeat(MAX_PREVIEW_BYTES + 1024);
        let archive = build_zip(&dir, "demo.zip", content.as_bytes());
        let preview = preview_of(&archive);
        assert!(preview.truncated);
        assert_eq!(preview.size, (MAX_PREVIEW_BYTES + 1024) as u64);
        assert_eq!(
            preview.note,
            format!(
                "内容较长，仅预览了前 {} 的内容。",
                human_bytes(MAX_PREVIEW_BYTES)
            )
        );
        // 读到的部分照样能翻页。
        assert!(preview.page_count > 1);
    }

    #[test]
    fn preview_decodes_gbk_text() {
        let dir = tempfile::TempDir::new().unwrap();
        // “中文” 的 GBK 编码。
        let archive = build_zip(&dir, "demo.zip", &[0xD6, 0xD0, 0xCE, 0xC4]);
        let preview = preview_of(&archive);
        assert_eq!(preview.text, "中文");
        assert!(!preview.binary);
        assert_eq!(preview.encoding, "GBK");
    }

    #[test]
    fn preview_detects_shift_jis_text() {
        let dir = tempfile::TempDir::new().unwrap();
        // “こんにちは” 的 Shift_JIS 编码：GBK 也能无错解出「像中文」的正文，
        // 靠假名特征才能认出它。
        let archive = build_zip(
            &dir,
            "demo.zip",
            &[0x82, 0xB1, 0x82, 0xF1, 0x82, 0xC9, 0x82, 0xBF, 0x82, 0xCD],
        );
        let preview = preview_of(&archive);
        assert_eq!(preview.text, "こんにちは");
        assert_eq!(preview.encoding, "Shift_JIS");
    }

    #[test]
    fn preview_keeps_the_valid_prefix_of_a_cut_utf8_entry() {
        let dir = tempfile::TempDir::new().unwrap();
        // “中” 的首字节被截断：应当保留有效前缀，而不是误判成别的编码。
        let archive = build_zip(&dir, "demo.zip", &[0xE4, 0xB8]);
        let preview = preview_of(&archive);
        assert_eq!(preview.text, "");
        assert_eq!(preview.encoding, "UTF-8");
    }

    #[test]
    fn preview_keeps_the_valid_prefix_of_a_cut_gbk_entry() {
        let dir = tempfile::TempDir::new().unwrap();
        // “中文” 的 GBK 编码，但最后一个字被切掉一半：不能退化成乱码。
        let archive = build_zip(&dir, "demo.zip", &[0xD6, 0xD0, 0xCE]);
        let preview = preview_of(&archive);
        assert_eq!(preview.text, "中");
        assert_eq!(preview.encoding, "GBK");
    }
}
