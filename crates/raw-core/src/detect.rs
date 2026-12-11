//! RPG Maker MV/MZ game detection. Port of `detectGame` / `bootEngine` in
//! `src/main/core/catalog.ts`.
//!
//! Detection only reads files; game scripts are never executed. The TypeScript version uses
//! three regular expressions; they are reproduced here by small hand-written scanners
//! (documented next to each) so no regex dependency is needed.

use crate::codec::validate_key;
use crate::error::{Error, Result, bail};
use crate::fs::{confined, sha256_hex, stable_read};
use crate::model::Engine;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const BOOT_LIMIT: usize = 8 * 1024 * 1024;

/// What detection learned about a game folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInfo {
    /// Asset root (the folder holding `data/`, `js/` and `img/`), as a real path.
    pub root: PathBuf,
    pub engine: Engine,
    pub name: String,
    /// Lowercase 32-hex key when images are encrypted.
    pub encryption_key: Option<String>,
    /// SHA-256 of `data/System.json`; later writes require it unchanged.
    pub system_hash: String,
}

impl GameInfo {
    /// The root as stored in the database (`C:\Game`, not `\\?\C:\Game`).
    pub fn root_string(&self) -> String {
        crate::fs::display_path(&self.root)
    }
}

/// JavaScript's `\s` also matches U+FEFF.
fn is_js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Index after any whitespace starting at byte `i`.
fn skip_space(s: &str, i: usize) -> usize {
    s[i..]
        .char_indices()
        .find(|&(_, c)| !is_js_space(c))
        .map_or(s.len(), |(k, _)| i + k)
}

/// `/Utils\.RPGMAKER_NAME\s*=\s*['"]ENGINE['"]/.test(code)`
fn declares_engine(code: &str, engine: &str) -> bool {
    const NAME: &str = "Utils.RPGMAKER_NAME";
    let b = code.as_bytes();
    code.match_indices(NAME).any(|(at, _)| {
        let mut i = skip_space(code, at + NAME.len());
        if b.get(i) != Some(&b'=') {
            return false;
        }
        i = skip_space(code, i + 1);
        matches!(b.get(i), Some(b'\'' | b'"'))
            && code[i + 1..].starts_with(engine)
            && matches!(b.get(i + 1 + engine.len()), Some(b'\'' | b'"'))
    })
}

