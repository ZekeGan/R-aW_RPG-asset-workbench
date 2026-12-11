//! Batch import: choose a folder or files, pair them with assets, inspect, then import all
//! at once. Port of `src/main/core/batch.ts`.
//!
//! Every chosen file is hashed when it is listed; later steps re-read it and refuse it if
//! it changed meanwhile. Nothing is written until [`BatchImports::commit`], which delegates
//! to the all-or-nothing [`Versions::import_batch`].

use crate::catalog;
use crate::codec::png_path;
use crate::error::{Result, bail};
use crate::fs::{confined, display_path, stable_read};
use crate::model::Asset;
use crate::png::{ImageInfo, MAX_BYTES, validate_png};
use crate::upload::{conversion_note, png_name, upload};
use crate::versions::{Checked, ImportItem, Versions};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 2000;
const MAX_BATCH_BYTES: usize = 128 * 1024 * 1024;

/// `BatchFile` in contracts.ts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchFile {
    pub candidates: Vec<String>,
    pub token: String,
    pub path: String,
    pub name: String,
    pub asset_id: Option<String>,
    pub error: Option<String>,
}

/// One pairing the user confirmed.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pairing {
    pub token: String,
    pub asset_id: String,
    pub accepted: bool,
}

/// Result of [`BatchImports::inspect`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    pub token: String,
    pub checked: Checked,
}

struct Chosen {
    project_id: String,
    root: PathBuf,
    path: String,
    hash: Option<String>,
    large_accepted: bool,
}

struct Read {
    project_id: String,
    bytes: Vec<u8>,
    info: ImageInfo,
    name: String,
    converted_from: Option<&'static str>,
    large_accepted: bool,
}

/// Asks the user whether an image above the regular pixel limit may be imported.
/// `Ok(false)` means no question was needed; an error (such as the user cancelling)
/// becomes that file's error. `Send` so the shell can keep the core on any thread.
pub type Consent = Box<dyn Fn(&[u8], &str) -> Result<bool> + Send>;

pub struct BatchImports {
    files: HashMap<String, Chosen>,
    consent: Consent,
}

impl Default for BatchImports {
    fn default() -> Self {
        BatchImports::new(Box::new(|_, _| Ok(false)))
    }
}

/// `/\.(png|jpe?g|webp|gif|apng)$/i`: listed so the user sees why they cannot be imported.
fn is_image_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".png", ".jpg", ".jpeg", ".webp", ".gif", ".apng"]
        .iter()
        .any(|e| lower.ends_with(e))
}

fn base_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Comparison key for pairing. TypeScript also applies Unicode NFC; Windows file names are
/// already NFC in practice, so that step is omitted rather than adding a dependency.
fn normalize(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

/// Exact relative-path matches first; otherwise every asset with the same file name.
fn matches<'x>(assets: &'x [Asset], path: &str) -> Vec<&'x Asset> {
    let valid: Vec<&Asset> = assets
        .iter()
        .filter(|a| a.error.is_none() && a.hash.is_some())
        .collect();
    let key = normalize(path);
    let exact: Vec<&Asset> = valid
        .iter()
        .copied()
        .filter(|a| normalize(&png_path(&a.path)) == key)
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    let base = normalize(base_name(path));
    valid
        .into_iter()
        .filter(|a| normalize(base_name(&png_path(&a.path))) == base)
        .collect()
}

impl BatchImports {
    pub fn new(consent: Consent) -> Self {
        BatchImports {
            files: HashMap::new(),
            consent,
        }
    }

    pub fn clear(&mut self) {
        self.files.clear();
    }

    /// Read (JPG and WebP become PNG), ask about large images and validate once; failures
    /// become a per-file error. The hash is the PNG's, so later reads must convert the same way.
    fn precheck(
        &self,
        root: &Path,
        path: &str,
        name: &str,
    ) -> (bool, Option<String>, Option<String>) {
        let mut large_accepted = false;
        let checked = (|| -> Result<String> {
            let file = upload(stable_read(&confined(root, path)?, MAX_BYTES)?, name)?;
            large_accepted = (self.consent)(&file.png, &file.name)?;
            Ok(validate_png(&file.png, &file.name, large_accepted)?.sha256)
        })();
        match checked {
            Ok(hash) => (large_accepted, Some(hash), None),
            Err(e) => (large_accepted, None, Some(e.to_string())),
        }
    }

