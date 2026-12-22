// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! PSD（Photoshop）文件的缩略图解码。
//!
//! 浏览器渲染不了 PSD ⇒ PSD 的缩略图只能由后端出图；前端拿到的仍然是一张
//! PNG 缓存文件，渲染路径与其它图片完全一致（见 `image_thumbnails.rs`）。
//!
//! ## 选型
//!
//! 用 crates.io 上的 [`psd`] crate（上游 `github.com/chinedufn/psd`，MIT OR Apache-2.0）。
//! 它只解析**合并后的整图**（flattened image），正是缩略图需要的那部分，
//! 不去碰图层混合 —— 图层混合要实现十几种 blend mode，那个坑不值得踩。
//!
//! ## 明确的边界（不支持就报错，不静默失败）
//!
//! - **PSB**（版本号 2，Photoshop 大文件）：`psd` crate 的 `PsdVersion` 只有 `One`。
//! - **ZIP 压缩**（压缩方式 2 / 3）：`psd` crate 里是 `unimplemented!()` ——
//!   那是 **panic** 而不是 `Err`。这一条通道**完全不走 `psd` crate**：
//!   由 `psd_zip.rs` 自己解 ZIP 容器、自己还原预测、自己拼 RGBA，
//!   所以 ZIP 压缩的 PSD 现在也能出缩略图。
//! - **混合模式图层**：`blend.rs` 里还有 11 处 `unimplemented!()`，同样用
//!   `catch_unwind` 兜住。

use std::fs;
use std::io::Cursor;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use image::{DynamicImage, RgbaImage};
use sha2::{Digest, Sha256};

use crate::psd_zip::{
    decode_psd_zip_bytes, PSD_COMPRESSION_ZIP, PSD_COMPRESSION_ZIP_PREDICTOR,
};

/// PSD 文件头长度：signature 4 + version 2 + reserved 6 + channels 2
/// + height 4 + width 4 + depth 2 + color mode 2 = 26 字节。
const PSD_HEADER_BYTES: usize = 26;

/// PSD 的 magic number：`8BPS`。
const PSD_SIGNATURE: [u8; 4] = [0x38, 0x42, 0x50, 0x53];

/// 版本号 1 = PSD。
const PSD_VERSION: u16 = 1;

/// 版本号 2 = PSB（Photoshop 大文件）—— **不支持**。
const PSB_VERSION: u16 = 2;

/// 图像数据段的压缩方式：0 = 未压缩（RawData）。
const PSD_COMPRESSION_RAW: u16 = 0;

/// 图像数据段的压缩方式：1 = PackBits RLE。
const PSD_COMPRESSION_RLE: u16 = 1;

/// 画布边长上限（与 `psd` crate 自身的 30000 上限一致）。
const MAX_PSD_CANVAS_DIMENSION: u32 = 30_000;

/// 画布像素数上限（40 MP）。
///
/// PSD 常常是几百 MB 的工程文件；40 MP × 4 字节 = 160 MB 已经是解码峰值的大头，
/// 再大就只配被内存拒绝。
const MAX_PSD_CANVAS_PIXELS: u64 = 40_000_000;

/// 单个 PSD 允许的最大字节数（256 MB）。
const MAX_PSD_FILE_SIZE_BYTES: u64 = 256 * 1024 * 1024;

/// PSD **预览图**的最长边上限（2560 px）。
///
/// 刻意与缩略图分开：`image_thumbnails::THUMBNAIL_MAX_DIMENSION` 把尺寸钳在
/// 384 px，那是给网格卡片用的；把那张图铺到 1440p 全屏上会明显糊。
/// 预览图走独立常量，避免为了这一处把全局缩略图的内存预算抬高
/// （缩略图缓存上限 2000 张，每张变大 40 倍会直接打爆磁盘）。
const PSD_PREVIEW_MAX_DIMENSION: u32 = 2560;

/// 预览图缓存目录名（位于 app_data_dir 下）。
const PSD_PREVIEW_CACHE_DIR: &str = "psd-previews";

