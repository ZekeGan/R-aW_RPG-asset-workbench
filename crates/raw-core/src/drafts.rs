//! Single-use creation candidates. Port of `src/main/core/project-drafts.ts`.
//!
//! A folder chosen in the native dialog or dropped on the window becomes a candidate;
//! creating a project consumes the token and re-detects the game, so a changed
//! `System.json` is refused.

use crate::detect::{GameInfo, NOT_A_GAME, detect_game};
use crate::error::{Result, bail};
use crate::model::{Engine, ProjectStatus};
use rusqlite::Connection;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// How far up from a dropped file or folder the game root is looked for.
const DROP_DEPTH: usize = 6;

/// What letting go of a drag on the project list would do (`DropCheck` in contracts.ts).
/// Computed while the drag is still over the window; it changes nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DropCheck {
    /// A game without a project: dropping it shows the creation confirmation.
    Game {
        name: String,
        engine: Engine,
        root: String,
    },
    /// A game that already has a project: dropping it opens that project.
    Existing {
        id: String,
        name: String,
    },
    /// A game whose project is in "Recently deleted": restore or purge it first.
    Trashed {
        name: String,
    },
    NotGame,
    Images,
    Many,
    Unreadable {
        error: String,
    },
}

fn is_image(path: &Path) -> bool {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    ["png", "jpg", "jpeg", "webp", "gif", "bmp", "rpgmvp", "png_"].contains(&ext.as_str())
        && path.is_file()
}

/// Find the game a dropped path belongs to: the path itself, or a folder up to
/// [`DROP_DEPTH`] levels above it (so `Game.exe`, `www` or any file inside works).
/// Errors other than "not a game" (a bad key, two engines) come from the game itself and
/// are returned as they are.
pub fn find_game(path: &Path) -> Result<GameInfo> {
    let path = std::fs::canonicalize(path)?;
    let start = if path.is_dir() {
        path.as_path()
    } else {
        path.parent().unwrap_or(&path)
    };
    for dir in start.ancestors().take(DROP_DEPTH + 1) {
        match detect_game(dir) {
            Ok(game) => return Ok(game),
            Err(e) if e.to_string() == NOT_A_GAME => {}
            Err(e) => return Err(e),
        }
    }
    bail!("{NOT_A_GAME}")
}

