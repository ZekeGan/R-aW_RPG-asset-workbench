//! Export originals or active versions as plain PNG files to a folder outside the game and
//! the tool data. Port of `src/main/core/exporter.ts`.
//!
//! `prepare` checks the destination and lists name collisions; `run` writes each file
//! through a temporary file and only overwrites collisions the user saw in the preflight.

use crate::catalog;
use crate::codec::png_path;
use crate::error::{Result, bail};
use crate::fs::{overlaps, write_new};
use crate::versions::Versions;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const MAX_ITEMS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportSource {
    /// The fixed original, decoded to PNG.
    Original,
    /// The active selection (the original when none is selected).
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConflictPolicy {
    Skip,
    Overwrite,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportItem {
    pub id: String,
    /// Relative destination, the asset path with a `.png` extension.
    pub path: String,
    pub version: Option<String>,
}

/// A checked export, to be confirmed by the user and passed to [`Exporter::run`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPlan {
    pub root: PathBuf,
    pub items: Vec<ExportItem>,
    /// Destinations that already exist.
    pub conflicts: Vec<String>,
}

/// `ExportResult` in contracts.ts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ExportResult {
    pub completed: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<ExportFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportFailure {
    pub path: String,
    pub error: String,
}

fn exists(p: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(p) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Resolve `rel` under `root` segment by segment, refusing links, non-folders and
/// non-files; with `create`, missing folders are made on the way.
fn destination(root: &Path, rel: &str, create: bool) -> Result<PathBuf> {
    if Path::new(rel).is_absolute()
        || rel
            .split(['/', '\\'])
            .any(|p| p.is_empty() || p == ".." || p == "." || p.contains(':'))
    {
        bail!("匯出路徑不合法");
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let mut p = root.to_path_buf();
    for (i, part) in parts.iter().enumerate() {
        let last = i == parts.len() - 1;
        p.push(part);
        let mut stat = exists(&p)?;
        if stat.is_none() && !last && create {
            fs::create_dir(&p)?;
            stat = Some(fs::symlink_metadata(&p)?);
        }
        if let Some(s) = stat {
            if s.file_type().is_symlink() {
                bail!("目的地含符號連結／接合點");
            }
            if !last && !s.is_dir() {
                bail!("目的地不是資料夾");
            }
            if last && !s.is_file() {
                bail!("目的地不是一般檔案");
            }
        }
    }
    Ok(p)
}

pub struct Exporter<'a> {
    versions: &'a Versions<'a>,
    data_root: &'a Path,
}

impl<'a> Exporter<'a> {
    pub fn new(versions: &'a Versions<'a>, data_root: &'a Path) -> Self {
        Exporter {
            versions,
            data_root,
        }
    }

    pub fn prepare(
        &self,
        ids: &[String],
        source: ExportSource,
        selected: &Path,
    ) -> Result<ExportPlan> {
        if ids.is_empty()
            || ids.len() > MAX_ITEMS
            || ids.iter().collect::<HashSet<_>>().len() != ids.len()
        {
            bail!("匯出選擇無效");
        }
        let root = fs::canonicalize(selected)?;
        let mut protected = vec![fs::canonicalize(self.data_root)?];
        protected.extend(
            catalog::projects(self.versions.conn())?
                .into_iter()
                .map(|p| PathBuf::from(p.root)),
        );
        if protected.iter().any(|p| overlaps(p, &root)) {
            bail!("匯出位置不可與遊戲或工具資料重疊");
        }
        let mut items = vec![];
        for id in ids {
            let a = self.versions.asset(id)?;
            let version = match source {
                ExportSource::Active => self.versions.state(id)?.active,
                ExportSource::Original => None,
            };
            items.push(ExportItem {
                id: id.clone(),
                path: png_path(&a.path),
                version,
            });
        }
        if items
            .iter()
            .map(|i| i.path.to_lowercase())
            .collect::<HashSet<_>>()
            .len()
            != items.len()
        {
            bail!("匯出路徑重複，請分開專案匯出");
        }
        let mut conflicts = vec![];
        for i in &items {
            if exists(&destination(&root, &i.path, false)?)?.is_some() {
                conflicts.push(i.path.clone());
            }
        }
        Ok(ExportPlan {
            root,
            items,
            conflicts,
        })
    }

    /// Write every item; failures are reported per file and never stop the others.
    pub fn run(&self, plan: &ExportPlan, policy: ConflictPolicy) -> ExportResult {
        let mut result = ExportResult::default();
        if policy == ConflictPolicy::Cancel {
            result.skipped = plan.items.iter().map(|i| i.path.clone()).collect();
            return result;
        }
        for i in &plan.items {
            match self.write_one(plan, i, policy) {
                Ok(true) => result.completed.push(i.path.clone()),
                Ok(false) => result.skipped.push(i.path.clone()),
                Err(e) => result.failed.push(ExportFailure {
                    path: i.path.clone(),
                    error: e.to_string(),
                }),
            }
        }
        result
    }

    /// `Ok(false)` when skipped.
    fn write_one(&self, plan: &ExportPlan, i: &ExportItem, policy: ConflictPolicy) -> Result<bool> {
        let bytes = self.versions.bytes(&i.id, i.version.as_deref())?;
        let target = destination(&plan.root, &i.path, true)?;
        let existing = exists(&target)?.is_some();
        if existing && policy == ConflictPolicy::Skip {
            return Ok(false);
        }
        if existing && !plan.conflicts.contains(&i.path) {
            bail!("預檢後出現同名檔案，未授權覆蓋");
        }
        let temp = target
            .parent()
            .expect("has a parent")
            .join(format!(".rpg-export-{}", crate::new_id()));
        let written = (|| -> Result<()> {
            write_new(&temp, &bytes)?;
            destination(&plan.root, &i.path, false)?;
            if existing {
                fs::rename(&temp, &target)?;
            } else {
                // A hard link never replaces a file that appeared in the meantime.
                fs::hard_link(&temp, &target)?;
                fs::remove_file(&temp)?;
            }
            if fs::read(&target)? != bytes {
                bail!("匯出後驗證失敗");
            }
            Ok(())
        })();
        let _ = fs::remove_file(&temp);
        written.map(|()| true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{EDIT, GameSpec, PNG, Workspace, fixture_encode, read};
    use crate::versions::ImportItem;

    fn ids(w: &Workspace, p: &str) -> Vec<String> {
        w.assets(p).into_iter().map(|a| a.id).collect()
    }

    #[test]
    fn exports_original_or_active_bytes_with_preserved_paths() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let out = w.dir.0.join("out");
        fs::create_dir(&out).unwrap();
        let assets = w.assets(&p);
        let v = w.versions();
        let item = ImportItem {
            asset_id: assets[0].id.clone(),
            bytes: EDIT.to_vec(),
            name: "e.png".into(),
            accepted: true,
            large_accepted: false,
        };
        v.import_batch(&[item]).unwrap();
        let ex = Exporter::new(&v, &w.data);
        let plan = ex
            .prepare(&ids(&w, &p), ExportSource::Active, &out)
            .unwrap();
        assert_eq!(ex.run(&plan, ConflictPolicy::Skip).completed.len(), 2);
        assert_eq!(read(&out.join(&assets[0].path)), EDIT);
        assert_eq!(read(&out.join(&assets[1].path)), PNG);
        assert_eq!(read(&g.join(&assets[0].path)), PNG);
    }

    #[test]
    fn preflights_collisions_and_honours_cancel_skip_and_overwrite() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let out = w.dir.0.join("out");
        let a = w.assets(&p)[0].clone();
        fs::create_dir_all(out.join("img/pictures")).unwrap();
        fs::write(out.join(&a.path), "existing").unwrap();
        let v = w.versions();
        let ex = Exporter::new(&v, &w.data);
        let plan = ex
            .prepare(std::slice::from_ref(&a.id), ExportSource::Original, &out)
            .unwrap();
        assert_eq!(plan.conflicts, [a.path.as_str()]);
        assert_eq!(
            ex.run(&plan, ConflictPolicy::Cancel).skipped,
            [a.path.as_str()]
        );
        assert_eq!(read(&out.join(&a.path)), b"existing");
        assert_eq!(
            ex.run(&plan, ConflictPolicy::Skip).skipped,
            [a.path.as_str()]
        );
        assert_eq!(read(&out.join(&a.path)), b"existing");
        assert_eq!(
            ex.run(&plan, ConflictPolicy::Overwrite).completed,
            [a.path.as_str()]
        );
        assert_eq!(read(&out.join(&a.path)), PNG);
    }

    #[test]
    fn blocks_protected_destinations_links_and_new_collisions() {
        let mut w = Workspace::new();
        let (p, g) = w.ready("game");
        let out = w.dir.0.join("out");
        fs::create_dir(&out).unwrap();
        let a = w.assets(&p)[0].clone();
        let v = w.versions();
        let ex = Exporter::new(&v, &w.data);
        let one = std::slice::from_ref(&a.id);
        for protected in [&g, &w.data] {
            assert!(
                ex.prepare(one, ExportSource::Original, protected)
                    .unwrap_err()
                    .to_string()
                    .contains("重疊")
            );
        }
        assert_eq!(
            ex.prepare(&[], ExportSource::Original, &out)
                .unwrap_err()
                .to_string(),
            "匯出選擇無效"
        );
        let plan = ex.prepare(one, ExportSource::Original, &out).unwrap();
        fs::create_dir_all(out.join("img/pictures")).unwrap();
        fs::write(out.join(&a.path), "new").unwrap();
        let result = ex.run(&plan, ConflictPolicy::Overwrite);
        assert_eq!(result.failed[0].error, "預檢後出現同名檔案，未授權覆蓋");
        assert_eq!(read(&out.join(&a.path)), b"new");
        fs::remove_dir_all(out.join("img")).unwrap();
        #[cfg(windows)]
        {
            crate::testing::junction(&out.join("img"), &g.join("img"));
            assert!(
                ex.prepare(one, ExportSource::Original, &out)
                    .unwrap_err()
                    .to_string()
                    .contains("連結")
            );
            fs::remove_dir(out.join("img")).unwrap();
        }
    }

    #[test]
    fn reports_a_corrupted_baseline_per_file() {
        let mut w = Workspace::new();
        let (p, _) = w.ready("game");
        let out = w.dir.0.join("out");
        fs::create_dir(&out).unwrap();
        let assets = w.assets(&p);
        fs::write(w.original_path(&p, &assets[0].id), "bad").unwrap();
        let v = w.versions();
        let ex = Exporter::new(&v, &w.data);
        let result = ex.run(
            &ex.prepare(&ids(&w, &p), ExportSource::Original, &out)
                .unwrap(),
            ConflictPolicy::Skip,
        );
        assert_eq!(result.completed, [assets[1].path.clone()]);
        assert_eq!(result.failed.len(), 1);
        assert!(!out.join(&assets[0].path).exists());
    }

    #[test]
    fn encrypted_originals_export_as_png_and_pair_back_by_path() {
        let mut w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                encrypted: true,
                ..Default::default()
            },
        );
        let p = w.scanner().create(&g, "", true).unwrap().id;
        let out = w.dir.0.join("out");
        fs::create_dir(&out).unwrap();
        let v = w.versions();
        let ex = Exporter::new(&v, &w.data);
        let result = ex.run(
            &ex.prepare(&ids(&w, &p), ExportSource::Original, &out)
                .unwrap(),
            ConflictPolicy::Skip,
        );
        assert_eq!(
            result.completed,
            ["img/pictures/a.png", "img/pictures/b.png"]
        );
        assert_eq!(read(&out.join("img/pictures/a.png")), PNG);
        assert_eq!(read(&g.join("img/pictures/a.png_")), fixture_encode(PNG));
        let paired = crate::batch::BatchImports::default()
            .choose(&v, &p, &out)
            .unwrap();
        assert!(paired.iter().all(|f| f.asset_id.is_some()));
    }
}