/// 预览图缓存的文件数上限：超了按最旧优先淘汰。
///
/// 单张预览图可达数 MB，比缩略图贵得多，所以上限收到 64。
const MAX_PSD_PREVIEW_CACHE_FILES: usize = 64;

static TEMPORARY_PSD_PREVIEW_COUNTER: AtomicU64 = AtomicU64::new(0);

/// PSD 文件头里我们真正用到的字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PsdHeader {
    pub(crate) version: u16,
    pub(crate) channels: u16,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) depth: u16,
    pub(crate) color_mode: u16,
}

fn read_u16_be(bytes: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u32_be(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// 文件是不是 PSD（按扩展名判断）。
///
/// 后端只按扩展名分流，不做内容嗅探：PSD 的 magic number 由
/// [`parse_psd_header`] 在真正解析时再校验一次，两道闸门互不替代。
pub(crate) fn is_psd_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("psd"))
}

/// 解析 PSD 文件头并做尺寸闸门。
pub(crate) fn parse_psd_header(bytes: &[u8]) -> Result<PsdHeader, String> {
    if bytes.len() < PSD_HEADER_BYTES {
        return Err("PSD file header is truncated".to_string());
    }

    if bytes[0..4] != PSD_SIGNATURE {
        return Err("File is not a PSD document".to_string());
    }

    let version = read_u16_be(bytes, 4);

    if version == PSB_VERSION {
        return Err("PSB documents are not supported".to_string());
    }

    if version != PSD_VERSION {
        return Err("Unsupported PSD version".to_string());
    }

    let channels = read_u16_be(bytes, 12);
    let height = read_u32_be(bytes, 14);
    let width = read_u32_be(bytes, 18);
    let depth = read_u16_be(bytes, 22);
    let color_mode = read_u16_be(bytes, 24);

    if width == 0 || height == 0 {
        return Err("PSD canvas dimensions are invalid".to_string());
    }

    if width > MAX_PSD_CANVAS_DIMENSION || height > MAX_PSD_CANVAS_DIMENSION {
        return Err("PSD canvas dimensions are too large to thumbnail".to_string());
    }

    let pixel_count = u64::from(width).saturating_mul(u64::from(height));

    if pixel_count > MAX_PSD_CANVAS_PIXELS {
        return Err("PSD canvas is too large to thumbnail".to_string());
    }

    if channels == 0 || channels > 56 {
        return Err("PSD channel count is invalid".to_string());
    }

    Ok(PsdHeader {
        version,
        channels,
        width,
        height,
        depth,
        color_mode,
    })
}

/// 跳过一个「4 字节长度 + 内容」的 PSD 段，返回下一段的起点。
fn skip_psd_section(bytes: &[u8], offset: usize) -> Result<usize, String> {
    if bytes.len() < offset + 4 {
        return Err("PSD section header is truncated".to_string());
    }

    let length = read_u32_be(bytes, offset) as usize;

    let next = offset
        .checked_add(4)
        .and_then(|value| value.checked_add(length))
        .ok_or_else(|| "PSD section length is invalid".to_string())?;

    if next > bytes.len() {
        return Err("PSD section is truncated".to_string());
    }

    Ok(next)
}

/// 图像数据段的起点（也就是压缩方式那 2 字节的位置）。
///
/// PSD 的段顺序是固定的：文件头 → 颜色模式数据 → 图像资源 → 图层与蒙版信息
/// → 图像数据；除文件头外每段都是「4 字节长度 + 内容」。
fn psd_image_data_offset(bytes: &[u8]) -> Result<usize, String> {
    let mut offset = PSD_HEADER_BYTES;

    offset = skip_psd_section(bytes, offset)?; // 颜色模式数据
    offset = skip_psd_section(bytes, offset)?; // 图像资源
    offset = skip_psd_section(bytes, offset)?; // 图层与蒙版信息

    Ok(offset)
}

/// 读图像数据段的压缩方式。
fn read_psd_compression(bytes: &[u8]) -> Result<u16, String> {
    let offset = psd_image_data_offset(bytes)?;

    if bytes.len() < offset + 2 {
        return Err("PSD image data section is truncated".to_string());
    }

    Ok(read_u16_be(bytes, offset))
}

