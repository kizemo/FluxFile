// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! PSD 的 ZIP 压缩通道（压缩方式 2 / 3）。
//!
//! `psd` crate 对 ZIP 压缩是 `unimplemented!()` —— **panic 而不是 Err**，所以这一条
//! 通道完全自研：自己解 ZIP 容器、自己按通道拆数据、自己做预测还原、自己拼 RGBA。
//! 依赖上只用到仓库里已经有的 `zip` + `flate2`，不新增任何 crate。
//!
//! ## PSD 的 ZIP 图像数据格式
//!
//! - 图像数据段：2 字节压缩方式（2 = ZIP 无预测，3 = ZIP 带预测），其后紧跟一整个 ZIP 容器；
//! - 容器里**每个通道一个条目**，条目名是通道号的十进制 ASCII（`"0"`、`"1"`、`"2"`…）；
//! - 通道数据是**平面**存放：通道 0 的全部像素，然后通道 1，依此类推；
//! - 压缩方式 3 额外对**每一行**做水平差分（逐字节累加），必须逐行还原；
//!   16 位深时差分按 16 位样本累加；
//! - 通道顺序与 PSD 一致：RGB 模式下 0/1/2 = R/G/B、3 = 透明度；
//!   灰度模式下 0 = 灰度、1 = 透明度。
//!
//! 不支持的组合一律返回 `Err`（不静默失败、不 panic）：CMYK / Lab 等色彩模式、
//! 1 位（黑白）与 32 位位深、缺通道、条目数与通道数对不上。

use std::io::{Cursor, Read};

use image::{DynamicImage, RgbaImage};

use crate::psd_thumbnails::PsdHeader;

/// 图像数据段的压缩方式：2 = ZIP（无预测）。
pub(crate) const PSD_COMPRESSION_ZIP: u16 = 2;

/// 图像数据段的压缩方式：3 = ZIP（带预测）。
pub(crate) const PSD_COMPRESSION_ZIP_PREDICTOR: u16 = 3;

/// 色彩模式：灰度。
const COLOR_MODE_GRAYSCALE: u16 = 1;

/// 色彩模式：RGB。
const COLOR_MODE_RGB: u16 = 3;

/// 单个通道允许的最大字节数（256 MB）—— ZIP 炸弹兜底。
const MAX_CHANNEL_BYTES: u64 = 256 * 1024 * 1024;

/// 解 ZIP 压缩的 PSD 图像数据并缩成缩略图。
pub(crate) fn decode_psd_zip_bytes(
    zip_bytes: &[u8],
    header: &PsdHeader,
    predictor: bool,
    max_dimension: u32,
) -> Result<DynamicImage, String> {
    let rgba = decode_psd_zip_rgba(zip_bytes, header, predictor)?;

    let canvas = RgbaImage::from_raw(header.width, header.height, rgba)
        .ok_or_else(|| "PSD canvas size is invalid".to_string())?;

    Ok(DynamicImage::ImageRgba8(canvas).resize(
        max_dimension.max(1),
        max_dimension.max(1),
        image::imageops::FilterType::Triangle,
    ))
}

