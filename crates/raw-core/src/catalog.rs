//! Catalog reads: projects and assets. Port of the query half of `src/main/core/catalog.ts`.
//!
//! Scanning, rescans and relinking (the write half) arrive in stage 3. These functions take a
//! plain `&Connection` so every service can share them.

use crate::error::{Result, bail};
use crate::model::{Asset, Project};
use rusqlite::{Connection, OptionalExtension, Row};

const PROJECT_COLUMNS: &str = "id,name,root,engine,status,created";
const ASSET_COLUMNS: &str = "id,project_id,path,hash,width,height,alpha,error";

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

fn asset_row(r: &Row<'_>) -> rusqlite::Result<Asset> {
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
        assert_eq!(assets.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["img/pictures/a.png", "img/pictures/b.png"]);
        assert!(usable_asset(&f.store.conn, &assets[0].id).is_ok());
        assert_eq!(project(&f.store.conn, "missing").unwrap_err().to_string(), "找不到專案");
        assert_eq!(usable_asset(&f.store.conn, "missing").unwrap_err().to_string(), "沒有可用的原始基準");
    }

    #[test]
    fn unknown_status_is_an_error_not_a_string() {
        let f = Fixture::new();
        f.store.conn.execute("UPDATE projects SET status='weird'", []).unwrap();
        assert!(projects(&f.store.conn).is_err());
    }
}