/// 解码 PSD 字节流并缩成缩略图。
pub(crate) fn decode_psd_thumbnail_bytes(
    bytes: &[u8],
    max_dimension: u32,
) -> Result<DynamicImage, String> {
    let header = parse_psd_header(bytes)?;

    // 压缩方式必须**在解析之前**判定：ZIP 压缩在 `psd` crate 里是 panic 而非 Err，
    // 等 `from_bytes` 返回就晚了 —— 那时候线程已经差点带崩了。
    let compression = read_psd_compression(bytes)?;

    // ZIP 压缩（方式 2 / 3）完全绕开 `psd` crate：自己解 ZIP 容器、自己拼 RGBA。
    if compression == PSD_COMPRESSION_ZIP || compression == PSD_COMPRESSION_ZIP_PREDICTOR {
        let offset = psd_image_data_offset(bytes)?;

        let zip_bytes = bytes
            .get(offset + 2..)
            .ok_or_else(|| "PSD image data section is truncated".to_string())?;

        return decode_psd_zip_bytes(
            zip_bytes,
            &header,
            compression == PSD_COMPRESSION_ZIP_PREDICTOR,
            max_dimension,
        );
    }

    if compression != PSD_COMPRESSION_RAW && compression != PSD_COMPRESSION_RLE {
        return Err("PSD uses an unsupported compression method".to_string());
    }

    let psd = catch_unwind(AssertUnwindSafe(|| psd::Psd::from_bytes(bytes)))
        .map_err(|_| "PSD uses an unsupported blending mode".to_string())?
        .map_err(|error| format!("Failed to decode PSD thumbnail: {error}"))?;

    let width = psd.width();
    let height = psd.height();

    if width == 0 || height == 0 {
        return Err("PSD canvas dimensions are invalid".to_string());
    }

    if width != header.width || height != header.height {
        return Err("PSD canvas size does not match its file header".to_string());
    }

    let rgba = catch_unwind(AssertUnwindSafe(|| psd.rgba()))
        .map_err(|_| "PSD uses an unsupported blending mode".to_string())?;

    let expected_len = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);

    if rgba.len() != expected_len {
        return Err("PSD pixel data is incomplete".to_string());
    }

    let canvas = RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "PSD canvas size is invalid".to_string())?;

    Ok(DynamicImage::ImageRgba8(canvas).resize(
        max_dimension.max(1),
        max_dimension.max(1),
        image::imageops::FilterType::Triangle,
    ))
}

/// 从磁盘读 PSD 并解成缩略图。
pub(crate) fn decode_psd_thumbnail(path: &Path, max_dimension: u32) -> Result<DynamicImage, String> {
    let metadata =
        fs::metadata(path).map_err(|error| format!("Failed to read PSD metadata: {error}"))?;

    if !metadata.is_file() {
        return Err("PSD thumbnail source is not a file".to_string());
    }

    if metadata.len() > MAX_PSD_FILE_SIZE_BYTES {
        return Err("PSD file is too large to thumbnail".to_string());
    }

    let bytes = fs::read(path).map_err(|error| format!("Failed to read PSD file: {error}"))?;

    decode_psd_thumbnail_bytes(&bytes, max_dimension)
}

/// 把 PSD 字节流渲染成 PNG 预览图（最长边不超过 `max_dimension`）。
///
/// 纯函数：不碰磁盘、不碰 `AppHandle`，因此能被 `--lib` 单测直接覆盖。
/// 解码走的是与缩略图完全相同的通道（含 ZIP 压缩绕行与 `catch_unwind` 兜底），
/// 这里只多一步「编码成 PNG」。
pub(crate) fn render_psd_preview_png(
    bytes: &[u8],
    max_dimension: u32,
) -> Result<Vec<u8>, String> {
    let clamped = max_dimension.clamp(1, PSD_PREVIEW_MAX_DIMENSION);

    // 预览图**只缩不放**。解码通道的 `resize` 是「等比塞进给定方框」，塞的
    // 过程不分方向 —— 4×2 的小画布会被拉到 2560 宽，既没有信息量，又凭空多出
    // 几 MB 的 PNG。把方框收到「画布最长边」与上限的较小者，效果就是
    // 「小图原样返回、大图缩到上限」。
    let header = parse_psd_header(bytes)?;
    let canvas_longest = header.width.max(header.height).max(1);
    let image = decode_psd_thumbnail_bytes(bytes, clamped.min(canvas_longest))?;

    let mut png_bytes = Vec::new();

    image
        .write_to(&mut Cursor::new(&mut png_bytes), image::ImageFormat::Png)
        .map_err(|error| format!("Failed to encode PSD preview: {error}"))?;

    Ok(png_bytes)
}