/// 解 ZIP 容器里的通道数据，输出 RGBA8 字节流（每像素 4 字节，R/G/B/A）。
pub(crate) fn decode_psd_zip_rgba(
    zip_bytes: &[u8],
    header: &PsdHeader,
    predictor: bool,
) -> Result<Vec<u8>, String> {
    let bytes_per_sample = match header.depth {
        8 => 1usize,
        16 => 2usize,
        _ => {
            return Err("PSD bit depth is not supported for ZIP compression".to_string());
        }
    };

    let channel_count = usize::from(header.channels);
    let pixel_count = (header.width as usize).saturating_mul(header.height as usize);

    let channels = read_zip_channels(
        zip_bytes,
        channel_count,
        header.width as usize,
        header.height as usize,
        bytes_per_sample,
        predictor,
    )?;

    // 透明度通道的位置：RGB 模式是第 4 个，灰度模式是第 2 个。
    let (red_index, green_index, blue_index, alpha_index) = match header.color_mode {
        COLOR_MODE_RGB => {
            if channel_count < 3 {
                return Err("PSD RGB document is missing color channels".to_string());
            }

            (
                0usize,
                1usize,
                2usize,
                if channel_count >= 4 { Some(3usize) } else { None },
            )
        }
        COLOR_MODE_GRAYSCALE => {
            if channel_count < 1 {
                return Err("PSD grayscale document is missing its channel".to_string());
            }

            (
                0usize,
                0usize,
                0usize,
                if channel_count >= 2 { Some(1usize) } else { None },
            )
        }
        _ => {
            return Err("PSD color mode is not supported for ZIP compression".to_string());
        }
    };

    let mut rgba = Vec::with_capacity(pixel_count.saturating_mul(4));

    for pixel in 0..pixel_count {
        rgba.push(sample_u8(&channels[red_index], pixel, bytes_per_sample));
        rgba.push(sample_u8(&channels[green_index], pixel, bytes_per_sample));
        rgba.push(sample_u8(&channels[blue_index], pixel, bytes_per_sample));
        rgba.push(
            alpha_index
                .map(|index| sample_u8(&channels[index], pixel, bytes_per_sample))
                .unwrap_or(255),
        );
    }

    Ok(rgba)
}

/// 读出 ZIP 容器里的每个通道（已做预测还原）。
fn read_zip_channels(
    zip_bytes: &[u8],
    channel_count: usize,
    width: usize,
    height: usize,
    bytes_per_sample: usize,
    predictor: bool,
) -> Result<Vec<Vec<u8>>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|error| format!("Failed to open the PSD image data archive: {error}"))?;

    // 先把条目名收齐（by_index 会可变借用 archive，不能跨迭代持有）。
    let mut names: Vec<String> = Vec::with_capacity(archive.len());

    for index in 0..archive.len() {
        let file = archive
            .by_index(index)
            .map_err(|error| format!("Failed to read a PSD image data entry: {error}"))?;

        names.push(file.name().to_string());
    }

    // 条目名 → 通道号（Photoshop 用通道号的十进制 ASCII 命名条目）。
    let mut mapping: Vec<Option<usize>> = vec![None; channel_count];

    for (index, name) in names.iter().enumerate() {
        if let Some(channel) = channel_id_from_name(name) {
            let channel = usize::from(channel);

            if channel < channel_count && mapping[channel].is_none() {
                mapping[channel] = Some(index);
            }
        }
    }

    // 兜底：条目名不是数字时，按出现顺序对应通道号。
    if mapping.iter().all(|slot| slot.is_none()) {
        for (channel, slot) in mapping.iter_mut().enumerate() {
            *slot = names.get(channel).map(|_| channel);
        }
    }

    let pixel_count = width.saturating_mul(height);
    let channel_len = pixel_count.saturating_mul(bytes_per_sample);

    let mut channels: Vec<Vec<u8>> = Vec::with_capacity(channel_count);

    for channel in 0..channel_count {
        let entry_index = mapping[channel]
            .ok_or_else(|| format!("PSD image data archive is missing channel {channel}"))?;

        let mut file = archive
            .by_index(entry_index)
            .map_err(|error| format!("Failed to read a PSD image data entry: {error}"))?;

        let limit = (channel_len as u64)
            .saturating_add(4096)
            .min(MAX_CHANNEL_BYTES);

        let mut data = Vec::with_capacity(channel_len);

        file.take(limit)
            .read_to_end(&mut data)
            .map_err(|error| format!("Failed to decompress a PSD image data channel: {error}"))?;

        if data.len() < channel_len {
            return Err(format!(
                "PSD image data channel {channel} is incomplete: {} of {channel_len} bytes",
                data.len()
            ));
        }

        data.truncate(channel_len);

        if predictor {
            undo_prediction(&mut data, width, bytes_per_sample);
        }

        channels.push(data);
    }

    Ok(channels)
}

