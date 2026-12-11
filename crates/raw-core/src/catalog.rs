//! Catalog reads: projects and assets. Port of the query half of `src/main/core/catalog.ts`.
//!
//! Scanning, rescans and relinking (the write half) arrive in stage 3. These functions take a
//! plain `&Connection` so every service can share them.

use crate::codec;
use crate::detect::detect_game;
use crate::error::{Result, bail};
use crate::fs::{confined, sha256_hex, stable_read};
use crate::model::{Asset, Project};
use crate::png::{ImageInfo, MAX_BYTES, validate_png};
use rusqlite::{Connection, OptionalExtension, Row};
use serde::Serialize;
use std::borrow::Cow;
use std::fs;
use std::path::Path;

pub(crate) const BOOT_LIMIT: usize = 8 * 1024 * 1024;

const PROJECT_COLUMNS: &str = "id,name,root,engine,status,created";
pub(crate) const ASSET_COLUMNS: &str = "id,project_id,path,hash,width,height,alpha,error";

fn project_row(r: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        name: r.get(1)?,
        root: r.get(2)?,
        engine: r.get(3)?,
        status: r.get(4)?,
        created: r.get(5)?,
    })
}

pub(crate) fn asset_row(r: &Row<'_>) -> rusqlite::Result<Asset> {
    Ok(Asset {
        id: r.get(0)?,
        project_id: r.get(1)?,
        path: r.get(2)?,
        hash: r.get(3)?,
        width: r.get(4)?,
        height: r.get(5)?,
        alpha: r.get(6)?,
        error: r.get(7)?,
    })
}

/// All projects, newest first.
pub fn projects(conn: &Connection) -> Result<Vec<Project>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {PROJECT_COLUMNS} FROM projects ORDER BY created DESC"
    ))?;
    let rows = stmt.query_map([], project_row)?;
    // `collect` turns an iterator of `Result<T>` into `Result<Vec<T>>`, stopping at the first error.
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// One project, or `None` when the id is unknown.
pub fn find_project(conn: &Connection, id: &str) -> Result<Option<Project>> {
    Ok(conn
        .query_row(
            &format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE id=?"),
            [id],
            project_row,
        )
        .optional()?)
}

/// One project, failing with the UI's message when it does not exist.
pub fn project(conn: &Connection, id: &str) -> Result<Project> {
    match find_project(conn, id)? {
        Some(p) => Ok(p),
        None => bail!("找不到專案"),
    }
}

/// Assets of a project ordered by path (SQLite binary collation, same as TypeScript).
pub fn assets(conn: &Connection, project_id: &str) -> Result<Vec<Asset>> {
    project(conn, project_id)?;
    let mut stmt = conn.prepare(&format!(
        "SELECT {ASSET_COLUMNS} FROM assets WHERE project_id=? ORDER BY path"
    ))?;
    let rows = stmt.query_map([project_id], asset_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// One usable asset (has a verified original). Mirrors `Versions.asset` in TypeScript.
pub fn usable_asset(conn: &Connection, id: &str) -> Result<Asset> {
    let found = conn
        .query_row(
            &format!("SELECT {ASSET_COLUMNS} FROM assets WHERE id=?"),
            [id],
            asset_row,
        )
        .optional()?;
    match found {
        Some(a) if a.is_usable() => Ok(a),
        _ => bail!("沒有可用的原始基準"),
    }
}

/// Encryption settings captured when the project was created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Codec {
    pub key: Option<String>,
    pub system_hash: String,
}

pub fn codec(conn: &Connection, project_id: &str) -> Result<Option<Codec>> {
    Ok(conn
        .query_row(
            "SELECT encryption_key,system_hash FROM project_codecs WHERE project_id=?",
            [project_id],
            |r| {
                Ok(Codec {
                    key: r.get(0)?,
                    system_hash: r.get(1)?,
                })
            },
        )
        .optional()?)
}

fn key_of(conn: &Connection, project_id: &str) -> Result<Option<String>> {
    Ok(codec(conn, project_id)?.and_then(|c| c.key))
}

/// Game bytes of `path` in this project → PNG bytes.
pub fn decode<'b>(
    conn: &Connection,
    project_id: &str,
    path: &str,
    bytes: &'b [u8],
) -> Result<Cow<'b, [u8]>> {
    codec::decode_game(bytes, path, key_of(conn, project_id)?.as_deref())
}

