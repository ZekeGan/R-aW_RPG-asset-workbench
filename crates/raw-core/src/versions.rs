//! Replacement versions of an asset. Port of `src/main/core/versions.ts`.
//!
//! Importing a version never writes the game. Each asset has an *active* selection (what the
//! next apply will deploy) and a *deployed* one (what the game currently has); `None` means
//! the fixed original.

use crate::catalog::{self, usable_asset};
use crate::error::{Result, bail};
use crate::fs::{confined, sha256_hex, stable_read, write_new};
use crate::model::Asset;
use crate::png::{ImageInfo, MAX_BYTES, validate_png};
use crate::store::Store;
use crate::time::now_iso;
use rusqlite::OptionalExtension;
use serde::Serialize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// `Version` in contracts.ts. `differences` stays a JSON string, as the UI expects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub id: String,
    pub asset_id: String,
    pub number: i64,
    pub hash: String,
    pub width: u32,
    pub height: u32,
    pub alpha: u8,
    pub name: String,
    pub created: String,
    pub differences: String,
}

/// `VersionState` in contracts.ts. Versions are newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionState {
    pub active: Option<String>,
    pub deployed: Option<String>,
    pub versions: Vec<Version>,
}

/// Result of comparing a candidate image with the asset's original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub info: ImageInfo,
    /// Human-readable differences the user must accept (size, ratio, transparency).
    pub differences: Vec<String>,
}

/// One image to import as a new version.
#[derive(Debug, Clone)]
pub struct ImportItem {
    pub asset_id: String,
    pub bytes: Vec<u8>,
    pub name: String,
    /// The user accepted the reported differences.
    pub accepted: bool,
    /// The user consented to an image above the regular pixel limit.
    pub large_accepted: bool,
}

/// A stored PNG of an asset, as [`Versions::source`] finds it. Its size and transparency come
/// from the database: the file was fully validated when it was imported and is only checked
/// against its SHA-256 when read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageSource {
    pub file: PathBuf,
    /// SHA-256 the stored file must have; anything else is a damaged backup.
    pub hash: String,
    /// The asset's path in the game (decides the container format of the original).
    pub game_path: String,
    /// `Some` for the original, which keeps the game's own bytes: the project's key, `None`
    /// inside when the game is not encrypted. Versions are stored as plain PNG.
    pub key: Option<Option<String>>,
    pub width: u32,
    pub height: u32,
    pub has_alpha: bool,
}

impl ImageSource {
    /// Read and verify the file, then decode the game container if needed. Needs no database.
    pub fn read(&self) -> Result<Vec<u8>> {
        let b = stable_read(&self.file, MAX_BYTES)?;
        if sha256_hex(&b) != self.hash {
            bail!("圖片備份損壞，禁止使用");
        }
        Ok(match &self.key {
            Some(key) => {
                crate::codec::decode_game(&b, &self.game_path, key.as_deref())?.into_owned()
            }
            None => b,
        })
    }

    /// SHA-256 of the PNG [`read`](Self::read) returns: the stored hash unless the original
    /// had to be decrypted.
    pub fn png_sha256(&self, png: &[u8]) -> String {
        match &self.key {
            Some(Some(_)) => sha256_hex(png),
            _ => self.hash.clone(),
        }
    }
}

pub struct Versions<'a> {
    store: &'a Store,
    data_root: &'a Path,
}

impl<'a> Versions<'a> {
    pub fn new(store: &'a Store, data_root: &'a Path) -> Self {
        Versions { store, data_root }
    }

    fn managed(&self) -> Result<PathBuf> {
        Ok(fs::canonicalize(self.data_root)?)
    }

    pub(crate) fn conn(&self) -> &rusqlite::Connection {
        &self.store.conn
    }

    /// An asset with a verified original; versions build only on those.
    pub fn asset(&self, id: &str) -> Result<Asset> {
        usable_asset(&self.store.conn, id)
    }