/// 还原 Photoshop 的水平差分（压缩方式 3）。
fn undo_prediction(data: &mut [u8], width: usize, bytes_per_sample: usize) {
    let row_bytes = width.saturating_mul(bytes_per_sample);

    if row_bytes == 0 {
        return;
    }

    for row_start in (0..data.len()).step_by(row_bytes) {
        let row_end = (row_start + row_bytes).min(data.len());

        if bytes_per_sample == 1 {
            for index in (row_start + 1)..row_end {
                data[index] = data[index].wrapping_add(data[index - 1]);
            }
        } else {
            let mut sample = row_start + 2;

            while sample + 1 < row_end {
                let previous = u16::from_be_bytes([data[sample - 2], data[sample - 1]]);
                let current = u16::from_be_bytes([data[sample], data[sample + 1]]);
                let sum = current.wrapping_add(previous);

                data[sample..sample + 2].copy_from_slice(&sum.to_be_bytes());

                sample += 2;
            }
        }
    }
}

/// 取一个样本的高 8 位（8 位深时直接取值，16 位深时取大端高字节）。
fn sample_u8(channel: &[u8], pixel: usize, bytes_per_sample: usize) -> u8 {
    if bytes_per_sample == 1 {
        channel[pixel]
    } else {
        channel[pixel * 2]
    }
}

/// 从条目名里解析通道号（`"0"`、`"1"`…；容忍路径前缀与扩展名）。
fn channel_id_from_name(name: &str) -> Option<u16> {
    let base = name.rsplit(['/', '\\']).next()?;
    let stem = base.split('.').next()?;

    stem.trim().parse::<u16>().ok()
}

