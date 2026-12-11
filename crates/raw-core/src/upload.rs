//! Images the user brings in (replacement versions, batch imports, project covers).
//!
//! The game only ever receives PNG, so a JPG or WebP is decoded here, turned upright by its EXIF
//! orientation and stored as PNG; everything after this step (limits, validation, differences,
//! storage) sees an ordinary PNG. A PNG passes through untouched and is validated as before.
//! The extension must match the content, and animated images are refused.
//! (Decision 2026-12-11; the original spec refused JPG and WebP outright.)

use crate::error::{Result, bail, rule};
use crate::png::MAX_LARGE_PIXELS;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::io::Cursor;

/// An uploaded image as PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upload {
    pub png: Vec<u8>,
    /// The file name with a `.png` extension.
    pub name: String,
    /// `"JPG"` or `"WebP"` when the file was converted.
    pub converted_from: Option<&'static str>,
}

const CONVERTED: [(&str, &str); 3] = [(".jpeg", "JPG"), (".jpg", "JPG"), (".webp", "WebP")];

/// Whether `name` has an extension the import accepts.
pub fn is_upload_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".png") || CONVERTED.iter().any(|(ext, _)| lower.ends_with(ext))
}

/// `name` with a JPG or WebP extension replaced by `.png` (used for pairing and storage).
pub fn png_name(name: &str) -> String {
    let lower = name.to_lowercase();
    match CONVERTED.iter().find(|(ext, _)| lower.ends_with(ext)) {
        Some((ext, _)) => format!("{}.png", &name[..name.len() - ext.len()]),
        None => name.to_string(),
    }
}

/// The note shown with the image differences when a file was converted.
pub fn conversion_note(from: &str) -> String {
    format!("格式：{from} → PNG")
}

/// Animation flag of a WebP `VP8X` header.
fn animated_webp(bytes: &[u8]) -> bool {
    bytes.len() > 20 && &bytes[12..16] == b"VP8X" && bytes[20] & 0x02 != 0
}

