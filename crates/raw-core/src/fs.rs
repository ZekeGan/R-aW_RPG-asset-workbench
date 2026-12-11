//! Safe file helpers. Port of `src/main/infra/fs.ts`.
//!
//! Every path from the game or the user goes through [`confined`]: no `..`, no links or
//! junctions on any segment, and the resolved path must stay inside the root.

use crate::error::{Result, bail};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

/// Lowercase hex SHA-256, identical to Node's `createHash('sha256').digest('hex')`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A path as Node's `realpath` would print it. On Windows `canonicalize` returns verbatim
/// paths (`\\?\C:\Game`, `\\?\UNC\server\share`); the database and the UI use the plain form,
/// so Rust and TypeScript store identical project roots.
pub fn display_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        s.into_owned()
    }
}

/// `realpath` as a display string.
pub fn real_path(path: &Path) -> Result<String> {
    Ok(display_path(&fs::canonicalize(path)?))
}

/// Comparable path components. `canonicalize` on Windows returns `\\?\C:\...` while other
/// APIs return `C:\...`; both map to the same key here. Windows paths compare
/// case-insensitively, like Node's `path.relative` on win32.
fn components(path: &Path) -> Vec<String> {
    let fold = |s: &str| {
        if cfg!(windows) {
            s.to_lowercase()
        } else {
            s.to_string()
        }
    };
    path.components()
        .filter_map(|c| match c {
            Component::Prefix(p) => Some(match p.kind() {
                std::path::Prefix::VerbatimDisk(d) | std::path::Prefix::Disk(d) => {
                    format!("{}:", (d as char).to_ascii_lowercase())
                }
                _ => fold(&p.as_os_str().to_string_lossy()),
            }),
            Component::RootDir | Component::CurDir => None,
            other => Some(fold(&other.as_os_str().to_string_lossy())),
        })
        .collect()
}

/// True when `child` is `parent` itself or lies inside it.
pub fn inside(parent: &Path, child: &Path) -> bool {
    let (p, c) = (components(parent), components(child));
    c.len() >= p.len() && c[..p.len()] == p[..]
}

/// Two locations overlap when either one contains the other.
pub fn overlaps(a: &Path, b: &Path) -> bool {
    inside(a, b) || inside(b, a)
}

/// Resolve `rel` (`/` or `\` separated) under `root`, refusing `..`, empty segments, drive
/// prefixes, and links or junctions on every segment.
pub fn confined(root: &Path, rel: &str) -> Result<PathBuf> {
    let parts: Vec<&str> = rel.split(['/', '\\']).collect();
    // `:` is refused so a segment like `C:x` can never make `Path::join` switch drives.
    if rel.is_empty()
        || parts
            .iter()
            .any(|p| p.is_empty() || *p == ".." || p.contains(':'))
    {
        bail!("不合法的相對路徑");
    }
    let mut p = root.to_path_buf();
    for part in &parts {
        p.push(part);
        // `symlink_metadata` does not follow the link; on Windows junctions count as links.
        if fs::symlink_metadata(&p)?.file_type().is_symlink() {
            bail!("不讀取連結或接合點");
        }
    }
    let resolved = fs::canonicalize(&p)?;
    if !inside(&fs::canonicalize(root)?, &resolved) {
        bail!("路徑超出專案範圍");
    }
    Ok(resolved)
}

/// Read a regular file of at most `max` bytes, failing if it changes while being read.
pub fn stable_read(path: &Path, max: usize) -> Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let before = file.metadata()?;
    if !before.is_file() || before.len() > max as u64 {
        bail!("檔案非一般檔案，或超過大小限制");
    }
    // Read one byte past the expected size so growth during the read is detected.
    let mut bytes = Vec::with_capacity(before.len() as usize + 1);
    (&mut file).take(before.len() + 1).read_to_end(&mut bytes)?;
    let after = file.metadata()?;
    if bytes.len() as u64 != before.len()
        || before.len() != after.len()
        || before.modified()? != after.modified()?
    {
        bail!("讀取期間檔案變更，請關閉其他修改程式");
    }
    Ok(bytes)
}

/// Create a new file (never overwrite) and flush it to disk. If writing fails after the file
/// was created, the partial file is removed before the error is returned, so callers never
/// have to track half-written files.
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    if let Err(e) = written {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(e.into());
    }
    Ok(())
}

/// [`write_new`], then read back and compare hashes; fails with `failure` on mismatch.
pub fn write_new_verified(path: &Path, bytes: &[u8], failure: &str) -> Result<()> {
    write_new(path, bytes)?;
    if sha256_hex(&stable_read(path, crate::png::MAX_BYTES)?) != sha256_hex(bytes) {
        bail!("{failure}");
    }
    Ok(())
}