    pub fn state(&self, id: &str) -> Result<VersionState> {
        self.asset(id)?;
        let conn = &self.store.conn;
        let (active, deployed) = conn
            .query_row(
                "SELECT active,deployed FROM selections WHERE asset_id=?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .unwrap_or((None, None));
        let mut stmt = conn.prepare(
            "SELECT id,asset_id,number,hash,width,height,alpha,name,created,differences FROM versions WHERE asset_id=? ORDER BY number DESC",
        )?;
        let versions = stmt
            .query_map([id], |r| {
                Ok(Version {
                    id: r.get(0)?,
                    asset_id: r.get(1)?,
                    number: r.get(2)?,
                    hash: r.get(3)?,
                    width: r.get(4)?,
                    height: r.get(5)?,
                    alpha: r.get(6)?,
                    name: r.get(7)?,
                    created: r.get(8)?,
                    differences: r.get(9)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(VersionState {
            active,
            deployed,
            versions,
        })
    }

    /// Validate a candidate and list how it differs from the original.
    pub fn check(
        &self,
        id: &str,
        bytes: &[u8],
        name: &str,
        large_accepted: bool,
    ) -> Result<Checked> {
        let a = self.asset(id)?;
        catalog::original(&self.store.conn, self.data_root, id)?;
        let info = validate_png(bytes, name, large_accepted)?;
        let (w, h) = (a.width.unwrap_or(0), a.height.unwrap_or(0));
        let mut differences = vec![];
        if w != info.width || h != info.height {
            differences.push(format!(
                "尺寸：{w} × {h} → {} × {}",
                info.width, info.height
            ));
        }
        if u64::from(w) * u64::from(info.height) != u64::from(info.width) * u64::from(h) {
            differences.push(format!("比例：{w}:{h} → {}:{}", info.width, info.height));
        }
        let had = a.alpha.unwrap_or(0) != 0;
        if had != info.has_alpha {
            let word = |b: bool| if b { "有" } else { "無" };
            differences.push(format!(
                "透明通道：{} → {}",
                word(had),
                word(info.has_alpha)
            ));
        }
        Ok(Checked { info, differences })
    }

    /// Store several versions at once. Files are written first; one transaction then makes
    /// them all visible. Any failure removes every file written by this call.
    pub fn import_batch(&self, items: &[ImportItem]) -> Result<Vec<VersionState>> {
        let mut ids: Vec<&str> = items.iter().map(|i| i.asset_id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        if items.is_empty() || ids.len() != items.len() {
            bail!("空批次或重複目標");
        }
        let mut created: Vec<PathBuf> = vec![];
        let result = self.import_inner(items, &mut created);
        if result.is_err() {
            for path in &created {
                let _ = fs::remove_file(path);
            }
        }
        result
    }

    fn import_inner(
        &self,
        items: &[ImportItem],
        created: &mut Vec<PathBuf>,
    ) -> Result<Vec<VersionState>> {
        struct Staged {
            asset: Asset,
            checked: Checked,
            id: String,
            name: String,
        }
        let mut staged = vec![];
        for item in items {
            let asset = self.asset(&item.asset_id)?;
            let checked =
                self.check(&item.asset_id, &item.bytes, &item.name, item.large_accepted)?;
            if !checked.differences.is_empty() && !item.accepted {
                bail!("必須接受圖片差異");
            }
            let id = crate::new_id();
            let parent = confined(&self.managed()?, &format!("projects/{}", asset.project_id))?;
            fs::create_dir_all(parent.join("versions"))?;
            let dir = confined(
                &self.managed()?,
                &format!("projects/{}/versions", asset.project_id),
            )?;
            let path = dir.join(format!("{id}.png"));
            write_new(&path, &item.bytes)?;
            created.push(path.clone());
            if sha256_hex(&stable_read(&path, MAX_BYTES)?) != checked.info.sha256 {
                bail!("版本檔案驗證失敗");
            }
            let name = Path::new(&item.name)
                .file_name()
                .map_or(item.name.clone(), |n| n.to_string_lossy().into_owned());
            staged.push(Staged {
                asset,
                checked,
                id,
                name,
            });
        }
        let tx = self.store.conn.unchecked_transaction()?;
        for s in &staged {
            tx.execute(
                "INSERT OR IGNORE INTO selections(asset_id) VALUES(?)",
                [&s.asset.id],
            )?;
            let n: i64 = tx.query_row(
                "SELECT next_number FROM selections WHERE asset_id=?",
                [&s.asset.id],
                |r| r.get(0),
            )?;
            let info = &s.checked.info;
            tx.execute(
                "INSERT INTO versions VALUES(?,?,?,?,?,?,?,?,?,?)",
                rusqlite::params![
                    s.id,
                    s.asset.id,
                    n,
                    info.sha256,
                    info.width,
                    info.height,
                    info.has_alpha as u8,
                    s.name,
                    now_iso(),
                    serde_json::to_string(&s.checked.differences).expect("strings serialize"),
                ],
            )?;
            tx.execute(
                "UPDATE selections SET active=?,next_number=? WHERE asset_id=?",
                rusqlite::params![s.id, n + 1, s.asset.id],
            )?;
        }
        tx.commit()?;
        staged.iter().map(|s| self.state(&s.asset.id)).collect()
    }

    /// PNG bytes of the original (`None`) or of a version, verified against stored hashes.
    pub fn bytes(&self, id: &str, version: Option<&str>) -> Result<Vec<u8>> {
        self.source(id, version)?.read()
    }

    /// Where the PNG of this selection is stored, looked up through the database. Reading it
    /// ([`ImageSource::read`]) needs no connection, so callers can drop their lock first.
    pub fn source(&self, id: &str, version: Option<&str>) -> Result<ImageSource> {
        let a = self.asset(id)?;
        let (hash, rel, width, height, alpha, key) = match version {
            None => (
                a.hash.clone().unwrap_or_default(),
                format!("projects/{}/originals/{}.png", a.project_id, a.id),
                a.width.unwrap_or_default(),
                a.height.unwrap_or_default(),
                a.alpha.unwrap_or_default(),
                // Originals keep the game's bytes, so encrypted games need the project key.
                Some(catalog::codec(&self.store.conn, &a.project_id)?.and_then(|c| c.key)),
            ),
            Some(v) => match self.state(id)?.versions.into_iter().find(|x| x.id == v) {
                Some(x) => (
                    x.hash,
                    format!("projects/{}/versions/{}.png", a.project_id, x.id),
                    x.width,
                    x.height,
                    x.alpha,
                    None,
                ),
                None => bail!("版本不屬於此素材"),
            },
        };
        Ok(ImageSource {
            file: confined(&self.managed()?, &rel)?,
            hash,
            game_path: a.path,
            key,
            width,
            height,
            has_alpha: alpha == 1,
        })
    }

    /// Exact bytes the game file should contain for this selection (encrypted if needed).
    /// For the original these are the saved game bytes themselves, never re-encoded.
    pub fn game_bytes(&self, id: &str, version: Option<&str>) -> Result<Vec<u8>> {
        let a = self.asset(id)?;
        if version.is_some() {
            let png = self.bytes(id, version)?;
            return Ok(
                catalog::encode(&self.store.conn, &a.project_id, &a.path, &png)?.into_owned(),
            );
        }
        let raw = stable_read(
            &confined(
                &self.managed()?,
                &format!("projects/{}/originals/{}.png", a.project_id, a.id),
            )?,
            MAX_BYTES,
        )?;
        if Some(sha256_hex(&raw)) != a.hash {
            bail!("原始備份損壞");
        }
        Ok(raw)
    }

    /// Choose what the next apply deploys. Never writes the game.
    pub fn select(&self, id: &str, version: Option<&str>) -> Result<VersionState> {
        let conn = &self.store.conn;
        match version {
            Some(v) => {
                let pending: Option<String> = conn
                    .query_row("SELECT id FROM version_deletions WHERE id=?", [v], |r| {
                        r.get(0)
                    })
                    .optional()?;
                if pending.is_some() {
                    bail!("此版本刪除尚未完成，請重試刪除");
                }
                self.bytes(id, Some(v))?;
            }
            None => {
                self.asset(id)?;
            }
        }
        conn.execute("INSERT OR IGNORE INTO selections(asset_id) VALUES(?)", [id])?;
        conn.execute(
            "UPDATE selections SET active=? WHERE asset_id=?",
            rusqlite::params![version, id],
        )?;
        self.state(id)
    }

    /// Delete a version that is neither deployed nor (unless `cancel_active`) active.
    /// Intent is recorded before the file is removed, so a failed cleanup can be retried.
    pub fn remove(&self, id: &str, version: &str, cancel_active: bool) -> Result<VersionState> {
        let state = self.state(id)?;
        let is_active = state.active.as_deref() == Some(version);
        if (is_active && !cancel_active) || state.deployed.as_deref() == Some(version) {
            bail!("不可刪除目前選用或已部署版本");
        }
        let Some(v) = state.versions.iter().find(|x| x.id == version) else {
            bail!("版本不存在");
        };
        let a = self.asset(id)?;
        let dir = confined(
            &self.managed()?,
            &format!("projects/{}/versions", a.project_id),
        )?;
        let path = dir.join(format!("{}.png", v.id));
        let tx = self.store.conn.unchecked_transaction()?;
        if is_active {
            tx.execute(
                "UPDATE selections SET active=deployed WHERE asset_id=?",
                [id],
            )?;
        }
        tx.execute(
            "INSERT OR IGNORE INTO version_deletions(id,asset_id) VALUES(?,?)",
            [&v.id, id],
        )?;
        tx.commit()?;
        if let Err(e) = fs::remove_file(&path)
            && e.kind() != ErrorKind::NotFound
        {
            return Err(e.into());
        }
        let tx = self.store.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM versions WHERE id=? AND asset_id=?",
            [version, id],
        )?;
        tx.execute("DELETE FROM version_deletions WHERE id=?", [version])?;
        tx.commit()?;
        self.state(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{EDIT, NEXT, PNG, Workspace, read};

    pub(crate) fn item(asset: &str, bytes: &[u8]) -> ImportItem {
        ImportItem {
            asset_id: asset.into(),
            bytes: bytes.to_vec(),
            name: "edit.png".into(),
            accepted: true,
            large_accepted: false,
        }
    }

    #[test]
    fn import_selects_without_writing_the_game() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let a = w.assets(&p)[0].clone();
        let v = w.versions();
        let checked = v.check(&a.id, EDIT, "edit.png", false).unwrap();
        assert_eq!(checked.differences, ["透明通道：有 → 無"]);
        let mut unaccepted = item(&a.id, EDIT);
        unaccepted.accepted = false;
        assert_eq!(
            v.import_batch(&[unaccepted]).unwrap_err().to_string(),
            "必須接受圖片差異"
        );
        let state = v.import_batch(&[item(&a.id, EDIT)]).unwrap().remove(0);
        assert_eq!(state.versions.len(), 1);
        assert_eq!(state.versions[0].number, 1);
        assert_eq!(state.versions[0].differences, r#"["透明通道：有 → 無"]"#);
        assert_eq!(state.active.as_deref(), Some(state.versions[0].id.as_str()));
        assert_eq!(state.deployed, None);
        assert_eq!(read(&g.join(&a.path)), PNG);
        assert_eq!(v.bytes(&a.id, Some(&state.versions[0].id)).unwrap(), EDIT);
        assert_eq!(v.bytes(&a.id, None).unwrap(), PNG);
        let second = v.import_batch(&[item(&a.id, NEXT)]).unwrap().remove(0);
        assert_eq!(
            second.versions.iter().map(|x| x.number).collect::<Vec<_>>(),
            [2, 1]
        );
    }

    #[test]
    fn batch_is_all_or_nothing() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let assets = w.assets(&p);
        let v = w.versions();
        assert_eq!(
            v.import_batch(&[]).unwrap_err().to_string(),
            "空批次或重複目標"
        );
        let dup = [item(&assets[0].id, EDIT), item(&assets[0].id, NEXT)];
        assert_eq!(
            v.import_batch(&dup).unwrap_err().to_string(),
            "空批次或重複目標"
        );
        let bad = [item(&assets[0].id, EDIT), item(&assets[1].id, b"not a png")];
        assert!(v.import_batch(&bad).is_err());
        assert!(v.state(&assets[0].id).unwrap().versions.is_empty());
        let dir = w.data.join("projects").join(&p).join("versions");
        assert_eq!(
            fs::read_dir(dir).unwrap().count(),
            0,
            "written files are removed"
        );
    }

    /// The size, transparency and SHA-256 a source reports without decoding must be exactly
    /// what a full validation of its bytes finds, for an encrypted original and for a version.
    #[test]
    fn source_metadata_matches_full_validation() {
        use crate::model::Engine;
        use crate::testing::GameSpec;
        let mut w = Workspace::new();
        let spec = GameSpec {
            engine: Engine::MV,
            encrypted: true,
            images: &[("img/pictures/a.png", PNG)],
            ..GameSpec::default()
        };
        let selected = w.game("enc", &spec);
        let p = w.scanner().create(&selected, "test", true).unwrap().id;
        let a = w.assets(&p)[0].clone();
        let v = w.versions();
        let version = v.import_batch(&[item(&a.id, EDIT)]).unwrap()[0].versions[0]
            .id
            .clone();
        for selection in [None, Some(version.as_str())] {
            let source = v.source(&a.id, selection).unwrap();
            let png = source.read().unwrap();
            assert_eq!(png, v.bytes(&a.id, selection).unwrap());
            let info = validate_png(&png, "a.png", true).unwrap();
            assert_eq!(
                (
                    source.width,
                    source.height,
                    source.has_alpha,
                    source.png_sha256(&png)
                ),
                (info.width, info.height, info.has_alpha, info.sha256),
                "{selection:?}"
            );
        }
        assert_eq!(
            v.source(&a.id, None).unwrap().key,
            Some(Some(crate::testing::KEY.to_string()))
        );
    }

    #[test]
    fn protects_selected_versions_and_detects_corruption() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let a = w.assets(&p)[0].clone();
        let v = w.versions();
        let first = v.import_batch(&[item(&a.id, EDIT)]).unwrap()[0].versions[0]
            .id
            .clone();
        let second = v.import_batch(&[item(&a.id, NEXT)]).unwrap()[0].versions[0]
            .id
            .clone();
        assert_eq!(
            v.remove(&a.id, &second, false).unwrap_err().to_string(),
            "不可刪除目前選用或已部署版本"
        );
        assert_eq!(
            v.remove(&a.id, "nope", false).unwrap_err().to_string(),
            "版本不存在"
        );
        assert_eq!(
            v.bytes(&a.id, Some("nope")).unwrap_err().to_string(),
            "版本不屬於此素材"
        );
        let state = v.remove(&a.id, &second, true).unwrap();
        assert_eq!((state.active, state.versions.len()), (None, 1));
        v.select(&a.id, Some(&first)).unwrap();
        fs::write(
            w.data
                .join("projects")
                .join(&p)
                .join("versions")
                .join(format!("{first}.png")),
            "x",
        )
        .unwrap();
        assert_eq!(
            v.bytes(&a.id, Some(&first)).unwrap_err().to_string(),
            "圖片備份損壞，禁止使用"
        );
        assert!(v.select(&a.id, Some(&first)).is_err());
        assert_eq!(v.select(&a.id, None).unwrap().active, None);
    }
}