    fn add(
        &mut self,
        assets: &[Asset],
        project_id: &str,
        root: &Path,
        path: &str,
        match_path: &str,
        name: &str,
    ) -> BatchFile {
        let (large_accepted, hash, error) = self.precheck(root, path, name);
        // `hero.jpg` pairs with the game's `hero.png`.
        let found = matches(assets, &png_name(match_path));
        let token = crate::new_id();
        self.files.insert(
            token.clone(),
            Chosen {
                project_id: project_id.into(),
                root: root.into(),
                path: path.into(),
                hash,
                large_accepted,
            },
        );
        BatchFile {
            asset_id: (found.len() == 1).then(|| found[0].id.clone()),
            candidates: found.iter().map(|a| a.id.clone()).collect(),
            token,
            path: path.into(),
            name: name.into(),
            error,
        }
    }

    /// List every image under a folder (links skipped) and pair by relative path.
    pub fn choose(
        &mut self,
        versions: &Versions,
        project_id: &str,
        selected: &Path,
    ) -> Result<Vec<BatchFile>> {
        self.clear();
        let assets = catalog::assets(versions.conn(), project_id)?;
        let root = fs::canonicalize(selected)?;
        let mut files = vec![];
        let mut pending = vec![String::new()];
        while let Some(rel) = pending.pop() {
            let dir = if rel.is_empty() {
                root.clone()
            } else {
                confined(&root, &rel)?
            };
            let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
            // Directory order differs between systems; keep results stable.
            entries.sort_by_key(|e| e.file_name());
            let mut subdirs = vec![];
            for e in entries {
                let kind = e.file_type()?;
                if kind.is_symlink() {
                    continue;
                }
                let name = e.file_name().to_string_lossy().into_owned();
                let path = if rel.is_empty() {
                    name.clone()
                } else {
                    format!("{rel}/{name}")
                };
                if kind.is_dir() {
                    subdirs.push(path);
                    continue;
                }
                if !kind.is_file() || !is_image_name(&name) {
                    continue;
                }
                if files.len() >= MAX_FILES {
                    self.clear();
                    bail!("單批最多 2000 張，請分批匯入");
                }
                files.push(self.add(&assets, project_id, &root, &path, &path, &name));
            }
            // Depth first, in name order, like the recursive TypeScript walk.
            pending.extend(subdirs.into_iter().rev());
        }
        Ok(files)
    }

    /// Pair individually chosen files. A path containing `/img/` pairs from there on.
    pub fn choose_files(
        &mut self,
        versions: &Versions,
        project_id: &str,
        paths: &[PathBuf],
    ) -> Result<Vec<BatchFile>> {
        self.clear();
        if paths.is_empty()
            || paths.len() > MAX_FILES
            || paths.iter().any(|p| p.as_os_str().is_empty())
        {
            bail!("請提供 1–2000 張圖片");
        }
        let assets = catalog::assets(versions.conn(), project_id)?;
        let mut files = vec![];
        for selected in paths {
            let resolved = fs::canonicalize(selected)?;
            let root = resolved
                .parent()
                .expect("a file has a parent")
                .to_path_buf();
            let name = resolved
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let normalized = display_path(&resolved).replace('\\', "/");
            // `/img/` is ASCII, so lowercasing keeps byte offsets for the ASCII part we search.
            let match_path = match normalized.to_ascii_lowercase().rfind("/img/") {
                Some(i) => normalized[i + 1..].to_string(),
                None => name.clone(),
            };
            files.push(self.add(&assets, project_id, &root, &name, &match_path, &name));
        }
        Ok(files)
    }

    fn read(&self, token: &str) -> Result<Read> {
        let Some(f) = self.files.get(token) else {
            bail!("批次已過期")
        };
        let raw = stable_read(&confined(&f.root, &f.path)?, MAX_BYTES)?;
        let Some(hash) = &f.hash else {
            bail!("此圖片未通過匯入檢查，請重新選擇")
        };
        let file = upload(raw, base_name(&f.path))?;
        let info = validate_png(&file.png, &file.name, f.large_accepted)?;
        if &info.sha256 != hash {
            bail!("來源自預檢後已改變，請重新載入");
        }
        Ok(Read {
            project_id: f.project_id.clone(),
            bytes: file.png,
            info,
            name: file.name,
            converted_from: file.converted_from,
            large_accepted: f.large_accepted,
        })
    }

    /// Image facts of a chosen file, re-verified.
    pub fn preview(&self, token: &str) -> Result<ImageInfo> {
        Ok(self.read(token)?.info)
    }

