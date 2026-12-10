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
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use image::{DynamicImage, RgbaImage};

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
}
