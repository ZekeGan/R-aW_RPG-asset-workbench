//! Where the tool keeps its data under `%APPDATA%`: the lock that admits one running copy, the
//! one-time rename from the folder's first name, and clearing what the Electron build left.

use raw_core::Result;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Folder name under `%APPDATA%`.
pub const DATA_FOLDER: &str = "R-aW RPG Asset Workbench";
/// The name used through 0.8.0-beta.1 (the original package name).
const OLD_DATA_FOLDER: &str = "rpg-image-tool-poc";
/// A folder holds the tool's data when it has this file.
const CATALOG: &str = "catalog.sqlite";

/// Chromium caches of the Electron build (removed in 0.7.0). The Tauri build keeps its web
/// data elsewhere and never reads these. Nothing outside this list is ever removed.
const ELECTRON_CACHES: [&str; 8] = [
    "Cache",
    "Code Cache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "GPUCache",
    "GPUPersistentCache",
    "GrShaderCache",
    "ShaderCache",
];

/// One running copy per data folder: two copies writing the same catalog could interleave
/// operations and backups. Returns `None` when another process holds the lock. The lock lives
/// as long as the returned file, and the system releases it when the process ends, even after
/// a crash, so a stale lock never blocks the next start.
pub fn lock_data(data: &Path) -> Result<Option<File>> {
    fs::create_dir_all(data)?;
    Ok(lock_existing(data)?)
}

/// [`lock_data`] without creating the folder.
fn lock_existing(data: &Path) -> std::io::Result<Option<File>> {
    let file = File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(data.join("instance.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(e)) => Err(e),
    }
}

/// Find the data folder under `base` and lock it; `None` when another copy is running.
///
/// Data under the old name is renamed in place, never copied or merged. If the rename fails
/// (a file inside is open, say), the old folder stays in use and the next start tries again.
/// If both folders hold data, the new one is used and the old one is left alone.
pub fn open_data(base: &Path) -> Result<Option<(PathBuf, File)>> {
    let (new, old) = (base.join(DATA_FOLDER), base.join(OLD_DATA_FOLDER));
    let data = if has_data(&new)? || !has_data(&old)? {
        new
    } else {
        // Held by a running copy, perhaps an older version that only knows the old name.
        match lock_existing(&old) {
            Ok(None) => return Ok(None),
            // Released before the rename: Windows refuses to rename a folder with open files.
            Ok(Some(lock)) => drop(lock),
            // Another copy renamed it just now; `has_data` below settles which one to use.
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        // An empty folder in the way holds nothing; this fails on any other.
        let _ = fs::remove_dir(&new);
        match fs::rename(&old, &new) {
            Err(_) if has_data(&old)? => old,
            _ => new,
        }
    };
    Ok(lock_data(&data)?.map(|lock| (data, lock)))
}

fn has_data(folder: &Path) -> std::io::Result<bool> {
    folder.join(CATALOG).try_exists()
}

/// Remove the Electron build's caches. Failures are ignored: the next start tries again.
pub fn clear_electron_caches(data: &Path) {
    for name in ELECTRON_CACHES {
        let _ = fs::remove_dir_all(data.join(name));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Base(PathBuf);
    impl Base {
        fn new() -> Base {
            let dir = std::env::temp_dir().join(format!("raw-data-{}", raw_core::new_id()));
            fs::create_dir_all(&dir).unwrap();
            Base(dir)
        }
        /// A data folder whose catalog holds `text`.
        fn data(&self, name: &str, text: &str) -> PathBuf {
            let dir = self.0.join(name);
            fs::create_dir_all(dir.join("projects/p")).unwrap();
            fs::write(dir.join(CATALOG), text).unwrap();
            fs::write(dir.join("projects/p/original"), text).unwrap();
            dir
        }
        fn open(&self) -> Option<(PathBuf, File)> {
            open_data(&self.0).unwrap()
        }
    }
    impl Drop for Base {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn data_folder_lock_admits_one_holder_and_frees_on_drop() {
        let base = Base::new();
        let first = lock_data(&base.0).unwrap();
        assert!(first.is_some());
        assert!(
            lock_data(&base.0).unwrap().is_none(),
            "a second holder is refused"
        );
        drop(first);
        assert!(
            lock_data(&base.0).unwrap().is_some(),
            "free again once the holder is gone"
        );
    }

    #[test]
    fn first_start_uses_the_new_name() {
        let base = Base::new();
        let (data, _lock) = base.open().unwrap();
        assert_eq!(data, base.0.join(DATA_FOLDER));
        assert!(!base.0.join(OLD_DATA_FOLDER).exists());
    }

    #[test]
    fn old_folder_is_renamed_with_its_content_once() {
        let base = Base::new();
        let old = base.data(OLD_DATA_FOLDER, "saved");
        fs::create_dir(base.0.join(DATA_FOLDER)).unwrap();
        let (data, lock) = base.open().unwrap();
        assert_eq!(data, base.0.join(DATA_FOLDER));
        assert!(!old.exists());
        assert_eq!(
            fs::read(data.join("projects/p/original")).unwrap(),
            b"saved"
        );
        drop(lock);
        assert_eq!(base.open().unwrap().0, data);
    }

    #[test]
    fn a_running_copy_on_the_old_folder_blocks_the_start() {
        let base = Base::new();
        let old = base.data(OLD_DATA_FOLDER, "saved");
        let _running = lock_data(&old).unwrap().unwrap();
        assert!(base.open().is_none());
        assert!(old.join(CATALOG).exists());
        assert!(!base.0.join(DATA_FOLDER).exists());
    }

    #[test]
    fn a_failed_rename_keeps_using_the_old_folder() {
        let base = Base::new();
        let old = base.data(OLD_DATA_FOLDER, "saved");
        // Not empty and without a catalog, so the rename cannot replace it.
        fs::create_dir(base.0.join(DATA_FOLDER)).unwrap();
        fs::write(base.0.join(DATA_FOLDER).join("note.txt"), "mine").unwrap();
        let (data, _lock) = base.open().unwrap();
        assert_eq!(data, old);
        assert_eq!(fs::read(old.join(CATALOG)).unwrap(), b"saved");
        assert!(base.0.join(DATA_FOLDER).join("note.txt").exists());
    }

    #[test]
    fn two_folders_with_data_are_never_merged() {
        let base = Base::new();
        let old = base.data(OLD_DATA_FOLDER, "old");
        let new = base.data(DATA_FOLDER, "new");
        assert_eq!(base.open().unwrap().0, new);
        assert_eq!(fs::read(old.join(CATALOG)).unwrap(), b"old");
        assert_eq!(fs::read(new.join(CATALOG)).unwrap(), b"new");
    }

    #[test]
    fn clears_only_the_listed_caches() {
        let base = Base::new();
        let data = base.data(DATA_FOLDER, "saved");
        for name in ELECTRON_CACHES.iter().chain(&["Local Storage"]) {
            fs::create_dir(data.join(name)).unwrap();
            fs::write(data.join(name).join("f"), "x").unwrap();
        }
        clear_electron_caches(&data);
        let mut left: Vec<_> = fs::read_dir(&data)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["Local Storage", CATALOG, "projects"]);
    }
}
