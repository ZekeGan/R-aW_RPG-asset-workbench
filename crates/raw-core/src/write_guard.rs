//! Storage-failure lock. Port of `src/main/core/write-guard.ts`.
//!
//! After a disk or database failure, every write is refused (even across restarts, via a
//! marker file) until a real database and disk probe succeeds. Validation errors such as
//! a bad PNG never trigger the lock.

use crate::error::{Error, Result, bail};
use crate::fs::write_new;
use crate::store::Store;
use rusqlite::ErrorCode;
use serde::Serialize;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// `StorageHealth` in contracts.ts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StorageHealth {
    pub blocked: bool,
    pub error: Option<String>,
}

pub struct WriteGuard {
    root: PathBuf,
    marker: PathBuf,
    failure: Option<String>,
}

#[derive(serde::Deserialize, Serialize)]
struct Marker {
    error: Option<String>,
}

/// Errors that mean storage itself is unhealthy. TypeScript matches Node error codes
/// (`SQLITE_IOERR…`, `ENOSPC`, `EIO`, `EROFS`, `EACCES`, `EPERM`); Rust matches the
/// equivalent typed kinds, so the check works for Windows error numbers too.
fn is_storage_failure(e: &Error) -> bool {
    match e {
        Error::Rule(_) => false,
        Error::Io(io) => {
            matches!(
                io.kind(),
                ErrorKind::StorageFull
                    | ErrorKind::QuotaExceeded
                    | ErrorKind::ReadOnlyFilesystem
                    | ErrorKind::PermissionDenied
            ) || (cfg!(unix) && io.raw_os_error() == Some(5))
        } // EIO
        Error::Sqlite(rusqlite::Error::SqliteFailure(f, _)) => matches!(
            f.code,
            ErrorCode::SystemIoFailure
                | ErrorCode::DiskFull
                | ErrorCode::DatabaseCorrupt
                | ErrorCode::NotADatabase
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        ),
        Error::Sqlite(_) => false,
    }
}

impl WriteGuard {
    /// Load the lock state of a tool data folder.
    pub fn open(root: &Path) -> WriteGuard {
        let marker = root.join("storage-failure.json");
        let failure = match fs::read(&marker) {
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(_) => Some("儲存故障紀錄無法讀取".to_string()),
            Ok(bytes) => Some(match serde_json::from_slice::<Marker>(&bytes) {
                Ok(Marker { error: Some(e) }) if !e.is_empty() => e,
                Ok(_) => "上次儲存失敗".to_string(),
                Err(_) => "儲存故障紀錄無法讀取".to_string(),
            }),
        };
        WriteGuard {
            root: root.to_path_buf(),
            marker,
            failure,
        }
    }

    pub fn status(&self) -> StorageHealth {
        StorageHealth {
            blocked: self.failure.is_some(),
            error: self.failure.clone(),
        }
    }

    pub fn assert_writable(&self) -> Result<()> {
        match &self.failure {
            Some(f) => bail!("儲存故障：請先重試儲存檢查。{f}"),
            None => Ok(()),
        }
    }

    /// Lock writes if `error` is a storage failure. The in-memory lock remains even when
    /// the marker itself cannot be written.
    pub fn record(&mut self, error: &Error) {
        if !is_storage_failure(error) {
            return;
        }
        let message = error.to_string();
        let json = serde_json::to_vec(&Marker {
            error: Some(message.clone()),
        })
        .expect("serializable");
        let _ = fs::File::create(&self.marker).and_then(|mut f| {
            std::io::Write::write_all(&mut f, &json)?;
            f.sync_all()
        });
        self.failure = Some(message);
    }

    /// Run a write; a storage failure it returns locks further writes.
    pub fn guarded<T>(&mut self, write: impl FnOnce() -> Result<T>) -> Result<T> {
        self.assert_writable()?;
        let result = write();
        if let Err(e) = &result {
            self.record(e);
        }
        result
    }

    /// Probe the database (integrity check and a real write) and the disk; unlock on success.
    pub fn retry(&mut self, store: &Store) -> Result<StorageHealth> {
        let probe = self
            .root
            .join(format!(".storage-probe-{}", crate::new_id()));
        let result = (|| -> Result<()> {
            let check: String = store
                .conn
                .query_row("PRAGMA quick_check", [], |r| r.get(0))?;
            if check != "ok" {
                bail!("資料庫完整性檢查失敗");
            }
            let tx = store.conn.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO storage_probe VALUES(1,?) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
                [crate::new_id()],
            )?;
            tx.commit()?;
            write_new(&probe, b"probe")?;
            fs::remove_file(&probe)?;
            if let Err(e) = fs::remove_file(&self.marker)
                && e.kind() != ErrorKind::NotFound
            {
                return Err(e.into());
            }
            Ok(())
        })();
        let _ = fs::remove_file(&probe);
        match result {
            Ok(()) => {
                self.failure = None;
                Ok(self.status())
            }
            Err(e) => {
                self.failure = Some(e.to_string());
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Workspace;

    #[test]
    fn storage_failure_blocks_across_restart_until_a_probe_succeeds() {
        let w = Workspace::new();
        let mut guard = WriteGuard::open(&w.data);
        let full = Error::Io(std::io::Error::from(ErrorKind::StorageFull));
        assert!(guard.guarded(|| -> Result<()> { Err(full) }).is_err());
        assert!(
            guard
                .assert_writable()
                .unwrap_err()
                .to_string()
                .starts_with("儲存故障")
        );
        assert!(
            guard.guarded(|| Ok(())).is_err(),
            "writes are refused while blocked"
        );
        let mut reopened = WriteGuard::open(&w.data);
        assert!(reopened.status().blocked);
        assert!(!reopened.retry(&w.store).unwrap().blocked);
        assert!(!WriteGuard::open(&w.data).status().blocked);
    }

    #[test]
    fn validation_errors_do_not_mark_storage_failed() {
        let w = Workspace::new();
        let mut guard = WriteGuard::open(&w.data);
        guard.record(&crate::error::rule("wrong png"));
        guard.record(&Error::Io(std::io::Error::from(ErrorKind::NotFound)));
        assert!(!guard.status().blocked);
        fs::write(w.data.join("storage-failure.json"), "{").unwrap();
        assert_eq!(
            WriteGuard::open(&w.data).status().error.as_deref(),
            Some("儲存故障紀錄無法讀取")
        );
    }
}
