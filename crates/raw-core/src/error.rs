//! One error type for the whole crate.
//!
//! Rust has no exceptions: every fallible function returns `Result<T, Error>`, and the `?`
//! operator returns early with the error. `thiserror` derives the `Display` text and the
//! `From` conversions that let `?` turn an `io::Error` or `rusqlite::Error` into ours.

/// Failures surfaced to the user or to the IPC layer.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A rule the application enforces. The text is the Traditional Chinese source message
    /// that the UI translates (same keys as `src/shared/error-messages.ts`).
    #[error("{0}")]
    Rule(String),
    /// An operating-system I/O failure (missing file, permission, disk full, ...).
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A SQLite failure.
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Build a [`Error::Rule`] from anything string-like.
pub(crate) fn rule(message: impl Into<String>) -> Error {
    Error::Rule(message.into())
}

/// `bail!("訊息")` returns `Err(Error::Rule(..))` from the current function, like `throw Error()`.
macro_rules! bail {
    ($($arg:tt)*) => {
        return Err($crate::error::rule(format!($($arg)*)))
    };
}
pub(crate) use bail;