/// PNG bytes → game bytes for `path` in this project.
pub fn encode<'b>(
    conn: &Connection,
    project_id: &str,
    path: &str,
    png: &'b [u8],
) -> Result<Cow<'b, [u8]>> {
    codec::encode_game(png, path, key_of(conn, project_id)?.as_deref())
}

/// The game folder must still be the same engine, key and `System.json` before any write.
pub fn validate_game(conn: &Connection, id: &str) -> Result<()> {
    let project = project(conn, id)?;
    let codec = codec(conn, id)?;
    let game = detect_game(Path::new(&project.root))?;
    if game.engine != project.engine || codec.as_ref().is_some_and(|c| game.encryption_key != c.key)
    {
        bail!("遊戲引擎或加密設定與原專案不一致");
    }
    if let Some(c) = codec {
        let system = stable_read(
            &confined(Path::new(&project.root), "data/System.json")?,
            BOOT_LIMIT,
        )?;
        if sha256_hex(&system) != c.system_hash {
            bail!("遊戲設定自建立後已變更，禁止寫入");
        }
    }
    Ok(())
}

/// Whether the game folder can be reached and still validates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Availability {
    pub online: bool,
    pub error: Option<String>,
}

pub fn availability(conn: &Connection, id: &str) -> Availability {
    match validate_game(conn, id) {
        Ok(()) => Availability {
            online: true,
            error: None,
        },
        Err(e) => Availability {
            online: false,
            error: Some(format!(
                "找不到或無法驗證遊戲資料夾，請重新連結遊戲位置。{e}"
            )),
        },
    }
}

/// A verified original: decoded PNG bytes plus their image facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Original {
    pub png: Vec<u8>,
    pub info: ImageInfo,
}

/// Read an asset's fixed original backup, verify its hash, decode and validate it.
/// The TypeScript `preview` also builds a thumbnail; that moves to the shell (stage 5).
pub fn original(conn: &Connection, data_root: &Path, asset_id: &str) -> Result<Original> {
    let asset = conn
        .query_row(
            &format!("SELECT {ASSET_COLUMNS} FROM assets WHERE id=?"),
            [asset_id],
            asset_row,
        )
        .optional()?;
    let Some(asset) = asset.filter(Asset::is_usable) else {
        bail!("素材沒有可用的原始基準");
    };
    let rel = format!("projects/{}/originals/{}.png", asset.project_id, asset.id);
    let bytes = stable_read(&confined(&fs::canonicalize(data_root)?, &rel)?, MAX_BYTES)?;
    if Some(sha256_hex(&bytes)) != asset.hash {
        bail!("原始備份損壞，禁止使用");
    }
    let png = decode(conn, &asset.project_id, &asset.path, &bytes)?.into_owned();
    let name = codec::png_path(asset.path.rsplit('/').next().unwrap_or(&asset.path));
    let info = validate_png(&png, &name, false)?;
    Ok(Original { png, info })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Engine, ProjectStatus};
    use crate::testing::Fixture;

    #[test]
    fn reads_projects_and_assets() {
        let f = Fixture::new();
        let p = project(&f.store.conn, &f.project).unwrap();
        assert_eq!((p.engine, p.status), (Engine::MZ, ProjectStatus::Ready));
        let assets = assets(&f.store.conn, &f.project).unwrap();
        assert_eq!(
            assets.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(),
            ["img/pictures/a.png", "img/pictures/b.png"]
        );
        assert!(usable_asset(&f.store.conn, &assets[0].id).is_ok());
        assert_eq!(
            project(&f.store.conn, "missing").unwrap_err().to_string(),
            "找不到專案"
        );
        assert_eq!(
            usable_asset(&f.store.conn, "missing")
                .unwrap_err()
                .to_string(),
            "沒有可用的原始基準"
        );
    }

    #[test]
    fn unknown_status_is_an_error_not_a_string() {
        let f = Fixture::new();
        f.store
            .conn
            .execute("UPDATE projects SET status='weird'", [])
            .unwrap();
        assert!(projects(&f.store.conn).is_err());
    }
}
