//! `Preview` objects for the UI: validated image facts plus a `data:` URL.
//! Port of `decodePng` in `src/main/infra/png.ts` (thumbnail) and of the `dataUrl` the full
//! previews build from the original bytes.

use image::imageops::FilterType;
use raw_core::png::ImageInfo;
use raw_core::versions::ImageSource;
use raw_core::{Error, Result};
use serde::Serialize;
use std::io::Cursor;
use std::sync::{Condvar, Mutex};

/// Thumbnails fit inside this box, like `sharp.resize({ fit: 'inside' })`.
const THUMB_WIDTH: u32 = 1200;
const THUMB_HEIGHT: u32 = 800;

/// `Preview` in contracts.ts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub has_alpha: bool,
    pub sha256: String,
    pub data_url: String,
}

fn with_url(info: ImageInfo, png: &[u8]) -> Preview {
    Preview {
        name: info.name,
        width: info.width,
        height: info.height,
        has_alpha: info.has_alpha,
        sha256: info.sha256,
        data_url: format!("data:image/png;base64,{}", base64(png)),
    }
}

/// The image itself as the data URL (full-size preview).
pub fn full(info: ImageInfo, png: &[u8]) -> Preview {
    with_url(info, png)
}

/// A display thumbnail. `png` must already be validated (`info` comes from `validate_png`).
/// Images that already fit are used as they are instead of being re-encoded.
pub fn thumbnail(info: ImageInfo, png: &[u8]) -> Result<Preview> {
    if info.width <= THUMB_WIDTH && info.height <= THUMB_HEIGHT {
        return Ok(with_url(info, png));
    }
    Ok(with_url(info, &shrink(png)?))
}

/// Decode, resize to fit the thumbnail box (aspect kept), encode as PNG.
fn shrink(png: &[u8]) -> Result<Vec<u8>> {
    let failed = |e: image::ImageError| Error::Rule(format!("圖片解碼失敗：{e}"));
    let mut reader = image::ImageReader::with_format(Cursor::new(png), image::ImageFormat::Png);
    // Large images were explicitly accepted and validated; lift the default allocation cap.
    reader.no_limits();
    let image = reader.decode().map_err(failed)?;
    let thumb = image.resize(THUMB_WIDTH, THUMB_HEIGHT, FilterType::Lanczos3);
    let mut out = Cursor::new(Vec::new());
    thumb
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(failed)?;
    Ok(out.into_inner())
}

/// Standard base64 with padding (RFC 4648), as `Buffer.toString('base64')`.
/// Previews decoding at once: each may hold a large image in memory, so a page full of
/// thumbnails must not decode all of them together.
static BUSY: Mutex<usize> = Mutex::new(0);
static FREE: Condvar = Condvar::new();

fn limit() -> usize {
    std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .clamp(2, 4)
}

/// Run `f` once fewer than [`limit`] previews are running.
pub fn gated<T>(f: impl FnOnce() -> T) -> T {
    struct Slot;
    impl Drop for Slot {
        fn drop(&mut self) {
            *BUSY.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
            FREE.notify_one();
        }
    }
    let mut busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    while *busy >= limit() {
        busy = FREE.wait(busy).unwrap_or_else(|e| e.into_inner());
    }
    *busy += 1;
    drop(busy);
    let _slot = Slot;
    f()
}

/// Thumbnail of a stored image, read and verified outside the core lock. The stored file was
/// validated when it was imported, so only its SHA-256 is checked here (see `ImageSource`).
pub fn stored_thumbnail(source: ImageSource, name: String) -> Result<Preview> {
    gated(|| {
        let png = source.read()?;
        let info = ImageInfo {
            name,
            width: source.width,
            height: source.height,
            has_alpha: source.has_alpha,
            sha256: source.png_sha256(&png),
        };
        thumbnail(info, &png)
    })
}

pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(TABLE[(n >> shift & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_limits_parallel_previews() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (now, peak) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let threads: Vec<_> = (0..12)
            .map(|_| {
                let (now, peak) = (Arc::clone(&now), Arc::clone(&peak));
                std::thread::spawn(move || {
                    gated(|| {
                        let running = now.fetch_add(1, Ordering::SeqCst) + 1;
                        peak.fetch_max(running, Ordering::SeqCst);
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        now.fetch_sub(1, Ordering::SeqCst);
                    })
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let peak = peak.load(Ordering::SeqCst);
        assert!(
            peak >= 2 && peak <= limit(),
            "peak {peak}, limit {}",
            limit()
        );
        assert_eq!(*BUSY.lock().unwrap(), 0, "every slot is given back");
    }

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), expected);
        }
    }

    #[test]
    fn large_images_shrink_inside_the_box() {
        let mut png = vec![];
        image::RgbaImage::new(2400, 600)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let thumb = image::load_from_memory(&shrink(&png).unwrap()).unwrap();
        assert_eq!((thumb.width(), thumb.height()), (1200, 300));
        let info = raw_core::png::validate_png(&png, "wide.png", false).unwrap();
        let preview = thumbnail(info.clone(), &png).unwrap();
        assert_eq!(
            (preview.width, preview.height),
            (2400, 600),
            "reports the original size"
        );
        assert_eq!(
            full(info, &png).data_url,
            format!("data:image/png;base64,{}", base64(&png))
        );
    }
}