fn psd_preview_cache_key(
    path: &str,
    modified_time: u64,
    size: u64,
    max_dimension: u32,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"psd-preview");
    hasher.update([0]);
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(modified_time.to_le_bytes());
    hasher.update(size.to_le_bytes());
    hasher.update(max_dimension.to_le_bytes());

    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// 缓存超限时按最旧优先淘汰，直到回到上限内。
///
/// 淘汰失败（文件被占用等）就跳过，不让一次清理失败把整个预览请求带崩。
fn enforce_psd_preview_cache_limits(cache_dir: &Path) {
    let Ok(entries) = fs::read_dir(cache_dir) else {
        return;
    };

    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .map(|path| {
            let modified_time = fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);

            (modified_time, path)
        })
        .collect();

    if files.len() <= MAX_PSD_PREVIEW_CACHE_FILES {
        return;
    }

    files.sort_by(|left, right| left.0.cmp(&right.0));

    let overflow = files.len() - MAX_PSD_PREVIEW_CACHE_FILES;

    for (_, path) in files.into_iter().take(overflow) {
        let _ = fs::remove_file(path);
    }
}

/// 把 PSD 字节渲染成指定尺寸的 PNG 预览并落到缓存目录，返回缓存文件路径。
///
/// 本地文件与归档内条目共用这一段：缓存键只依赖「路径 + 修改时间 + 大小 + 尺寸」，
/// 字节从哪来由调用方通过 `load_bytes` 决定。
fn ensure_psd_preview_cache_file(
    cache_dir: &Path,
    path: &str,
    modified_time: u64,
    size: u64,
    max_dimension: u32,
    load_bytes: impl FnOnce() -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    fs::create_dir_all(cache_dir)
        .map_err(|error| format!("Failed to create PSD preview cache directory: {error}"))?;

    let preview_path = cache_dir.join(format!(
        "{}.png",
        psd_preview_cache_key(path, modified_time, size, max_dimension)
    ));

    if preview_path.is_file() {
        return Ok(preview_path.to_string_lossy().to_string());
    }

    let bytes = load_bytes()?;
    let png_bytes = render_psd_preview_png(&bytes, max_dimension)?;

    let temporary_id = TEMPORARY_PSD_PREVIEW_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary_path = cache_dir.join(format!("{temporary_id}.tmp"));

    fs::write(&temporary_path, &png_bytes)
        .map_err(|error| format!("Failed to write PSD preview: {error}"))?;

    if let Err(error) = fs::rename(&temporary_path, &preview_path) {
        let _ = fs::remove_file(&temporary_path);
        return Err(format!("Failed to finalize PSD preview: {error}"));
    }

    enforce_psd_preview_cache_limits(cache_dir);

    Ok(preview_path.to_string_lossy().to_string())
}

