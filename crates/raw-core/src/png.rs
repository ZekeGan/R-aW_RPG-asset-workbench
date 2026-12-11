//! Static-PNG checks. Port of `src/main/infra/png.ts`.
//!
//! Two layers, same as the TypeScript version:
//! 1. [`check_structure`] walks the chunk list without decompressing anything
//!    (signature, bounds, CRC, no APNG, one IHDR first, IEND last).
//! 2. [`validate_png`] additionally decodes every pixel row so corrupt image data fails,
//!    streaming row by row so memory does not grow with the image.

use crate::error::{Result, bail};
use crate::fs::sha256_hex;
use serde::Serialize;
use std::io::Cursor;

/// Largest file accepted anywhere (32 MiB).
pub const MAX_BYTES: usize = 32 * 1024 * 1024;
/// Regular pixel limit; larger images need explicit consent.
pub const MAX_PIXELS: u64 = 16_777_216;
/// Hard pixel limit, even with consent.
pub const MAX_LARGE_PIXELS: u64 = 33_554_432;

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// CRC-32 (IEEE 802.3) lookup table, computed at compile time by a `const fn`.
const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
};

/// PNG chunk CRC.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in bytes {
        c = CRC_TABLE[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    c ^ 0xffff_ffff
}

fn be_u32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// Validate the chunk layout of a static PNG without decoding pixels.
pub fn check_structure(b: &[u8]) -> Result<()> {
    if b.len() > MAX_BYTES {
        bail!("超過本次 PoC 32 MiB 檢查上限");
    }
    if b.len() < 8 || b[..8] != SIGNATURE {
        bail!("只能使用靜態 PNG，檔案內容不是 PNG");
    }
    let (mut p, mut first, mut idat, mut end) = (8usize, true, false, false);
    while p < b.len() {
        if p + 12 > b.len() {
            bail!("PNG 區塊截斷");
        }
        let n = be_u32(b, p) as usize;
        if n > b.len() - p - 12 {
            bail!("PNG 區塊長度錯誤");
        }
        let kind = &b[p + 4..p + 8];
        if !kind.iter().all(u8::is_ascii_alphabetic) {
            bail!("PNG 區塊名稱錯誤");
        }
        if matches!(kind, b"acTL" | b"fcTL" | b"fdAT") {
            bail!("不支援 APNG 動態圖片");
        }
        if crc32(&b[p + 4..p + 8 + n]) != be_u32(b, p + 8 + n) {
            bail!("PNG CRC 損毀");
        }
        if first {
            if kind != b"IHDR" || n != 13 {
                bail!("PNG 缺少有效 IHDR");
            }
            first = false;
        } else if kind == b"IHDR" {
            bail!("PNG 重複 IHDR");
        }
        if kind == b"IDAT" {
            idat = true;
        }
        p += 12 + n;
        if kind == b"IEND" {
            if n != 0 || !idat || p != b.len() {
                bail!("PNG 結尾錯誤");
            }
            end = true;
            break;
        }
    }
    if !end {
        bail!("PNG 不完整");
    }
    Ok(())
}

/// Width, height and pixel count from IHDR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
    pub pixels: u64,
}

/// Structure check plus the hard pixel limit.
pub fn image_size(bytes: &[u8]) -> Result<ImageSize> {
    check_structure(bytes)?;
    let (width, height) = (be_u32(bytes, 16), be_u32(bytes, 20));
    let pixels = width as u64 * height as u64;
    if width == 0 || height == 0 || pixels > MAX_LARGE_PIXELS {
        bail!("圖片 {width} × {height} 超過安全上限 {MAX_LARGE_PIXELS} 像素");
    }
    Ok(ImageSize {
        width,
        height,
        pixels,
    })
}

/// What the rest of the application needs to know about a validated image.
/// Serialized with camelCase names to match `ImageInfo` in TypeScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub has_alpha: bool,
    pub sha256: String,
}

/// Fully validate a static PNG named `name`. Same gates as `validatePng` in TypeScript:
/// `.png` name, structure, pixel limits (`allow_large` lifts the regular limit only),
/// then a strict decode of every row.
pub fn validate_png(bytes: &[u8], name: &str, allow_large: bool) -> Result<ImageInfo> {
    if !crate::codec::ends_with_ci(name, ".png") {
        bail!("只接受 .png 圖片，其他格式不能匯入");
    }
    let ImageSize {
        width,
        height,
        pixels,
    } = image_size(bytes)?;
    if pixels > MAX_PIXELS && !allow_large {
        bail!("圖片 {width} × {height} 超過一般上限 {MAX_PIXELS} 像素，需確認大圖處理");
    }
    let has_alpha =
        decode_rows(bytes).map_err(|e| crate::error::rule(format!("圖片解碼失敗：{e}")))?;
    Ok(ImageInfo {
        name: name.to_string(),
        width,
        height,
        has_alpha,
        sha256: sha256_hex(bytes),
    })
}

/// Decode every row (discarding it) and report whether the image carries transparency.
/// Like libvips, a `tRNS` chunk counts as alpha.
fn decode_rows(bytes: &[u8]) -> std::result::Result<bool, png::DecodingError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    // Verify zlib Adler-32 too; libvips with failOn: 'warning' rejects those images as well.
    decoder.ignore_checksums(false);
    let mut reader = decoder.read_info()?;
    let info = reader.info();
    let has_alpha = matches!(
        info.color_type,
        png::ColorType::GrayscaleAlpha | png::ColorType::Rgba
    ) || info.trns.is_some();
    while reader.next_row()?.is_some() {}
    reader.finish()?;
    Ok(has_alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_png_reference() {
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
    }

    #[test]
    fn rejects_non_png_and_truncation() {
        assert!(check_structure(b"not a png").is_err());
        assert!(check_structure(&SIGNATURE).is_err());
    }
}
