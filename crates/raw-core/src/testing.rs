//! Test-only helpers (compiled only under `cargo test`).

use crate::fs::sha256_hex;
use crate::store::Store;
use std::fs;
use std::path::{Path, PathBuf};

/// A 8×6 RGBA PNG shared with the parity fixtures.
pub(crate) const PNG: &[u8] = include_bytes!("../tests/fixtures/parity/rgba.png");
/// A different valid PNG (64×48 RGB noise).
pub(crate) const PNG_B: &[u8] = include_bytes!("../tests/fixtures/parity/noise.png");

/// A fresh temporary directory, removed when the guard is dropped (RAII).
pub(crate) struct TempDir(pub PathBuf);

impl TempDir {
    pub(crate) fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("raw-core-{}", crate::new_id()));
        fs::create_dir_all(&dir).unwrap();
        TempDir(fs::canonicalize(dir).unwrap())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A tool data folder, an MZ game folder and one registered `ready` project with two
/// assets whose originals exist on disk. Rows are inserted directly; the real scan is
/// ported in stage 3.
pub(crate) struct Fixture {
    // Field order matters: `store` must close before `dir` deletes the files.
    pub store: Store,
    pub data: PathBuf,
    pub game: PathBuf,
    pub project: String,
    pub assets: Vec<String>,
    pub dir: TempDir,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        let dir = TempDir::new();
        let data = dir.0.join("data");
        fs::create_dir_all(&data).unwrap();
        let store = Store::open(&data.join("catalog.sqlite")).unwrap();
        let mut f = Fixture { store, data, game: PathBuf::new(), project: String::new(), assets: vec![], dir };
        let (project, assets, game) = f.add_project("game");
        (f.project, f.assets, f.game) = (project, assets, game);
        f
    }

    /// Register another project with its own game folder; returns (project id, asset ids, game).
    pub(crate) fn add_project(&self, folder: &str) -> (String, Vec<String>, PathBuf) {
        let game = self.dir.0.join(folder);
        fs::create_dir_all(game.join("img/pictures")).unwrap();
        let id = crate::new_id();
        self.store
            .conn
            .execute(
                "INSERT INTO projects VALUES(?,?,?,?,'MZ','ready','2026-12-11T00:00:00.000Z')",
                [&id, folder, game.to_string_lossy().as_ref(), &game.to_string_lossy().to_lowercase()],
            )
            .unwrap();
        let originals = self.data.join("projects").join(&id).join("originals");
        fs::create_dir_all(&originals).unwrap();
        let mut assets = vec![];
        for name in ["a.png", "b.png"] {
            let asset = crate::new_id();
            fs::write(game.join("img/pictures").join(name), PNG).unwrap();
            fs::write(originals.join(format!("{asset}.png")), PNG).unwrap();
            self.store
                .conn
                .execute(
                    "INSERT INTO assets(id,project_id,path,hash,width,height,alpha) VALUES(?,?,?,?,8,6,1)",
                    [&asset, &id, &format!("img/pictures/{name}"), &sha256_hex(PNG)],
                )
                .unwrap();
            assets.push(asset);
        }
        (id, assets, game)
    }

    pub(crate) fn count(&self, table: &str) -> i64 {
        self.store.conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap()
    }
}

/// Read a file, for asserting that game bytes were never touched.
pub(crate) fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap()
}
