//! SQLite connection and schema. Port of `src/main/infra/store.ts` and `schema.ts`.
//!
//! The database file is the one the former Electron version wrote, so the same
//! `sql/schema_v1.sql` applies, and files written by a newer schema are refused.

use crate::error::{Result, bail};
use rusqlite::Connection;
use std::path::Path;

/// Newest layout this build reads (`PRAGMA user_version`). The Electron version wrote 1.
/// Opening never upgrades a file: version 2 (the "Recently deleted" table) is written only
/// when a project is first moved there, see [`enable_trash`], so saved data stays byte-for-byte
/// unchanged until a feature needs it, and older builds then refuse the file instead of
/// misreading a `trashed` project.
pub const SCHEMA_VERSION: i64 = 2;
const SCHEMA_V1: &str = include_str!("../sql/schema_v1.sql");
const SCHEMA_V2: &str = include_str!("../sql/schema_v2.sql");

/// Create the version 2 table and mark the file as version 2. Call inside the transaction
/// that first uses it.
pub fn enable_trash(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA_V2)?;
    conn.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION}"))?;
    Ok(())
}

/// Whether a table exists (version 1 files lack the version 2 tables).
pub fn has_table(conn: &Connection, name: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?)",
        [name],
        |r| r.get(0),
    )?)
}
/// An open catalog database with verified durability settings.
pub struct Store {
    pub conn: Connection,
}

/// Connection settings that must hold before any write.
#[derive(Debug, PartialEq, Eq)]
pub struct Settings {
    pub journal: String,
    pub synchronous: i64,
    pub foreign_keys: i64,
}

impl Store {
    /// Open (or create) the database, enforce WAL / FULL sync / foreign keys, apply the schema.
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path)?;
        // `PRAGMA journal_mode = WAL` returns a row, so it is read with query_row.
        conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))?;
        conn.execute_batch("PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;
        let store = Store { conn };
        let s = store.settings()?;
        if s.journal != "wal" || s.synchronous != 2 || s.foreign_keys != 1 {
            bail!("SQLite 設定驗證失敗");
        }
        store.apply_schema()?;
        Ok(store)
    }

    pub fn settings(&self) -> Result<Settings> {
        let pragma = |name: &str| {
            self.conn
                .query_row(&format!("PRAGMA {name}"), [], |r| r.get::<_, i64>(0))
        };
        Ok(Settings {
            journal: self
                .conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))?,
            synchronous: pragma("synchronous")?,
            foreign_keys: pragma("foreign_keys")?,
        })
    }

    pub fn user_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    fn apply_schema(&self) -> Result<()> {
        let version = self.user_version()?;
        if version > SCHEMA_VERSION {
            bail!("資料庫版本較新，請使用相符版本的工具");
        }
        // `unchecked_transaction` works through `&self`; it rolls back automatically if
        // dropped without `commit()`, e.g. when `?` returns early.
        let tx = self.conn.unchecked_transaction()?;
        tx.execute_batch(SCHEMA_V1)?;
        if version < 1 {
            tx.execute_batch("PRAGMA user_version = 1")?;
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn tables(store: &Store) -> Vec<String> {
        let mut stmt = store
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    }

    #[test]
    fn creates_schema_and_persists_unicode() {
        let t = TempDir::new();
        let path = t.0.join("catalog.sqlite");
        {
            let store = Store::open(&path).unwrap();
            assert_eq!(store.user_version().unwrap(), 1);
            assert_eq!(
                store.settings().unwrap(),
                Settings {
                    journal: "wal".into(),
                    synchronous: 2,
                    foreign_keys: 1
                }
            );
            store
                .conn
                .execute(
                    "INSERT INTO projects VALUES(?,?,?,?,?,?,?)",
                    ["p", "重新啟動測試 ✓", "r", "r", "MV", "ready", "now"],
                )
                .unwrap();
        } // `store` is dropped here, which closes the connection.
        let store = Store::open(&path).unwrap();
        let name: String = store
            .conn
            .query_row("SELECT name FROM projects", [], |r| r.get(0))
            .unwrap();
        assert_eq!(name, "重新啟動測試 ✓");
        assert!(tables(&store).contains(&"selections".to_string()));
    }

    #[test]
    fn upgrades_legacy_file_and_refuses_newer() {
        let t = TempDir::new();
        let legacy = t.0.join("legacy.sqlite");
        Connection::open(&legacy)
            .unwrap()
            .execute_batch(
                "CREATE TABLE poc_note(id INTEGER PRIMARY KEY CHECK(id=1), note TEXT NOT NULL, updated_at TEXT NOT NULL); PRAGMA user_version=1",
            )
            .unwrap();
        let store = Store::open(&legacy).unwrap();
        assert!(tables(&store).contains(&"groups".to_string()));
        // Opening does not upgrade: the version 2 table appears only when first used.
        assert!(!tables(&store).contains(&"project_trash".to_string()));
        assert_eq!(store.user_version().unwrap(), 1);

        let newer = t.0.join("newer.sqlite");
        Connection::open(&newer)
            .unwrap()
            .execute_batch("PRAGMA user_version = 3")
            .unwrap();
        let err = Store::open(&newer).err().unwrap();
        assert_eq!(err.to_string(), "資料庫版本較新，請使用相符版本的工具");
    }
}