    /// The chosen file's verified bytes (the `full` preview; the shell builds the data URL).
    pub fn bytes(&self, token: &str) -> Result<Vec<u8>> {
        Ok(self.read(token)?.bytes)
    }

    /// Compare a chosen file with a target asset of the same project.
    pub fn inspect(&self, versions: &Versions, token: &str, asset_id: &str) -> Result<Inspection> {
        let f = self.read(token)?;
        if versions.asset(asset_id)?.project_id != f.project_id {
            bail!("跨專案配對遭拒");
        }
        let mut checked = versions.check(asset_id, &f.bytes, &f.name, f.large_accepted)?;
        if let Some(from) = f.converted_from {
            checked.differences.insert(0, conversion_note(from));
        }
        Ok(Inspection {
            token: token.into(),
            checked,
        })
    }

    /// Import the confirmed pairings as one batch. On success those files leave the chosen list;
    /// the others stay, so a partly resolved batch can be finished afterwards.
    pub fn commit(
        &mut self,
        versions: &Versions,
        project_id: &str,
        items: &[Pairing],
    ) -> Result<()> {
        if items.is_empty() || items.len() > MAX_FILES {
            bail!("批次清單無效");
        }
        if items
            .iter()
            .map(|i| i.token.as_str())
            .collect::<HashSet<_>>()
            .len()
            != items.len()
        {
            bail!("來源重複");
        }
        let mut prepared = vec![];
        let mut total = 0;
        for i in items {
            let f = self.read(&i.token)?;
            if f.project_id != project_id || versions.asset(&i.asset_id)?.project_id != project_id {
                bail!("跨專案配對遭拒");
            }
            total += f.bytes.len();
            if total > MAX_BATCH_BYTES {
                bail!("單批圖片總量超過 128 MiB，請分批");
            }
            prepared.push(ImportItem {
                asset_id: i.asset_id.clone(),
                bytes: f.bytes,
                name: f.name,
                accepted: i.accepted,
                large_accepted: f.large_accepted,
            });
        }
        versions.import_batch(&prepared)?;
        for i in items {
            self.files.remove(&i.token);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{EDIT, GameSpec, PNG, Workspace, copy_dir, read};

    /// Like the TypeScript fixture: two assets that share the file name `a.png`.
    fn twins(w: &mut Workspace) -> (String, PathBuf) {
        let images: &[(&str, &[u8])] = &[("img/pictures/a.png", PNG), ("img/faces/a.png", PNG)];
        let g = w.game(
            "game",
            &GameSpec {
                images,
                ..Default::default()
            },
        );
        (w.scanner().create(&g, "test", true).unwrap().id, g)
    }

    fn pair(files: &[BatchFile], asset: Option<&str>) -> Vec<Pairing> {
        files
            .iter()
            .map(|f| Pairing {
                token: f.token.clone(),
                asset_id: asset.map_or_else(|| f.asset_id.clone().unwrap(), str::to_string),
                accepted: true,
            })
            .collect()
    }

    #[test]
    fn previews_unmatched_and_ambiguous_files_and_rejects_changed_sources() {
        let mut w = Workspace::new();
        let (p, _) = twins(&mut w);
        let file = w.dir.0.join("unmatched.png");
        fs::write(&file, PNG).unwrap();
        let mut batch = BatchImports::default();
        let v = w.versions();
        let row = batch.choose_files(&v, &p, &[file]).unwrap().remove(0);
        assert_eq!(row.asset_id, None);
        assert_eq!(batch.preview(&row.token).unwrap().width, 8);
        assert_eq!(batch.bytes(&row.token).unwrap(), PNG);
        let ambiguous = w.dir.0.join("a.png");
        fs::write(&ambiguous, PNG).unwrap();
        let second = batch
            .choose_files(&v, &p, std::slice::from_ref(&ambiguous))
            .unwrap()
            .remove(0);
        assert_eq!((second.candidates.len(), second.asset_id), (2, None));
        assert!(
            batch
                .preview(&row.token)
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
        fs::write(&ambiguous, EDIT).unwrap();
        assert!(
            batch
                .preview(&second.token)
                .unwrap_err()
                .to_string()
                .contains("已改變")
        );
        assert!(v.state(&w.assets(&p)[0].id).unwrap().versions.is_empty());
    }

    #[test]
    fn large_image_consent_is_kept_through_inspect_and_commit() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        let a = w.assets(&p)[0].clone();
        let file = w.dir.0.join("large.png");
        let large = crate::testing::large_png();
        fs::write(&file, &large).unwrap();
        let v = w.versions();
        let denied = BatchImports::default()
            .choose_files(&v, &p, std::slice::from_ref(&file))
            .unwrap();
        assert!(denied[0].error.as_ref().unwrap().contains("確認大圖"));
        let cancelled = BatchImports::new(Box::new(|_, _| crate::error::bail!("已取消大圖處理")))
            .choose_files(&v, &p, std::slice::from_ref(&file))
            .unwrap();
        assert_eq!(cancelled[0].error.as_deref(), Some("已取消大圖處理"));
        use std::sync::atomic::{AtomicUsize, Ordering};
        let prompts = std::sync::Arc::new(AtomicUsize::new(0));
        let counter = prompts.clone();
        let mut batch = BatchImports::new(Box::new(move |_, _| {
            counter.fetch_add(1, Ordering::Relaxed);
            Ok(true)
        }));
        let row = batch.choose_files(&v, &p, &[file]).unwrap().remove(0);
        assert_eq!((row.error, prompts.load(Ordering::Relaxed)), (None, 1));
        assert_eq!(
            batch
                .inspect(&v, &row.token, &a.id)
                .unwrap()
                .checked
                .info
                .width,
            4097
        );
        batch
            .commit(
                &v,
                &p,
                &[Pairing {
                    token: row.token,
                    asset_id: a.id.clone(),
                    accepted: true,
                }],
            )
            .unwrap();
        let state = v.state(&a.id).unwrap();
        assert_eq!(v.bytes(&a.id, state.active.as_deref()).unwrap(), large);
        assert_eq!(read(&g.join(&a.path)), PNG);
    }

    #[test]
    fn pairs_unique_file_names_and_reports_invalid_formats() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        fs::write(g.join("img/pictures/unique.png"), PNG).unwrap();
        let token = w.scanner().scan_plan(&p).unwrap().token;
        w.scanner().scan_commit(&p, &token).unwrap();
        let input = w.dir.0.join("input");
        fs::create_dir(&input).unwrap();
        for name in ["UNIQUE.png", "a.png", "bad.jpg"] {
            fs::write(input.join(name), PNG).unwrap();
        }
        let v = w.versions();
        let paths: Vec<PathBuf> = ["UNIQUE.png", "a.png", "bad.jpg"]
            .iter()
            .map(|n| input.join(n))
            .collect();
        let rows = BatchImports::default()
            .choose_files(&v, &p, &paths)
            .unwrap();
        let unique = w
            .assets(&p)
            .into_iter()
            .find(|a| a.path.ends_with("/unique.png"))
            .unwrap()
            .id;
        assert_eq!(rows[0].asset_id, Some(unique));
        assert_eq!(
            (rows[1].asset_id.as_deref(), rows[1].candidates.len()),
            (None, 2)
        );
        assert_eq!(rows[2].error.as_deref(), Some("檔案內容與副檔名不符"));
    }

    #[test]
    fn jpg_pairs_with_the_png_asset_and_is_stored_as_png() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        fs::write(g.join("img/pictures/hero.png"), PNG).unwrap();
        let token = w.scanner().scan_plan(&p).unwrap().token;
        w.scanner().scan_commit(&p, &token).unwrap();
        let input = w.dir.0.join("input");
        fs::create_dir(&input).unwrap();
        let jpg = include_bytes!("../tests/fixtures/upload/rotated.jpg");
        fs::write(input.join("hero.jpg"), jpg).unwrap();
        let v = w.versions();
        let mut batch = BatchImports::default();
        let rows = batch.choose(&v, &p, &input).unwrap();
        let hero = w
            .assets(&p)
            .into_iter()
            .find(|a| a.path == "img/pictures/hero.png")
            .unwrap()
            .id;
        assert_eq!(
            (rows[0].asset_id.as_deref(), rows[0].error.as_deref()),
            (Some(hero.as_str()), None)
        );
        let inspection = batch.inspect(&v, &rows[0].token, &hero).unwrap();
        assert_eq!(inspection.checked.differences[0], "格式：JPG → PNG");
        let pairing = Pairing {
            token: rows[0].token.clone(),
            asset_id: hero.clone(),
            accepted: true,
        };
        batch.commit(&v, &p, &[pairing]).unwrap();
        let state = v.state(&hero).unwrap();
        let stored = v.bytes(&hero, state.active.as_deref()).unwrap();
        assert_eq!(
            (state.versions[0].name.as_str(), &stored[1..4]),
            ("hero.png", &b"PNG"[..])
        );
        assert_eq!(
            read(&g.join("img/pictures/hero.png")),
            PNG,
            "the game is not written"
        );
    }