#[cfg(test)]
pub(crate) fn build_test_zip(channel_data: &[Vec<u8>]) -> Vec<u8> {
    use std::io::Write;

    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));

    for (index, data) in channel_data.iter().enumerate() {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        writer
            .start_file(index.to_string(), options)
            .expect("start_file should succeed");

        writer.write_all(data).expect("write_all should succeed");
    }

    writer
        .finish()
        .expect("finish should succeed")
        .into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 与 `psd_thumbnails.rs` 里 RawData 夹具同款像素模式：通道 c 的像素 p = (c * 7 + p) % 256。
    fn rgb_channel_data(width: u32, height: u32, channel: u16) -> Vec<u8> {
        let count = (width * height) as usize;

        (0..count)
            .map(|index| ((channel * 7 + index as u16) % 256) as u8)
            .collect()
    }

    /// 施加 Photoshop 的水平差分（`undo_prediction` 的逆运算）。
    ///
    /// ⚠️ 差分必须拿**原始**的上一字节去减，不能拿已经改写过的字节 ——
    /// 否则编码出来的不是「逐字节累加」的逆运算，解出来会全错。
    fn apply_prediction(data: &[u8], width: usize, bytes_per_sample: usize) -> Vec<u8> {
        let original = data;
        let mut out = original.to_vec();
        let row_bytes = width * bytes_per_sample;

        if row_bytes == 0 {
            return out;
        }

        for row_start in (0..out.len()).step_by(row_bytes) {
            let row_end = (row_start + row_bytes).min(out.len());

            if bytes_per_sample == 1 {
                for index in (row_start + 1)..row_end {
                    out[index] = original[index].wrapping_sub(original[index - 1]);
                }
            } else {
                let mut sample = row_start + 2;

                while sample + 1 < row_end {
                    let previous = u16::from_be_bytes([
                        original[sample - 2],
                        original[sample - 1],
                    ]);
                    let current = u16::from_be_bytes([original[sample], original[sample + 1]]);
                    let difference = current.wrapping_sub(previous);

                    out[sample..sample + 2].copy_from_slice(&difference.to_be_bytes());

                    sample += 2;
                }
            }
        }

        out
    }

    fn psd_header_bytes(
        width: u32,
        height: u32,
        channels: u16,
        depth: u16,
        color_mode: u16,
    ) -> Vec<u8> {
        let mut bytes = Vec::new();

        bytes.extend_from_slice(&[0x38, 0x42, 0x50, 0x53]); // 8BPS
        bytes.extend_from_slice(&1u16.to_be_bytes()); // 版本 1 = PSD
        bytes.extend_from_slice(&[0u8; 6]); // 保留
        bytes.extend_from_slice(&channels.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&depth.to_be_bytes());
        bytes.extend_from_slice(&color_mode.to_be_bytes());

        bytes
    }

    /// 组一个完整的 PSD 字节流（末尾是 ZIP 容器）。
    fn psd_with_zip(
        width: u32,
        height: u32,
        channels: u16,
        depth: u16,
        color_mode: u16,
        compression: u16,
        channel_data: &[Vec<u8>],
    ) -> Vec<u8> {
        let mut bytes = psd_header_bytes(width, height, channels, depth, color_mode);

        bytes.extend_from_slice(&0u32.to_be_bytes()); // 颜色模式数据段
        bytes.extend_from_slice(&0u32.to_be_bytes()); // 图像资源段
        bytes.extend_from_slice(&0u32.to_be_bytes()); // 图层与蒙版信息段
        bytes.extend_from_slice(&compression.to_be_bytes());
        bytes.extend_from_slice(&build_test_zip(channel_data));

        bytes
    }

    fn assert_expected_rgb(rgba: &[u8], pixel_count: usize) {
        assert_eq!(rgba.len(), pixel_count * 4);

        for pixel in 0..pixel_count {
            assert_eq!(rgba[pixel * 4], (pixel % 256) as u8, "red mismatch at {pixel}");
            assert_eq!(
                rgba[pixel * 4 + 1],
                ((7 + pixel) % 256) as u8,
                "green mismatch at {pixel}"
            );
            assert_eq!(
                rgba[pixel * 4 + 2],
                ((14 + pixel) % 256) as u8,
                "blue mismatch at {pixel}"
            );
            assert_eq!(rgba[pixel * 4 + 3], 255, "alpha mismatch at {pixel}");
        }
    }

    #[test]
    fn decodes_zip_psd_without_prediction() {
        let (width, height) = (4u32, 3u32);
        let channels = vec![
            rgb_channel_data(width, height, 0),
            rgb_channel_data(width, height, 1),
            rgb_channel_data(width, height, 2),
        ];

        let bytes = psd_with_zip(
            width,
            height,
            3,
            8,
            COLOR_MODE_RGB,
            PSD_COMPRESSION_ZIP,
            &channels,
        );

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let rgba = decode_psd_zip_rgba(&zip_bytes, &header, false).expect("ZIP PSD should decode");

        assert_expected_rgb(&rgba, 12);
    }

    #[test]
    fn decodes_zip_psd_with_prediction() {
        let (width, height) = (4u32, 3u32);
        let plain = vec![
            rgb_channel_data(width, height, 0),
            rgb_channel_data(width, height, 1),
            rgb_channel_data(width, height, 2),
        ];

        let encoded: Vec<Vec<u8>> = plain
            .iter()
            .map(|data| apply_prediction(data, width as usize, 1))
            .collect();

        let bytes = psd_with_zip(
            width,
            height,
            3,
            8,
            COLOR_MODE_RGB,
            PSD_COMPRESSION_ZIP_PREDICTOR,
            &encoded,
        );

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&encoded);

        let rgba =
            decode_psd_zip_rgba(&zip_bytes, &header, true).expect("predicted ZIP PSD should decode");

        assert_expected_rgb(&rgba, 12);
    }

    #[test]
    fn decodes_zip_psd_with_alpha_channel() {
        let (width, height) = (2u32, 2u32);
        let mut alpha = vec![0u8; 4];
        alpha[0] = 10;
        alpha[1] = 20;
        alpha[2] = 30;
        alpha[3] = 40;

        let channels = vec![
            rgb_channel_data(width, height, 0),
            rgb_channel_data(width, height, 1),
            rgb_channel_data(width, height, 2),
            alpha,
        ];

        let bytes = psd_with_zip(
            width,
            height,
            4,
            8,
            COLOR_MODE_RGB,
            PSD_COMPRESSION_ZIP,
            &channels,
        );

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let rgba = decode_psd_zip_rgba(&zip_bytes, &header, false).expect("ZIP PSD should decode");

        // 透明度在每个像素的第 4 个字节。
        assert_eq!(rgba[3], 10);
        assert_eq!(rgba[7], 20);
        assert_eq!(rgba[11], 30);
        assert_eq!(rgba[15], 40);
    }

    #[test]
    fn decodes_zip_psd_in_16_bit() {
        let (width, height) = (2u32, 1u32);
        let red: Vec<u8> = vec![0x12, 0x34, 0x56, 0x78];
        let green: Vec<u8> = vec![0x9A, 0xBC, 0xDE, 0xF0];
        let blue: Vec<u8> = vec![0x01, 0x02, 0x03, 0x04];

        let channels = vec![red, green, blue];

        let bytes = psd_with_zip(
            width,
            height,
            3,
            16,
            COLOR_MODE_RGB,
            PSD_COMPRESSION_ZIP,
            &channels,
        );

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let rgba = decode_psd_zip_rgba(&zip_bytes, &header, false).expect("16-bit ZIP PSD should decode");

        // 16 位取高字节。
        assert_eq!(&rgba[0..4], &[0x12, 0x9A, 0x01, 255]);
        assert_eq!(&rgba[4..8], &[0x56, 0xDE, 0x03, 255]);
    }

    #[test]
    fn rejects_unsupported_color_mode() {
        let (width, height) = (2u32, 2u32);
        let channels = vec![vec![0u8; 4], vec![0u8; 4], vec![0u8; 4], vec![0u8; 4]];

        let bytes = psd_with_zip(width, height, 4, 8, 4, PSD_COMPRESSION_ZIP, &channels);

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let error = decode_psd_zip_rgba(&zip_bytes, &header, false)
            .expect_err("CMYK must be rejected");

        assert!(error.contains("color mode"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_unsupported_bit_depth() {
        let (width, height) = (2u32, 2u32);
        let channels = vec![vec![0u8; 4]];

        let bytes = psd_with_zip(width, height, 1, 1, COLOR_MODE_GRAYSCALE, PSD_COMPRESSION_ZIP, &channels);

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let error =
            decode_psd_zip_rgba(&zip_bytes, &header, false).expect_err("1-bit depth must be rejected");

        assert!(error.contains("depth"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_broken_archive_payload() {
        let (width, height) = (2u32, 2u32);
        let channels = vec![vec![0u8; 4], vec![0u8; 4], vec![0u8; 4]];

        let bytes = psd_with_zip(width, height, 3, 8, COLOR_MODE_RGB, PSD_COMPRESSION_ZIP, &channels);

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");

        let error = decode_psd_zip_rgba(b"not a zip archive at all", &header, false)
            .expect_err("broken archive must be rejected");

        assert!(error.contains("archive"), "unexpected error: {error}");
    }

    #[test]
    fn rejects_missing_channel() {
        let (width, height) = (2u32, 2u32);
        let channels = vec![vec![0u8; 4], vec![0u8; 4]];

        let bytes = psd_with_zip(width, height, 3, 8, COLOR_MODE_RGB, PSD_COMPRESSION_ZIP, &channels);

        let header = crate::psd_thumbnails::parse_psd_header(&bytes).expect("header should parse");
        let zip_bytes = build_test_zip(&channels);

        let error =
            decode_psd_zip_rgba(&zip_bytes, &header, false).expect_err("missing channel must be rejected");

        assert!(error.contains("missing channel"), "unexpected error: {error}");
    }

    #[test]
    fn parses_channel_ids_from_entry_names() {
        assert_eq!(channel_id_from_name("0"), Some(0));
        assert_eq!(channel_id_from_name("12"), Some(12));
        assert_eq!(channel_id_from_name("3.png"), Some(3));
        assert_eq!(channel_id_from_name("dir/7"), Some(7));
        assert_eq!(channel_id_from_name("layer 1"), None);
        assert_eq!(channel_id_from_name(""), None);
    }
}
