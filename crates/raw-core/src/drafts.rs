//! Single-use creation candidates. Port of `src/main/core/project-drafts.ts`.
//!
//! Only a folder chosen in the native dialog becomes a candidate; creating a project
//! consumes the token and re-detects the game, so a changed `System.json` is refused.

use crate::detect::{GameInfo, detect_game};
use crate::error::{Result, bail};
use crate::model::Engine;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// `ProjectDraft` in contracts.ts. The encryption key is never exposed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectDraft {
    pub token: String,
    pub root: String,
    pub name: String,
    pub engine: Engine,
    pub encrypted: bool,
}

#[derive(Default)]
pub struct ProjectDrafts {
    draft: Option<(String, GameInfo)>,
}

impl ProjectDrafts {
    pub fn clear(&mut self) {
        self.draft = None;
    }

    pub fn choose(&mut self, path: &Path) -> Result<ProjectDraft> {
        self.clear();
        let game = detect_game(path)?;
        let token = crate::new_id();
        let draft = ProjectDraft {
            token: token.clone(),
            root: game.root_string(),
            name: game.name.clone(),
            engine: game.engine,
            encrypted: game.encryption_key.is_some(),
        };
        self.draft = Some((token, game));
        Ok(draft)
    }

    /// Take the candidate root for creation; the token works once.
    pub fn consume(&mut self, token: &str) -> Result<PathBuf> {
        let Some((_, game)) = self.draft.take().filter(|(t, _)| t == token) else {
            bail!("遊戲辨識已過期，請重新選擇資料夾");
        };
        let current = detect_game(&game.root)?;
        if current != game {
            bail!("遊戲設定已變更，請重新選擇資料夾");
        }
        Ok(current.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::stored_root;
    use crate::testing::{GameSpec, Workspace};

    #[test]
    fn preview_hides_the_key_is_single_use_and_rejects_changed_settings() {
        let w = Workspace::new();
        let g = w.game("game", &GameSpec { encrypted: true, ..Default::default() });
        let mut drafts = ProjectDrafts::default();
        let preview = drafts.choose(&g).unwrap();
        assert_eq!((preview.engine, preview.encrypted), (Engine::MZ, true));
        assert_eq!(preview.root, stored_root(&g).unwrap());
        let json = serde_json::to_string(&preview).unwrap();
        assert!(!json.contains("ncryptionKey") && !json.contains(crate::testing::KEY));
        assert_eq!(drafts.consume(&preview.token).unwrap(), std::fs::canonicalize(&g).unwrap());
        assert!(drafts.consume(&preview.token).unwrap_err().to_string().contains("過期"));
        let stale = drafts.choose(&g).unwrap();
        std::fs::write(g.join("data/System.json"), r#"{"gameTitle":"changed"}"#).unwrap();
        assert!(drafts.consume(&stale.token).unwrap_err().to_string().contains("設定已變更"));
    }

    #[test]
    fn reselecting_or_clearing_invalidates_earlier_tokens() {
        let w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        let mut drafts = ProjectDrafts::default();
        let first = drafts.choose(&g).unwrap();
        drafts.choose(&g).unwrap();
        assert!(drafts.consume(&first.token).unwrap_err().to_string().contains("過期"));
        let next = drafts.choose(&g).unwrap();
        drafts.clear();
        assert!(drafts.consume(&next.token).unwrap_err().to_string().contains("過期"));
        assert!(drafts.consume(&g.to_string_lossy()).unwrap_err().to_string().contains("過期"));
    }
}