    #[test]
    fn pairs_exact_relative_paths_and_leaves_same_file_name_ambiguous() {
        let mut w = Workspace::new();
        let (p, _) = twins(&mut w);
        let input = w.dir.0.join("input");
        fs::create_dir_all(input.join("img/pictures")).unwrap();
        fs::write(input.join("img/pictures/a.png"), PNG).unwrap();
        fs::write(input.join("a.png"), PNG).unwrap();
        let files = BatchImports::default()
            .choose(&w.versions(), &p, &input)
            .unwrap();
        assert_eq!(
            files.iter().find(|f| f.path == "a.png").unwrap().asset_id,
            None
        );
        let expected = w
            .assets(&p)
            .into_iter()
            .find(|a| a.path == "img/pictures/a.png")
            .map(|a| a.id);
        assert_eq!(
            files
                .iter()
                .find(|f| f.path == "img/pictures/a.png")
                .unwrap()
                .asset_id,
            expected
        );
    }

    #[test]
    fn commits_atomically_and_detects_changes_since_choosing() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        let input = w.dir.0.join("input");
        copy_dir(&g.join("img"), &input.join("img"));
        let v = w.versions();
        let mut batch = BatchImports::default();
        let files = batch.choose(&v, &p, &input).unwrap();
        batch.commit(&v, &p, &pair(&files, None)).unwrap();
        let assets = w.assets(&p);
        for a in &assets {
            assert_eq!(v.state(&a.id).unwrap().versions.len(), 1);
        }
        let files = batch.choose(&v, &p, &input).unwrap();
        fs::write(input.join(&files[0].path), "modified").unwrap();
        assert!(batch.commit(&v, &p, &pair(&files, None)).is_err());
        for a in &assets {
            assert_eq!(v.state(&a.id).unwrap().versions.len(), 1);
        }
    }

    #[test]
    fn importing_part_of_a_batch_keeps_the_rest_for_later() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        let input = w.dir.0.join("input");
        copy_dir(&g.join("img"), &input.join("img"));
        let v = w.versions();
        let mut batch = BatchImports::default();
        let files = batch.choose(&v, &p, &input).unwrap();
        let pairs = pair(&files, None);
        batch.commit(&v, &p, &pairs[..1]).unwrap();
        assert_eq!(
            batch.commit(&v, &p, &pairs[..1]).unwrap_err().to_string(),
            "批次已過期"
        );
        batch.commit(&v, &p, &pairs[1..]).unwrap();
        for a in w.assets(&p) {
            assert_eq!(v.state(&a.id).unwrap().versions.len(), 1);
        }
    }

    #[test]
    fn duplicate_targets_or_sources_leave_no_partial_versions() {
        let mut w = Workspace::new();
        let (p, g) = twins(&mut w);
        let input = w.dir.0.join("input");
        copy_dir(&g.join("img"), &input.join("img"));
        let v = w.versions();
        let first = w.assets(&p)[0].id.clone();
        let mut batch = BatchImports::default();
        let files = batch.choose(&v, &p, &input).unwrap();
        assert!(
            batch
                .commit(&v, &p, &pair(&files, Some(&first)))
                .unwrap_err()
                .to_string()
                .contains("重複")
        );
        let twice = [pair(&files, None)[0].clone(), pair(&files, None)[0].clone()];
        assert_eq!(
            batch.commit(&v, &p, &twice).unwrap_err().to_string(),
            "來源重複"
        );
        assert!(v.state(&first).unwrap().versions.is_empty());
    }

    #[test]
    fn rejects_cross_project_pairing() {
        let mut w = Workspace::new();
        let (p, _) = twins(&mut w);
        let (other, _) = w.ready("other");
        let file = w.dir.0.join("a.png");
        fs::write(&file, PNG).unwrap();
        let v = w.versions();
        let mut batch = BatchImports::default();
        let row = batch.choose_files(&v, &p, &[file]).unwrap().remove(0);
        let foreign = w.assets(&other)[0].id.clone();
        assert_eq!(
            batch
                .inspect(&v, &row.token, &foreign)
                .unwrap_err()
                .to_string(),
            "跨專案配對遭拒"
        );
        let pairing = Pairing {
            token: row.token,
            asset_id: foreign,
            accepted: true,
        };
        assert_eq!(
            batch.commit(&v, &p, &[pairing]).unwrap_err().to_string(),
            "跨專案配對遭拒"
        );
    }
}
