//! Data shapes shared with the UI. Each type mirrors an interface in
//! `src/shared/contracts.ts`; `serde` renames fields to camelCase so the JSON the Tauri shell
//! sends is identical to what the React code already reads.

use crate::error::{Error, Result, bail};
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// RPG Maker engine. Serialized as `"MV"` / `"MZ"`, like the TypeScript union type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Engine {
    MV,
    MZ,
}

impl Engine {
    /// Extension an encrypted image must use for this engine.
    pub fn encrypted_extension(self) -> &'static str {
        match self {
            Engine::MV => ".rpgmvp",
            Engine::MZ => ".png_",
        }
    }
}

/// Lifecycle of a project row (`projects.status`).
///
/// TypeScript stores these as free strings; here an unknown value is an error instead of
/// silently flowing through, and `match` forces every caller to handle every state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    /// First scan in progress.
    Scanning,
    /// The app stopped during a scan; marked at startup.
    Interrupted,
    Cancelled,
    Failed,
    /// Scan finished with some unreadable assets.
    Warnings,
    Ready,
    /// Permanent deletion started but did not finish; can be retried.
    Deleting,
    /// In "Recently deleted" (`project_trash`): read-only until restored or purged.
    Trashed,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectStatus::Scanning => "scanning",
            ProjectStatus::Interrupted => "interrupted",
            ProjectStatus::Cancelled => "cancelled",
            ProjectStatus::Failed => "failed",
            ProjectStatus::Warnings => "warnings",
            ProjectStatus::Ready => "ready",
            ProjectStatus::Deleting => "deleting",
            ProjectStatus::Trashed => "trashed",
        }
    }
    /// A completed scan; only these projects may be applied to the game.
    pub fn is_complete(self) -> bool {
        matches!(self, ProjectStatus::Ready | ProjectStatus::Warnings)
    }
}

impl fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ProjectStatus {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        Ok(match s {
            "scanning" => ProjectStatus::Scanning,
            "interrupted" => ProjectStatus::Interrupted,
            "cancelled" => ProjectStatus::Cancelled,
            "failed" => ProjectStatus::Failed,
            "warnings" => ProjectStatus::Warnings,
            "ready" => ProjectStatus::Ready,
            "deleting" => ProjectStatus::Deleting,
            "trashed" => ProjectStatus::Trashed,
            other => bail!("未知的專案狀態：{other}"),
        })
    }
}

impl FromStr for Engine {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s {
            "MV" => Ok(Engine::MV),
            "MZ" => Ok(Engine::MZ),
            other => bail!("未知的引擎：{other}"),
        }
    }
}

/// Implementing rusqlite's `FromSql` trait lets `row.get::<_, ProjectStatus>(i)` parse the
/// TEXT column directly; a bad value becomes a normal SQLite conversion error.
macro_rules! text_column {
    ($ty:ty) => {
        impl rusqlite::types::FromSql for $ty {
            fn column_result(
                value: rusqlite::types::ValueRef<'_>,
            ) -> rusqlite::types::FromSqlResult<Self> {
                let text = value.as_str()?;
                text.parse()
                    .map_err(|e: Error| rusqlite::types::FromSqlError::Other(Box::new(e)))
            }
        }
        // rusqlite 0.44: values are written through an `Assign` handle instead of returned.
        impl rusqlite::types::ToSql for $ty {
            fn to_sql(&self, a: rusqlite::types::Assign<'_>) -> rusqlite::Result<()> {
                a.assign_transient_text(self.to_string())
            }
        }
    };
}
text_column!(ProjectStatus);
text_column!(Engine);

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Engine::MV => "MV",
            Engine::MZ => "MZ",
        })
    }
}

/// `Project` in contracts.ts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub root: String,
    pub engine: Engine,
    pub status: ProjectStatus,
    pub created: String,
}

/// `Asset` in contracts.ts. A row with `error` set has no usable original.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: String,
    pub project_id: String,
    pub path: String,
    pub hash: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// 1 when the original has transparency, 0 otherwise (kept numeric for the UI).
    pub alpha: Option<u8>,
    pub error: Option<String>,
}

impl Asset {
    /// Has a verified original that versions and operations can build on.
    pub fn is_usable(&self) -> bool {
        self.error.is_none() && self.hash.is_some()
    }
}

/// `Group` in contracts.ts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub asset_ids: Vec<String>,
}

/// Trim like JavaScript's `String.prototype.trim`, which also strips U+FEFF.
pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// Length as JavaScript counts it (UTF-16 code units), so name limits match the UI exactly.
pub(crate) fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_and_engine_round_trip() {
        // JSON field names are checked end to end once the Tauri shell exists (stage 5).
        let a = Asset {
            id: "a".into(),
            project_id: "p".into(),
            path: "img/x.png".into(),
            hash: None,
            width: Some(4),
            height: None,
            alpha: Some(1),
            error: Some("壞".into()),
        };
        assert_eq!(
            ProjectStatus::from_str("warnings").unwrap(),
            ProjectStatus::Warnings
        );
        assert_eq!(ProjectStatus::Deleting.to_string(), "deleting");
        assert!(ProjectStatus::from_str("nope").is_err());
        assert_eq!(
            Engine::from_str("MZ").unwrap().encrypted_extension(),
            ".png_"
        );
        assert!(!a.is_usable());
    }

    #[test]
    fn javascript_string_rules() {
        assert_eq!(js_trim("\u{feff} 名稱 \n"), "名稱");
        assert_eq!(js_len("😀"), 2);
        assert_eq!(js_len("新名稱"), 3);
    }
}
