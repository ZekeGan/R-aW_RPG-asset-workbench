//! Game-write operations. Stage 2 only ports the read side that other services depend on
//! (`assertEditable`, unfinished-operation checks) from `src/main/core/operations.ts`;
//! apply / restore / recovery arrive in stage 3.

use crate::catalog;
use crate::error::{Result, bail};
use crate::model::ProjectStatus;
use rusqlite::Connection;

/// Operation statuses that need no recovery.
pub const SETTLED: [&str; 3] = ["committed", "recovered", "cancelled"];

/// Whether the project has an operation that is not settled (needs recovery).
pub fn has_unfinished(conn: &Connection, project_id: &str) -> Result<bool> {
    let n: i64 = conn.query_row(
        "SELECT count(*) FROM operations WHERE project_id=? AND status NOT IN (?,?,?)",
        [project_id, SETTLED[0], SETTLED[1], SETTLED[2]],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

/// Refuse edits while a deletion or an unfinished operation is pending.
///
/// TypeScript also checks an in-memory `busy` flag. In Rust the shell will hold the core
/// behind one lock, so two writes can never interleave; that check is enforced by the type
/// system instead of a flag.
pub fn assert_editable(conn: &Connection, project_id: &str) -> Result<()> {
    if catalog::find_project(conn, project_id)?.map(|p| p.status) == Some(ProjectStatus::Deleting) {
        bail!("專案刪除未完成，請返回首頁重試刪除");
    }
    if has_unfinished(conn, project_id)? {
        bail!("專案有未完成操作，請先恢復");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    #[test]
    fn editable_only_without_deletion_or_unfinished_work() {
        let f = Fixture::new();
        let c = &f.store.conn;
        assert!(assert_editable(c, &f.project).is_ok());
        c.execute("INSERT INTO operations VALUES('o',?,'apply','committed','[]',NULL)", [&f.project]).unwrap();
        assert!(assert_editable(c, &f.project).is_ok());
        c.execute("INSERT INTO operations VALUES('x',?,'apply','applying','[]',NULL)", [&f.project]).unwrap();
        assert_eq!(assert_editable(c, &f.project).unwrap_err().to_string(), "專案有未完成操作，請先恢復");
        c.execute("UPDATE projects SET status='deleting'", []).unwrap();
        assert_eq!(assert_editable(c, &f.project).unwrap_err().to_string(), "專案刪除未完成，請返回首頁重試刪除");
    }
}