/// Turn an uploaded file into PNG bytes. Non-PNG content behind a `.png` name is left for the
/// PNG validation to refuse, exactly as before.
pub fn upload(bytes: Vec<u8>, name: &str) -> Result<Upload> {
    let lower = name.to_lowercase();
    if lower.ends_with(".png") {
        return Ok(Upload {
            png: bytes,
            name: name.to_string(),
            converted_from: None,
        });
    }
    let Some(&(_, from)) = CONVERTED.iter().find(|(ext, _)| lower.ends_with(ext)) else {
        bail!("只接受 PNG、JPG、WebP 圖片");
    };
    let format = match from {
        "JPG" if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) => ImageFormat::Jpeg,
        "WebP" if bytes.len() >= 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" => {
            ImageFormat::WebP
        }
        _ => bail!("檔案內容與副檔名不符"),
    };
    if format == ImageFormat::WebP && animated_webp(&bytes) {
        bail!("不支援 WebP 動態圖片");
    }
    let failed = |e: image::ImageError| rule(format!("圖片解碼失敗：{e}"));
    let mut decoder = ImageReader::with_format(Cursor::new(&bytes), format)
        .into_decoder()
        .map_err(failed)?;
    // Refuse oversized images before allocating their pixels.
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_LARGE_PIXELS {
        bail!("圖片 {width} × {height} 超過安全上限 {MAX_LARGE_PIXELS} 像素");
    }
    let orientation = decoder.orientation().map_err(failed)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(failed)?;
    image.apply_orientation(orientation);
    // 8 bits per channel, keeping transparency only when the source has it (JPG never does).
    let image = if image.color().has_alpha() {
        DynamicImage::ImageRgba8(image.into_rgba8())
    } else {
        DynamicImage::ImageRgb8(image.into_rgb8())
    };
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).map_err(failed)?;
    Ok(Upload {
        png: out.into_inner(),
        name: png_name(name),
        converted_from: Some(from),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::png::validate_png;
    use crate::testing::PNG;

    const ROTATED_JPG: &[u8] = include_bytes!("../tests/fixtures/upload/rotated.jpg");
    const ALPHA_WEBP: &[u8] = include_bytes!("../tests/fixtures/upload/alpha.webp");

    fn pixel(png: &[u8], x: u32, y: u32) -> [u8; 4] {
        image::load_from_memory_with_format(png, ImageFormat::Png)
            .unwrap()
            .to_rgba8()
            .get_pixel(x, y)
            .0
    }

    #[test]
    fn jpg_becomes_an_upright_png_without_alpha() {
        // 12 × 8, red left half and blue right half, EXIF "rotate 90° clockwise".
        let file = upload(ROTATED_JPG.to_vec(), "Hero.JPG").unwrap();
        assert_eq!(
            (file.name.as_str(), file.converted_from),
            ("Hero.png", Some("JPG"))
        );
        let info = validate_png(&file.png, &file.name, false).unwrap();
        assert_eq!((info.width, info.height, info.has_alpha), (8, 12, false));
        // After turning, the left (red) half is on top.
        let [r, _, b, _] = pixel(&file.png, 4, 1);
        assert!(r > 200 && b < 60, "top is red: {r} {b}");
        let [r, _, b, _] = pixel(&file.png, 4, 10);
        assert!(b > 200 && r < 60, "bottom is blue: {r} {b}");
        // Converting again gives the same bytes, so batch re-reads keep their hash.
        assert_eq!(
            upload(ROTATED_JPG.to_vec(), "Hero.JPG").unwrap().png,
            file.png
        );
    }

    #[test]
    fn webp_keeps_its_transparency() {
        let file = upload(ALPHA_WEBP.to_vec(), "glow.webp").unwrap();
        assert_eq!(
            (file.name.as_str(), file.converted_from),
            ("glow.png", Some("WebP"))
        );
        let info = validate_png(&file.png, &file.name, false).unwrap();
        assert_eq!((info.width, info.height, info.has_alpha), (12, 8, true));
        assert_eq!(pixel(&file.png, 0, 0)[3], 0);
        assert_eq!(pixel(&file.png, 1, 0), [0, 200, 0, 255]);
    }

    #[test]
    fn png_passes_through_and_other_files_are_refused() {
        let file = upload(PNG.to_vec(), "a.png").unwrap();
        assert_eq!((file.png.as_slice(), file.converted_from), (PNG, None));
        let refused =
            |bytes: &[u8], name: &str| upload(bytes.to_vec(), name).unwrap_err().to_string();
        assert_eq!(refused(PNG, "a.gif"), "只接受 PNG、JPG、WebP 圖片");
        assert_eq!(refused(PNG, "a.jpg"), "檔案內容與副檔名不符");
        assert_eq!(refused(ROTATED_JPG, "a.webp"), "檔案內容與副檔名不符");
        // A WebP whose VP8X header has the animation flag.
        let mut animated = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0".to_vec();
        animated.extend_from_slice(&[0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(refused(&animated, "a.webp"), "不支援 WebP 動態圖片");
        // A JPEG signature followed by garbage fails to decode instead of passing.
        assert!(refused(&[0xFF, 0xD8, 0xFF, 0, 1, 2], "a.jpg").starts_with("圖片解碼失敗："));
        // Fake PNGs are still refused later by the PNG validation, as before.
        let jpg_named_png = upload(ROTATED_JPG.to_vec(), "a.png").unwrap();
        assert!(validate_png(&jpg_named_png.png, &jpg_named_png.name, false).is_err());
    }

    #[test]
    fn names_for_pairing() {
        assert_eq!(png_name("img/faces/Actor1.jpeg"), "img/faces/Actor1.png");
        assert_eq!(png_name("a.WEBP"), "a.png");
        assert_eq!(png_name("a.png"), "a.png");
        assert!(is_upload_name("x.Jpg") && is_upload_name("x.webp") && !is_upload_name("x.gif"));
    }
}
