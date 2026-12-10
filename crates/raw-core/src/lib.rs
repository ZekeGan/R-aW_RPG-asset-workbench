//! `raw-core`: the UI-independent core of R-aW — RPG Asset Workbench.
//!
//! This crate is the Rust port of `src/main/infra` and, later, `src/main/core`. It must not
//! depend on any UI framework, so it can be tested with `cargo test` and reused by the Tauri
//! shell (or a CLI). Error messages keep the Traditional Chinese source text used as
//! translation keys by the existing UI.
//!
//! Ported so far (stage 1):
//! - [`codec`]: the standard RPG Maker MV/MZ image container.
//! - [`png`]: static-PNG structure checks and strict validation decode.
//! - [`fs`]: confined paths, stable reads, exclusive verified writes, image listing.
//! - [`store`]: SQLite connection settings and the shared schema.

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
        assert!(id.chars().all(|c| c == '-' || c.is_ascii_digit() || c.is_ascii_lowercase()));
        assert_eq!(&id[14..15], "4");
    }
}
