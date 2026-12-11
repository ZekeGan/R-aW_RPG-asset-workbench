//! `raw-core`: the UI-independent core of R-aW — RPG Asset Workbench.
//!
//! It must not depend on any UI framework (checked by `scripts/check-layers.mjs`), so it can be
//! tested with `cargo test` and reused by the Tauri shell (`src-tauri`) or a CLI. Error messages
//! keep the Traditional Chinese source text used as translation keys by the UI.
//!
//! The crate began as a port of the Electron (TypeScript) back end. Module comments that say
//! "Port of `src/main/...`" name those original files; they were removed in 0.7.0 and remain in
//! the git history (for example at commit `0de8b74`, version 0.6.0-rust.13).
//!
//! - Infrastructure: [`codec`], [`png`], [`fs`], [`store`], [`time`].
//! - Catalog: [`detect`], [`scan`], [`catalog`], [`projects`], [`groups`].
//! - Versions and game writes: [`versions`], [`operations`].
//! - Workflows: [`batch`], [`exporter`], [`drafts`], [`write_guard`].

pub mod batch;
pub mod catalog;
pub mod codec;
pub mod detect;
pub mod drafts;
pub mod error;
pub mod exporter;
pub mod fs;
pub mod groups;
pub mod model;
pub mod operations;
pub mod png;
pub mod projects;
pub mod scan;
pub mod store;
pub mod time;
pub mod upload;
pub mod versions;
pub mod write_guard;

#[cfg(test)]
mod testing;

pub use error::{Error, Result};

/// A new random identifier in the same form as Node's `crypto.randomUUID()`
/// (lowercase, hyphenated UUID v4). Used for projects, assets, versions and operations.
pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn ids_match_random_uuid_shape() {
        let id = super::new_id();
        assert_eq!(id.len(), 36);
        assert!(
            id.chars()
                .all(|c| c == '-' || c.is_ascii_digit() || c.is_ascii_lowercase())
        );
        assert_eq!(&id[14..15], "4");
    }
}
