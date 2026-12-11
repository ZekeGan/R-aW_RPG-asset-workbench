//! Scripted dialogs for the automated UI tests (tests/tauri-ui.mts). Debug builds only: a release
//! build compiles the stubs at the bottom and always shows the real dialogs.
//!
//! With `RAW_TEST_DIALOGS=<file>`, every dialog that waits for an answer takes the first line of
//! that file (a folder or file path, or one of `ok`, `overwrite`, `skip`, `retry`, `discard`,
//! `cancel`; an empty file answers `cancel`) instead of opening a window. Every dialog, including
//! notices and errors, is appended to `<file>.log` as `kind<TAB>text<TAB>answer`.

#[cfg(debug_assertions)]
mod enabled {
    use std::fs;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    static LOCK: Mutex<()> = Mutex::new(());

    fn script() -> Option<PathBuf> {
        std::env::var_os("RAW_TEST_DIALOGS").map(PathBuf::from)
    }

    fn log(path: &Path, kind: &str, text: &str, answer: &str) {
        let mut log = path.as_os_str().to_owned();
        log.push(".log");
        if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(
                file,
                "{kind}\t{}\t{answer}",
                text.replace(['\n', '\t'], " ")
            );
        }
    }

    /// The scripted answer for a dialog that waits, or `None` when no script is set.
    pub fn answer(kind: &str, text: &str) -> Option<String> {
        let path = script()?;
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let queue = fs::read_to_string(&path).unwrap_or_default();
        let mut lines = queue.lines();
        let first = lines
            .next()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .unwrap_or("cancel")
            .to_string();
        let _ = fs::write(&path, lines.collect::<Vec<_>>().join("\n"));
        log(&path, kind, text, &first);
        Some(first)
    }

    /// Record a dialog that only informs; `true` when scripted (the real dialog is not shown).
    pub fn record(kind: &str, text: &str) -> bool {
        let Some(path) = script() else { return false };
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        log(&path, kind, text, "");
        true
    }
}

#[cfg(debug_assertions)]
pub use enabled::{answer, record};

#[cfg(not(debug_assertions))]
pub fn answer(_kind: &str, _text: &str) -> Option<String> {
    None
}

#[cfg(not(debug_assertions))]
pub fn record(_kind: &str, _text: &str) -> bool {
    false
}