/// `html.replace(/<!--[\s\S]*?-->/g, '')`: an unclosed `<!--` is left as is.
fn strip_html_comments(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<!--") {
        match rest[start + 4..].find("-->") {
            Some(end) => {
                out.push_str(&rest[..start]);
                rest = &rest[start + 4 + end + 3..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// `code.replace(/\/\*[\s\S]*?\*\/|\/\/[^\r\n]*/g, '')`, scanning left to right.
fn strip_js_comments(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut i = 0;
    while i < code.len() {
        let rest = &code[i..];
        if rest.starts_with("/*")
            && let Some(end) = rest[2..].find("*/")
        {
            i += 2 + end + 2;
        } else if rest.starts_with("//") {
            i += rest.find(['\r', '\n']).unwrap_or(rest.len());
        } else {
            let c = rest.chars().next().expect("non-empty");
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Value of `['"]([^'"]+)['"]` starting at a quote, and the index after the closing quote.
fn quoted(s: &str, at: usize) -> Option<(&str, usize)> {
    let b = s.as_bytes();
    if !matches!(b.get(at), Some(b'\'' | b'"')) {
        return None;
    }
    let len = s[at + 1..].find(['\'', '"'])?;
    (len > 0).then(|| (&s[at + 1..at + 1 + len], at + 2 + len))
}

/// `[...html.matchAll(/<script\b[^>]*\bsrc\s*=\s*['"]([^'"]+)['"][^>]*>/gi)].map(m => m[1])`
///
/// The greedy `[^>]*` before `src` makes the regex pick the *last* `src=` inside a tag that
/// matches, so candidates are tried from the end of the tag backwards.
fn script_sources(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase(); // same byte offsets as `html`
    let b = lower.as_bytes();
    let mut found = vec![];
    let mut pos = 0;
    while let Some(k) = lower[pos..].find("<script") {
        let start = pos + k;
        let after = start + "<script".len();
        if b.get(after).is_some_and(|&c| is_word(c)) {
            pos = start + 1;
            continue;
        }
        let Some(len) = lower[after..].find('>') else {
            break;
        };
        let tag = &lower[after..after + len];
        // `rmatch_indices` searches from the end of the tag towards the start.
        let hit = tag.rmatch_indices("src").map(|(j, _)| j).find_map(|j| {
            if j == 0 || is_word(tag.as_bytes()[j - 1]) {
                return None;
            }
            let i = skip_space(tag, j + 3);
            if tag.as_bytes().get(i) != Some(&b'=') {
                return None;
            }
            let q = skip_space(tag, i + 1);
            quoted(tag, q).map(|(_, end)| (q, end))
        });
        match hit {
            Some((q, end)) => {
                // Take the value from the original text to keep its case.
                found.push(html[after + q + 1..after + end - 1].to_string());
                pos = after + len + 1;
            }
            None => pos = start + 1,
        }
    }
    found
}

/// Entries of `/\b(?:const|let|var)\s+scriptUrls\s*=\s*\[([^\]]*)\]/` (first match), then
/// every `['"]([^'"]+)['"]` inside the brackets.
fn script_urls(main: &str) -> Vec<String> {
    let b = main.as_bytes();
    for (i, _) in main.char_indices() {
        if i > 0 && is_word(b[i - 1]) {
            continue;
        }
        let Some(kw) = ["const", "let", "var"]
            .into_iter()
            .find(|k| main[i..].starts_with(k))
        else {
            continue;
        };
        let mut j = i + kw.len();
        let spaced = skip_space(main, j);
        if spaced == j || !main[spaced..].starts_with("scriptUrls") {
            continue;
        }
        j = skip_space(main, spaced + "scriptUrls".len());
        if b.get(j) != Some(&b'=') {
            continue;
        }
        j = skip_space(main, j + 1);
        if b.get(j) != Some(&b'[') {
            continue;
        }
        let Some(len) = main[j + 1..].find(']') else {
            continue;
        };
        let inner = &main[j + 1..j + 1 + len];
        let mut urls = vec![];
        let mut p = 0;
        while p < inner.len() {
            match quoted(inner, p) {
                Some((value, end)) => {
                    urls.push(value.to_string());
                    p = end;
                }
                None => p += inner[p..].chars().next().map_or(1, char::len_utf8),
            }
        }
        return urls;
    }
    vec![]
}

fn read_text(root: &Path, rel: &str) -> Result<String> {
    Ok(String::from_utf8_lossy(&stable_read(&confined(root, rel)?, BOOT_LIMIT)?).into_owned())
}

/// Which engine the standard boot files load, when exactly one of the two cores is referenced.
fn boot_engine(root: &Path) -> Option<Engine> {
    // Missing or unreadable boot evidence must leave detection ambiguous.
    let html = strip_html_comments(&read_text(root, "index.html").ok()?);
    let mut scripts = script_sources(&html);
    if scripts.iter().any(|s| s == "js/main.js") {
        let main = strip_js_comments(&read_text(root, "js/main.js").ok()?);
        scripts.extend(script_urls(&main));
    }
    let mv = scripts.iter().any(|s| s == "js/rpg_core.js");
    let mz = scripts.iter().any(|s| s == "js/rmmz_core.js");
    match (mv, mz) {
        (true, false) => Some(Engine::MV),
        (false, true) => Some(Engine::MZ),
        _ => None,
    }
}

/// Errors about the encryption key abort detection; everything else just rules a candidate out.
fn is_key_error(e: &Error) -> bool {
    e.to_string().contains("金鑰")
}

/// Look for exactly one standard MV/MZ asset root in `selected` or `selected/www`.
/// The error for a folder that is not a game (as opposed to a game with a problem).
pub const NOT_A_GAME: &str =
    "無法辨識標準 MV／MZ 遊戲；需要 data/System.json、核心腳本及 img 資料夾";

pub fn detect_game(selected: &Path) -> Result<GameInfo> {
    let base = fs::canonicalize(selected)?;
    let mut found: Vec<GameInfo> = vec![];
    for candidate in [base.clone(), base.join("www")] {
        let start = found.len();
        let attempt = (|| -> Result<()> {
            let root = fs::canonicalize(&candidate)?;
            if candidate != base && fs::symlink_metadata(&candidate)?.file_type().is_symlink() {
                return Ok(());
            }
            let system_bytes = stable_read(&confined(&root, "data/System.json")?, BOOT_LIMIT)?;
            let Ok(system) = serde_json::from_slice::<Value>(&system_bytes) else {
                return Ok(());
            };
            // `typeof x === 'object'` is also true for arrays; `null` is excluded.
            if !matches!(system, Value::Object(_) | Value::Array(_)) {
                return Ok(());
            }
            for (engine, file) in [(Engine::MV, "rpg_core.js"), (Engine::MZ, "rmmz_core.js")] {
                let one = (|| -> Result<bool> {
                    let code = read_text(&root, &format!("js/{file}"))?;
                    if !declares_engine(&code, &engine.to_string()) {
                        return Ok(false);
                    }
                    if !fs::symlink_metadata(confined(&root, "img")?)?.is_dir() {
                        return Ok(false);
                    }
                    let encryption_key =
                        if system.get("hasEncryptedImages") == Some(&Value::Bool(true)) {
                            match system.get("encryptionKey").and_then(Value::as_str) {
                                Some(key) => Some(validate_key(key)?),
                                None => bail!("標準加密金鑰無效"),
                            }
                        } else {
                            None
                        };
                    let name = match system.get("gameTitle").and_then(Value::as_str) {
                        Some(title) => title.to_string(),
                        None => base
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    };
                    found.push(GameInfo {
                        root: root.clone(),
                        engine,
                        name,
                        encryption_key,
                        system_hash: sha256_hex(&system_bytes),
                    });
                    Ok(true)
                })();
                if let Err(e) = one
                    && is_key_error(&e)
                {
                    return Err(e);
                }
            }
            if found.len() - start == 2
                && let Some(engine) = boot_engine(&root)
            {
                found.retain(|g| g.root != root || g.engine == engine);
            }
            Ok(())
        })();
        if let Err(e) = attempt
            && is_key_error(&e)
        {
            return Err(e);
        }
    }
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => bail!("{NOT_A_GAME}"),
        _ => bail!("找到多個引擎位置，請直接選擇正確的素材根目錄"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_declaration_like_the_regex() {
        assert!(declares_engine("Utils.RPGMAKER_NAME = 'MV';", "MV"));
        assert!(declares_engine("Utils.RPGMAKER_NAME=\"MZ\"", "MZ"));
        assert!(declares_engine("x; Utils.RPGMAKER_NAME =\n 'MZ\"", "MZ"));
        assert!(!declares_engine("Utils.RPGMAKER_NAME = 'MZ'", "MV"));
        assert!(!declares_engine("Utils.RPGMAKER_NAME == 'MV'", "MV"));
    }

    #[test]
    fn script_tags_like_the_regex() {
        let html = strip_html_comments(
            r#"<!-- <script src="js/rmmz_core.js"></script> -->
            <SCRIPT type="text/javascript" SRC = 'js/rpg_core.js'></script>
            <scripts src="nope.js"><script>inline</script>
            <script data-src="a.js" src="js/main.js" defer></script>"#,
        );
        assert_eq!(script_sources(&html), ["js/rpg_core.js", "js/main.js"]);
    }

    #[test]
    fn script_urls_like_the_regex() {
        let main = strip_js_comments(
            "// const scriptUrls = ['bad.js'];\n/* var scriptUrls = [\"x\"] */\nconst scriptUrls = [\"js/rmmz_core.js\", 'js/plugins.js', \"\"];",
        );
        assert_eq!(script_urls(&main), ["js/rmmz_core.js", "js/plugins.js"]);
        assert!(script_urls("myconst scriptUrls = ['a']").is_empty());
    }
}
