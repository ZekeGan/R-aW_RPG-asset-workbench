//! Standard RPG Maker MV/MZ image container. Port of `src/main/infra/codec.ts`.
//!
//! An encrypted image (`.rpgmvp` for MV, `.png_` for MZ) is a fixed 16-byte header followed
//! by the PNG, whose first 16 bytes are XORed with the project's 16-byte key. No custom
//! encryption and no key inference: the key always comes from `data/System.json`.

use crate::error::{Result, bail};
use crate::png::check_structure;
use std::borrow::Cow;

/// "RPGMV" + version bytes, identical in MV and MZ.
const HEADER: [u8; 16] = [
    0x52, 0x50, 0x47, 0x4d, 0x56, 0x00, 0x00, 0x00, 0x00, 0x03, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// ASCII case-insensitive suffix test on bytes, so slicing stays on a char boundary.
pub(crate) fn ends_with_ci(path: &str, ext: &str) -> bool {
    path.len() >= ext.len()
        && path.as_bytes()[path.len() - ext.len()..].eq_ignore_ascii_case(ext.as_bytes())
}

/// The `.png` name an encrypted path corresponds to (`a.rpgmvp` / `a.png_` → `a.png`).
pub fn png_path(path: &str) -> String {
    for ext in [".rpgmvp", ".png_"] {
        if ends_with_ci(path, ext) {
            return format!("{}.png", &path[..path.len() - ext.len()]);
        }
    }
    path.to_string()
}

/// Whether `path` names an encrypted image.
pub fn encrypted_path(path: &str) -> bool {
    ends_with_ci(path, ".rpgmvp") || ends_with_ci(path, ".png_")
}

/// A valid key is exactly 32 hex digits; it is normalized to lowercase.
pub fn validate_key(key: &str) -> Result<String> {
    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        bail!("標準加密金鑰無效");
    }
    Ok(key.to_lowercase())
}

fn key_bytes(key: Option<&str>) -> Result<[u8; 16]> {
    let Some(key) = key else {
        bail!("加密圖片缺少專案金鑰");
    };
    let hex = validate_key(key)?;
    let mut out = [0u8; 16];
    for (i, byte) in out.iter_mut().enumerate() {
        // Safe: validate_key guarantees 32 ASCII hex digits.
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).expect("hex digit");
    }
    Ok(out)
}

/// Game bytes → PNG bytes. Unencrypted paths are returned as-is without copying
/// (`Cow::Borrowed`); encrypted ones are decoded into a new buffer (`Cow::Owned`).
pub fn decode_game<'a>(bytes: &'a [u8], path: &str, key: Option<&str>) -> Result<Cow<'a, [u8]>> {
    if !encrypted_path(path) {
        return Ok(Cow::Borrowed(bytes));
    }
    let k = key_bytes(key)?;
    if bytes.len() < 32 || bytes[..16] != HEADER {
        bail!("不支援的加密標頭");
    }
    let mut png = bytes[16..].to_vec();
    for (b, k) in png.iter_mut().zip(k) {
        *b ^= k;
    }
    check_structure(&png)?;
    Ok(Cow::Owned(png))
}

/// PNG bytes → game bytes for `path`. The inverse of [`decode_game`].
pub fn encode_game<'a>(png: &'a [u8], path: &str, key: Option<&str>) -> Result<Cow<'a, [u8]>> {
    if !encrypted_path(path) {
        return Ok(Cow::Borrowed(png));
    }
    let k = key_bytes(key)?;
    check_structure(png)?;
    let mut out = Vec::with_capacity(HEADER.len() + png.len());
    out.extend_from_slice(&HEADER);
    out.extend_from_slice(png);
    for (b, k) in out[16..].iter_mut().zip(k) {
        *b ^= k;
    }
    Ok(Cow::Owned(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_and_keys() {
        assert_eq!(png_path("img/a.RPGMVP"), "img/a.png");
        assert_eq!(png_path("img/b.png_"), "img/b.png");
        assert_eq!(png_path("img/c.png"), "img/c.png");
        assert!(encrypted_path("x.Png_") && !encrypted_path("x.png"));
        assert_eq!(
            validate_key("ABCDEF0123456789abcdef0123456789").unwrap(),
            "abcdef0123456789abcdef0123456789"
        );
        assert!(validate_key("xyz").is_err());
        assert!(validate_key("g".repeat(32).as_str()).is_err());
    }

    #[test]
    fn missing_key_and_bad_header_are_rejected() {
        let err = decode_game(&[0; 40], "a.rpgmvp", None).unwrap_err();
        assert_eq!(err.to_string(), "加密圖片缺少專案金鑰");
        let err = decode_game(&[0; 40], "a.rpgmvp", Some(&"0".repeat(32))).unwrap_err();
        assert_eq!(err.to_string(), "不支援的加密標頭");
    }

    #[test]
    fn unencrypted_paths_are_not_copied() {
        let bytes = [1u8, 2, 3];
        assert!(matches!(
            decode_game(&bytes, "a.png", None).unwrap(),
            Cow::Borrowed(_)
        ));
    }
}