/// 生成（或复用）预览图缓存文件，返回可以直接交给 `convertFileSrc` 的路径。
///
/// 与缩略图同一范式：命中缓存直接返回，未命中先写 `.tmp` 再 `rename`，
/// 避免半张 PNG 被前端读到。
///
/// 修改时间与字节数**在后端自己取**，不由前端传入：快速查看页手里未必有这条
/// 目录项的元信息（它只拿到一个路径），让前端去猜一个 `modifiedTime` 只会
/// 让缓存键失真 —— 键失真表现为「改了 PSD 还看到旧预览」。
///
/// FORK-MODIFICATION 2026-12-19（批次 94）：归档协议路径（`<archive-local-path>/<inner-path>`）
/// 改为经 `stat_archive_entry` + `read_archive_entry_bytes` 取元信息与字节。
fn generate_psd_preview_file(
    cache_dir: PathBuf,
    path: String,
    max_dimension: u32,
) -> Result<String, String> {
    if !is_psd_path(Path::new(&path)) {
        return Err("Preview is only supported for PSD documents".to_string());
    }

    if crate::archive::browse::is_archive_path(&path) {
        let entry = crate::archive::browse::stat_archive_entry(&path)?;

        if entry.is_dir {
            return Err("PSD preview source is not a file".to_string());
        }

        if entry.size > MAX_PSD_FILE_SIZE_BYTES {
            return Err("PSD file is too large to preview".to_string());
        }

        let modified_time = entry.modified_time / 1000;
        let max_bytes = usize::try_from(MAX_PSD_FILE_SIZE_BYTES).unwrap_or(usize::MAX);

        return ensure_psd_preview_cache_file(
            &cache_dir,
            &path,
            modified_time,
            entry.size,
            max_dimension,
            || {
                let archive_bytes =
                    crate::archive::browse::read_archive_entry_bytes(&path, Some(max_bytes))?;

                if archive_bytes.truncated || archive_bytes.bytes.len() > max_bytes {
                    return Err("PSD file is too large to preview".to_string());
                }

                Ok(archive_bytes.bytes)
            },
        );
    }

    let source = Path::new(&path);
    let metadata = fs::metadata(source)
        .map_err(|error| format!("Failed to read PSD metadata: {error}"))?;

    if !metadata.is_file() {
        return Err("PSD preview source is not a file".to_string());
    }

    let size = metadata.len();

    if size > MAX_PSD_FILE_SIZE_BYTES {
        return Err("PSD file is too large to preview".to_string());
    }

    let modified_time = metadata
        .modified()
        .ok()
        .and_then(|value| value.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    ensure_psd_preview_cache_file(
        &cache_dir,
        &path,
        modified_time,
        size,
        max_dimension,
        || fs::read(source).map_err(|error| format!("Failed to read PSD file: {error}")),
    )
}

/// 生成 PSD 预览图并返回缓存文件路径。
///
/// 前端只认「一个能交给 `convertFileSrc` 的路径」，解码与缓存全部留在后端：
/// 浏览器解不了 PSD，前端也不可能自己拼 PSD 的图层数据。
#[tauri::command]
pub async fn generate_psd_preview(
    app: tauri::AppHandle,
    path: String,
    max_dimension: Option<u32>,
) -> Result<String, String> {
    let app_data_dir = crate::app_dirs::app_data_dir(&app)
        .map_err(|error| format!("Failed to resolve app data directory: {error}"))?;
    let cache_dir = app_data_dir.join(PSD_PREVIEW_CACHE_DIR);
    let max_dimension = match max_dimension {
        Some(dimension) if dimension > 0 => dimension.min(PSD_PREVIEW_MAX_DIMENSION),
        _ => PSD_PREVIEW_MAX_DIMENSION,
    };

    tauri::async_runtime::spawn_blocking(move || {
        generate_psd_preview_file(cache_dir, path, max_dimension)
    })
    .await
    .map_err(|error| format!("Failed to generate PSD preview: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个最小的 RGB / 8 位 / 未压缩 PSD。
    fn minimal_rgb_psd(width: u32, height: u32, compression: u16) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(&PSD_SIGNATURE);
        bytes.extend_from_slice(&PSD_VERSION.to_be_bytes());
        bytes.extend_from_slice(&[0u8; 6]);
        bytes.extend_from_slice(&3u16.to_be_bytes()); // 通道数
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&8u16.to_be_bytes()); // 位深
        bytes.extend_from_slice(&3u16.to_be_bytes()); // 色彩模式 = RGB
        bytes.extend_from_slice(&0u32.to_be_bytes()); // 颜色模式数据段
        bytes.extend_from_slice(&0u32.to_be_bytes()); // 图像资源段
        bytes.extend_from_slice(&0u32.to_be_bytes()); // 图层与蒙版信息段
        bytes.extend_from_slice(&compression.to_be_bytes());

        if compression == PSD_COMPRESSION_RAW {
            for channel in 0..3u32 {
                for index in 0..(width * height) {
                    bytes.push(((channel * 7 + index) % 256) as u8);
                }
            }
        }

        bytes
    }

    #[test]
    fn parses_minimal_psd_header() {
        let bytes = minimal_rgb_psd(4, 3, PSD_COMPRESSION_RAW);
        let header = parse_psd_header(&bytes).expect("minimal PSD header should parse");

        assert_eq!(header.version, PSD_VERSION);
        assert_eq!(header.channels, 3);
        assert_eq!(header.width, 4);
        assert_eq!(header.height, 3);
        assert_eq!(header.depth, 8);
        assert_eq!(header.color_mode, 3);
    }

    #[test]
    fn rejects_non_psd_bytes() {
        let error = parse_psd_header(b"not a psd file at all............")
            .expect_err("non-PSD bytes must be rejected");

        assert!(error.contains("not a PSD"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_truncated_header() {
        let error = parse_psd_header(b"8BPS").expect_err("truncated header must be rejected");

        assert!(error.contains("truncated"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_psb_documents() {
        let mut bytes = minimal_rgb_psd(2, 2, PSD_COMPRESSION_RAW);
        bytes[4..6].copy_from_slice(&PSB_VERSION.to_be_bytes());

        let error = parse_psd_header(&bytes).expect_err("PSB must be rejected");

        assert!(error.contains("PSB"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_oversized_canvas() {
        let mut bytes = minimal_rgb_psd(2, 2, PSD_COMPRESSION_RAW);
        bytes[18..22].copy_from_slice(&40_000u32.to_be_bytes()); // 宽 = 40000

        let error = parse_psd_header(&bytes).expect_err("oversized canvas must be rejected");

        assert!(error.contains("too large"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_broken_zip_payload_without_panicking() {
        // 压缩方式是 ZIP，但后面没有 ZIP 容器 —— 必须报错而不是 panic。
        let bytes = minimal_rgb_psd(2, 2, 2);

        let error = decode_psd_thumbnail_bytes(&bytes, 384)
            .expect_err("a broken ZIP payload must be rejected");

        assert!(
            error.contains("archive"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn decodes_zip_compressed_psd() {
        let width = 2u32;
        let height = 2u32;

        let channels: Vec<Vec<u8>> = (0..3u16)
            .map(|channel| {
                (0..(width * height) as usize)
                    .map(|index| ((channel * 7 + index as u16) % 256) as u8)
                    .collect()
            })
            .collect();

        let mut bytes = minimal_rgb_psd(width, height, 2);
        bytes.extend_from_slice(&crate::psd_zip::build_test_zip(&channels));

        let thumbnail = decode_psd_thumbnail_bytes(&bytes, 384)
            .expect("a ZIP compressed PSD should decode");

        assert_eq!(thumbnail.width(), 384);
        assert_eq!(thumbnail.height(), 384);
    }

    #[test]
    fn decodes_minimal_raw_psd() {
        let bytes = minimal_rgb_psd(2, 2, PSD_COMPRESSION_RAW);

        let thumbnail = decode_psd_thumbnail_bytes(&bytes, 384)
            .expect("minimal raw PSD should decode");

        assert_eq!(thumbnail.width(), 384);
        assert_eq!(thumbnail.height(), 384);
    }

    #[test]
    fn detects_psd_paths() {
        assert!(is_psd_path(Path::new("C:/a/b.psd")));
        assert!(is_psd_path(Path::new("C:/a/b.PSD")));
        assert!(!is_psd_path(Path::new("C:/a/b.jpg")));
        assert!(!is_psd_path(Path::new("C:/a/b")));
    }

    #[test]
    fn renders_psd_preview_png_with_requested_max_dimension() {
        let bytes = minimal_rgb_psd(4, 2, PSD_COMPRESSION_RAW);

        let png_bytes = render_psd_preview_png(&bytes, 2).expect("preview should render");

        let preview = image::load_from_memory(&png_bytes).expect("preview must be a valid PNG");

        // 4x2 按最长边 2 等比缩放 ⇒ 2x1。
        assert_eq!(preview.width(), 2);
        assert_eq!(preview.height(), 1);
    }

    #[test]
    fn renders_psd_preview_png_at_full_canvas_size_when_under_the_limit() {
        let bytes = minimal_rgb_psd(4, 2, PSD_COMPRESSION_RAW);

        let png_bytes =
            render_psd_preview_png(&bytes, PSD_PREVIEW_MAX_DIMENSION).expect("preview should render");

        let preview = image::load_from_memory(&png_bytes).expect("preview must be a valid PNG");

        // 原图比上限小 ⇒ 不能被放大。
        assert_eq!(preview.width(), 4);
        assert_eq!(preview.height(), 2);
    }

    #[test]
    fn rejects_non_psd_bytes_for_preview() {
        let error = render_psd_preview_png(b"not a psd file at all............", 512)
            .expect_err("non-PSD bytes must not render a preview");

        assert!(error.contains("not a PSD"), "unexpected error: {error}");
    }

    #[test]
    fn writes_and_reuses_psd_preview_cache_file() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("sample.psd");
        fs::write(&source, minimal_rgb_psd(4, 2, PSD_COMPRESSION_RAW)).unwrap();

        let cache_dir = directory.path().join(PSD_PREVIEW_CACHE_DIR);
        let path = source.to_string_lossy().to_string();

        let first = generate_psd_preview_file(cache_dir.clone(), path.clone(), 2).unwrap();
        let second = generate_psd_preview_file(cache_dir, path, 2).unwrap();

        assert_eq!(first, second, "the second call must reuse the cache file");
        assert!(Path::new(&first).is_file());
    }

    #[test]
    fn rejects_non_psd_paths_for_preview_generation() {
        let directory = tempfile::tempdir().unwrap();
        let cache_dir = directory.path().join(PSD_PREVIEW_CACHE_DIR);

        let error = generate_psd_preview_file(cache_dir, "C:/a/not-a-psd.jpg".to_string(), 384)
            .expect_err("non-PSD paths must be rejected");

        assert!(error.contains("only supported for PSD"), "unexpected error: {error}");
    }

    #[test]
    fn writes_and_reuses_psd_preview_cache_file_for_archive_entry() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let directory = tempfile::tempdir().unwrap();
        let archive_path = directory.path().join("samples.zip");
        let psd_bytes = minimal_rgb_psd(4, 2, PSD_COMPRESSION_RAW);

        {
            let mut writer = ZipWriter::new(fs::File::create(&archive_path).unwrap());
            let options = SimpleFileOptions::default();
            writer.add_directory("art/", options).unwrap();
            writer.start_file("art/sample.psd", options).unwrap();
            writer.write_all(&psd_bytes).unwrap();
            writer.finish().unwrap();
        }

        let archive_path = archive_path.to_string_lossy().replace('\\', "/");
        let entry_path = crate::archive::browse::build_archive_path(&archive_path, "art/sample.psd");
        let cache_dir = directory.path().join(PSD_PREVIEW_CACHE_DIR);

        let first = generate_psd_preview_file(cache_dir.clone(), entry_path.clone(), 2).unwrap();
        let second = generate_psd_preview_file(cache_dir, entry_path, 2).unwrap();

        assert_eq!(first, second, "the second call must reuse the cache file");
        let preview = image::load_from_memory(&fs::read(&first).unwrap())
            .expect("archive PSD preview must be a valid PNG");

        assert_eq!(preview.width(), 2);
        assert_eq!(preview.height(), 1);
    }

    #[test]
    fn rejects_non_psd_archive_entry_for_preview_generation() {
        let directory = tempfile::tempdir().unwrap();
        let cache_dir = directory.path().join(PSD_PREVIEW_CACHE_DIR);
        let entry_path = crate::archive::browse::build_archive_path(
            "C:/a/samples.zip",
            "art/note.txt",
        );

        let error = generate_psd_preview_file(cache_dir, entry_path, 384)
            .expect_err("non-PSD archive entries must be rejected");

        assert!(error.contains("only supported for PSD"), "unexpected error: {error}");
    }
}