/// Game image extensions: `.png`, MV `.rpgmvp`, MZ `.png_`.
pub fn is_game_image(path: &str) -> bool {
    use crate::codec::ends_with_ci;
    ends_with_ci(path, ".png") || ends_with_ci(path, ".rpgmvp") || ends_with_ci(path, ".png_")
}

/// List game images under `img/` as sorted, `/`-separated relative paths, refusing links.
pub fn list_game_images(root: &Path) -> Result<Vec<String>> {
    list_game_images_with(root, |path| bail!("來源含連結：{path}"))
}

/// Like [`list_game_images`], but `on_link` decides what a link means: return `Err` to refuse
/// the whole tree, or `Ok(())` to skip that entry.
pub fn list_game_images_with(
    root: &Path,
    mut on_link: impl FnMut(&str) -> Result<()>,
) -> Result<Vec<String>> {
    let mut paths = Vec::new();
    let mut pending = vec!["img".to_string()];
    while let Some(rel) = pending.pop() {
        for entry in fs::read_dir(confined(root, &rel)?)? {
            let entry = entry?;
            let path = format!("{rel}/{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                on_link(&path)?;
            } else if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() && is_game_image(&path) {
                paths.push(path);
            }
        }
    }
    // JavaScript sorts strings by UTF-16 code units; match it exactly for parity.
    paths.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    #[test]
    fn sha256_matches_node() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn inside_handles_verbatim_prefix_and_case() {
        assert!(inside(Path::new("/a/b"), Path::new("/a/b/c")));
        assert!(!inside(Path::new("/a/b"), Path::new("/a/bc")));
        assert!(overlaps(Path::new("/a/b/c"), Path::new("/a/b")));
        if cfg!(windows) {
            assert!(inside(Path::new(r"C:\Game"), Path::new(r"\\?\c:\game\img")));
        }
    }

    #[test]
    fn confined_refuses_escape_and_bad_segments() {
        let t = TempDir::new();
        fs::create_dir_all(t.0.join("img")).unwrap();
        fs::write(t.0.join("img/a.png"), b"x").unwrap();
        assert!(confined(&t.0, "img/a.png").is_ok());
        for bad in ["", "../x", "img//a.png", "/img", "C:x", "img/../img/a.png"] {
            assert_eq!(
                confined(&t.0, bad).unwrap_err().to_string(),
                "不合法的相對路徑",
                "{bad}"
            );
        }
    }

    #[test]
    #[cfg(windows)]
    fn confined_and_listing_refuse_junctions() {
        let t = TempDir::new();
        let outside = TempDir::new();
        fs::create_dir_all(t.0.join("img")).unwrap();
        fs::write(outside.0.join("x.png"), b"x").unwrap();
        let link = t.0.join("img/link");
        let status = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&outside.0)
            .output()
            .unwrap();
        assert!(status.status.success(), "mklink /J failed");
        assert_eq!(
            confined(&t.0, "img/link/x.png").unwrap_err().to_string(),
            "不讀取連結或接合點"
        );
        assert_eq!(
            list_game_images(&t.0).unwrap_err().to_string(),
            "來源含連結：img/link"
        );
        assert_eq!(
            list_game_images_with(&t.0, |_| Ok(())).unwrap(),
            Vec::<String>::new()
        );
        // Remove the junction itself (not its target) before the guards clean up.
        fs::remove_dir(&link).unwrap();
        assert!(outside.0.join("x.png").exists());
    }

    #[test]
    fn write_new_never_overwrites_and_verifies() {
        let t = TempDir::new();
        let path = t.0.join("a.bin");
        write_new_verified(&path, b"hello", "驗證失敗").unwrap();
        assert!(write_new(&path, b"other").is_err());
        assert_eq!(stable_read(&path, 100).unwrap(), b"hello");
        assert_eq!(
            stable_read(&path, 2).unwrap_err().to_string(),
            "檔案非一般檔案，或超過大小限制"
        );
    }

    #[test]
    fn lists_images_sorted_like_javascript() {
        let t = TempDir::new();
        fs::create_dir_all(t.0.join("img/b")).unwrap();
        for f in [
            "img/b/z.png",
            "img/a.RPGMVP",
            "img/c.png_",
            "img/readme.txt",
        ] {
            fs::write(t.0.join(f), b"x").unwrap();
        }
        assert_eq!(
            list_game_images(&t.0).unwrap(),
            ["img/a.RPGMVP", "img/b/z.png", "img/c.png_"]
        );
    }
}
