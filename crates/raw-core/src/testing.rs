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
        let mut f = Fixture {
            store,
            data,
            game: PathBuf::new(),
            project: String::new(),
            assets: vec![],
            dir,
        };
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
                [
                    &id,
                    folder,
                    game.to_string_lossy().as_ref(),
                    &game.to_string_lossy().to_lowercase(),
                ],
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
        self.store
            .conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }
}

/// Read a file, for asserting that game bytes were never touched.
pub(crate) fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap()
}

/// 8×6 without alpha: same size as [`PNG`], so only the transparency differs.
pub(crate) const EDIT: &[u8] = include_bytes!("../tests/fixtures/parity/rgb.png");
/// 8×6 grayscale, a third distinct image of the same size.
pub(crate) const NEXT: &[u8] = include_bytes!("../tests/fixtures/parity/gray.png");
pub(crate) const KEY: &str = "0123456789abcdef0123456789abcdef";

/// Standard container encoding written independently of `codec`, as the TS tests do.
pub(crate) fn fixture_encode(png: &[u8]) -> Vec<u8> {
    let mut out = vec![
        0x52, 0x50, 0x47, 0x4d, 0x56, 0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0,
    ];
    out.extend_from_slice(png);
    for i in 0..16 {
        out[16 + i] ^= u8::from_str_radix(&KEY[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

/// A 4097×4096 PNG: one pixel row over the regular limit, so it needs large-image consent.
/// 1-bit grayscale keeps it small and quick to encode in debug builds.
pub(crate) fn large_png() -> Vec<u8> {
    let (w, h) = (4097u32, 4096u32);
    let mut out = vec![];
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Grayscale);
    enc.set_depth(png::BitDepth::One);
    let mut writer = enc.write_header().unwrap();
    writer
        .write_image_data(&vec![0u8; w.div_ceil(8) as usize * h as usize])
        .unwrap();
    writer.finish().unwrap();
    out
}

/// Options for [`Workspace::game`].
pub(crate) struct GameSpec<'s> {
    pub engine: crate::model::Engine,
    pub wrapped: bool,
    pub encrypted: bool,
    /// Relative image paths (without extension when encrypted) and their PNG bytes.
    pub images: &'s [(&'s str, &'s [u8])],
}

impl Default for GameSpec<'_> {
    fn default() -> Self {
        GameSpec {
            engine: crate::model::Engine::MZ,
            wrapped: false,
            encrypted: false,
            images: &[("img/pictures/a.png", PNG), ("img/pictures/b.png", PNG)],
        }
    }
}

/// A temp root holding a tool data folder and any number of real game folders.
pub(crate) struct Workspace {
    pub store: Store,
    pub data: PathBuf,
    pub scan: crate::scan::ScanState,
    pub dir: TempDir,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        let dir = TempDir::new();
        let data = dir.0.join("tool");
        fs::create_dir_all(&data).unwrap();
        let store = Store::open(&data.join("catalog.sqlite")).unwrap();
        let scan = crate::scan::ScanState::open(&store.conn, &data).unwrap();
        Workspace {
            store,
            data,
            scan,
            dir,
        }
    }

    /// Reopen an existing workspace root (used by a crashing child process, which exits
    /// before `TempDir` could delete anything).
    pub(crate) fn open(root: PathBuf) -> Self {
        let data = root.join("tool");
        let store = Store::open(&data.join("catalog.sqlite")).unwrap();
        let scan = crate::scan::ScanState::open(&store.conn, &data).unwrap();
        Workspace {
            store,
            data,
            scan,
            dir: TempDir(root),
        }
    }

    /// Write a game folder named `folder`; returns the folder to select.
    pub(crate) fn game(&self, folder: &str, spec: &GameSpec) -> PathBuf {
        use crate::model::Engine;
        let selected = self.dir.0.join(folder);
        let root = if spec.wrapped {
            selected.join("www")
        } else {
            selected.clone()
        };
        for d in ["js", "data", "img/pictures", "img/faces"] {
            fs::create_dir_all(root.join(d)).unwrap();
        }
        let (core, name) = match spec.engine {
            Engine::MV => ("rpg_core.js", "MV"),
            Engine::MZ => ("rmmz_core.js", "MZ"),
        };
        fs::write(
            root.join("js").join(core),
            format!("Utils.RPGMAKER_NAME = '{name}';\nthrow Error('must never execute');"),
        )
        .unwrap();
        let system = if spec.encrypted {
            format!(
                r#"{{"gameTitle":"測試遊戲","hasEncryptedImages":true,"encryptionKey":"{KEY}"}}"#
            )
        } else {
            r#"{"gameTitle":"測試遊戲","hasEncryptedImages":false}"#.to_string()
        };
        fs::write(root.join("data/System.json"), system).unwrap();
        for (path, png) in spec.images {
            let (path, bytes) = if spec.encrypted {
                let ext = spec.engine.encrypted_extension();
                (
                    format!("{}{ext}", path.trim_end_matches(".png")),
                    fixture_encode(png),
                )
            } else {
                (path.to_string(), png.to_vec())
            };
            fs::write(root.join(path), bytes).unwrap();
        }
        selected
    }

    pub(crate) fn scanner(&mut self) -> crate::scan::Scanner<'_> {
        crate::scan::Scanner::new(&self.store, &self.data, &mut self.scan)
    }

    pub(crate) fn versions(&self) -> crate::versions::Versions<'_> {
        crate::versions::Versions::new(&self.store, &self.data)
    }

    pub(crate) fn operations(&self) -> crate::operations::Operations<'_> {
        crate::operations::Operations::new(&self.store, &self.data)
    }

    pub(crate) fn assets(&self, project: &str) -> Vec<crate::model::Asset> {
        crate::catalog::assets(&self.store.conn, project).unwrap()
    }

    /// Scan a default game and return (project id, game root).
    pub(crate) fn ready(&mut self, folder: &str) -> (String, PathBuf) {
        let selected = self.game(folder, &GameSpec::default());
        let p = self.scanner().create(&selected, "test", true).unwrap();
        (p.id, selected)
    }

    pub(crate) fn original_path(&self, project: &str, asset: &str) -> PathBuf {
        self.data
            .join("projects")
            .join(project)
            .join("originals")
            .join(format!("{asset}.png"))
    }
}

/// Make a junction (no admin rights needed on Windows).
#[cfg(windows)]
pub(crate) fn junction(link: &Path, target: &Path) {
    let out = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(out.status.success(), "mklink /J failed");
}

/// Copy a directory tree (like `fs.cp(..., { recursive: true })`).
pub(crate) fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}