/// Check what dropping `paths` would do. Read-only.
pub fn check_drop(conn: &Connection, paths: &[String]) -> Result<DropCheck> {
    let all_images = !paths.is_empty() && paths.iter().all(|p| is_image(Path::new(p)));
    if all_images {
        return Ok(DropCheck::Images);
    }
    let [path] = paths else {
        return Ok(DropCheck::Many);
    };
    let game = match find_game(Path::new(path)) {
        Ok(game) => game,
        Err(e) if e.to_string() == NOT_A_GAME => return Ok(DropCheck::NotGame),
        Err(e) => {
            return Ok(DropCheck::Unreadable {
                error: e.to_string(),
            });
        }
    };
    let root = game.root_string();
    let existing: Option<(String, String, ProjectStatus)> =
        rusqlite::OptionalExtension::optional(conn.query_row(
            "SELECT id, name, status FROM projects WHERE root_key=?",
            [crate::scan::root_key(&root)],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ))?;
    Ok(match existing {
        Some((_, name, ProjectStatus::Trashed)) => DropCheck::Trashed { name },
        Some((id, name, _)) => DropCheck::Existing { id, name },
        None => DropCheck::Game {
            name: game.name,
            engine: game.engine,
            root,
        },
    })
}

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
        self.candidate(detect_game(path)?)
    }

    /// Like [`ProjectDrafts::choose`] for a dropped path: the game root is looked for upward.
    pub fn choose_dropped(&mut self, path: &Path) -> Result<ProjectDraft> {
        self.clear();
        self.candidate(find_game(path)?)
    }

    fn candidate(&mut self, game: GameInfo) -> Result<ProjectDraft> {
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

    fn check(w: &Workspace, paths: &[&std::path::Path]) -> DropCheck {
        let paths: Vec<String> = paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        check_drop(&w.store.conn, &paths).unwrap()
    }

    #[test]
    fn a_drop_finds_the_game_from_anything_inside_it() {
        let w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                wrapped: true,
                ..Default::default()
            },
        );
        std::fs::write(g.join("Game.exe"), "").unwrap();
        let root = std::fs::canonicalize(g.join("www"))
            .unwrap()
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_string();
        for dropped in [
            g.clone(),
            g.join("www"),
            g.join("Game.exe"),
            g.join("www/img/pictures"),
        ] {
            let DropCheck::Game {
                root: found,
                engine,
                ..
            } = check(&w, &[&dropped])
            else {
                panic!("{dropped:?} should be a game")
            };
            assert_eq!((found.as_str(), engine), (root.as_str(), Engine::MZ));
        }
        let mut drafts = ProjectDrafts::default();
        assert_eq!(
            drafts.choose_dropped(&g.join("Game.exe")).unwrap().root,
            root
        );
    }

    #[test]
    fn a_drop_explains_what_it_cannot_do() {
        let mut w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        let other = w.dir.0.join("not-a-game");
        std::fs::create_dir_all(&other).unwrap();
        assert_eq!(check(&w, &[&other]), DropCheck::NotGame);
        assert_eq!(
            check(&w, &[&g.join("img/pictures/a.png")]),
            DropCheck::Images
        );
        assert_eq!(check(&w, &[&g, &other]), DropCheck::Many);
        assert!(matches!(
            check(&w, &[&w.dir.0.join("missing")]),
            DropCheck::Unreadable { .. }
        ));
        let project = w.scanner().create(&g, "Mine", true).unwrap();
        assert_eq!(
            check(&w, &[&g]),
            DropCheck::Existing {
                id: project.id.clone(),
                name: "Mine".into()
            }
        );
        // A project in "Recently deleted" still holds its game.
        crate::projects::Projects::new(&w.store, &w.data)
            .trash(&project.id)
            .unwrap();
        assert_eq!(
            check(&w, &[&g]),
            DropCheck::Trashed {
                name: "Mine".into()
            }
        );
        assert!(
            w.scanner()
                .create(&g, "", true)
                .unwrap_err()
                .to_string()
                .contains("最近刪除")
        );
    }

    #[test]
    fn preview_hides_the_key_is_single_use_and_rejects_changed_settings() {
        let w = Workspace::new();
        let g = w.game(
            "game",
            &GameSpec {
                encrypted: true,
                ..Default::default()
            },
        );
        let mut drafts = ProjectDrafts::default();
        let preview = drafts.choose(&g).unwrap();
        assert_eq!((preview.engine, preview.encrypted), (Engine::MZ, true));
        assert_eq!(preview.root, stored_root(&g).unwrap());
        let json = serde_json::to_string(&preview).unwrap();
        assert!(!json.contains("ncryptionKey") && !json.contains(crate::testing::KEY));
        assert_eq!(
            drafts.consume(&preview.token).unwrap(),
            std::fs::canonicalize(&g).unwrap()
        );
        assert!(
            drafts
                .consume(&preview.token)
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
        let stale = drafts.choose(&g).unwrap();
        std::fs::write(g.join("data/System.json"), r#"{"gameTitle":"changed"}"#).unwrap();
        assert!(
            drafts
                .consume(&stale.token)
                .unwrap_err()
                .to_string()
                .contains("設定已變更")
        );
    }

    #[test]
    fn reselecting_or_clearing_invalidates_earlier_tokens() {
        let w = Workspace::new();
        let g = w.game("game", &GameSpec::default());
        let mut drafts = ProjectDrafts::default();
        let first = drafts.choose(&g).unwrap();
        drafts.choose(&g).unwrap();
        assert!(
            drafts
                .consume(&first.token)
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
        let next = drafts.choose(&g).unwrap();
        drafts.clear();
        assert!(
            drafts
                .consume(&next.token)
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
        assert!(
            drafts
                .consume(&g.to_string_lossy())
                .unwrap_err()
                .to_string()
                .contains("過期")
        );
    }
}
