//! `raw-detect` must report a game correctly, never print the encryption key, and leave every
//! file of the game exactly as it was.

use raw_core::{codec, fs::sha256_hex};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const KEY: &str = "0123456789abcdef0123456789abcdef";

fn fixture(name: &str) -> Vec<u8> {
    fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/parity")
            .join(name),
    )
    .unwrap()
}

fn digest(dir: &Path, out: &mut BTreeMap<PathBuf, String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            digest(&path, out);
        } else {
            out.insert(path.clone(), sha256_hex(&fs::read(&path).unwrap()));
        }
    }
}

#[test]
fn reports_an_encrypted_mv_game_without_writing() {
    let base = std::env::temp_dir().join(format!("raw-detect-{}", uuid::Uuid::new_v4()));
    let game = base.join("www");
    for dir in ["js", "data", "img/pictures", "img/faces"] {
        fs::create_dir_all(game.join(dir)).unwrap();
    }
    fs::write(game.join("js/rpg_core.js"), "Utils.RPGMAKER_NAME = 'MV';").unwrap();
    fs::write(
        game.join("data/System.json"),
        format!(r#"{{"gameTitle":"偵測測試","hasEncryptedImages":true,"encryptionKey":"{KEY}"}}"#),
    )
    .unwrap();
    let gray = fixture("gray.png");
    let good = codec::encode_game(&gray, "img/pictures/a.rpgmvp", Some(KEY)).unwrap();
    fs::write(game.join("img/pictures/a.rpgmvp"), &good).unwrap();
    // A valid image cut short: it decrypts, but the PNG is incomplete.
    let bad = codec::encode_game(&gray, "img/faces/b.rpgmvp", Some(KEY)).unwrap();
    let bad = &bad[..bad.len() - 20];
    fs::write(game.join("img/faces/b.rpgmvp"), bad).unwrap();
    let mut before = BTreeMap::new();
    digest(&base, &mut before);

    // The parent folder is given: detection must find `www` on its own.
    let output = Command::new(env!("CARGO_BIN_EXE_raw-detect"))
        .arg(&base)
        .arg("--check")
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    let mut after = BTreeMap::new();
    digest(&base, &mut after);
    let _ = fs::remove_dir_all(&base);

    assert!(output.status.success(), "{text}");
    for expected in [
        "引擎：MV",
        "名稱：偵測測試",
        "圖片加密：是",
        "圖片：2 張",
        "img/faces：1",
        "img/pictures：1",
        "✗ img/faces/b.rpgmvp",
        "檢查：1 張可用，1 張有問題",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in:\n{text}");
    }
    assert!(!text.contains(KEY), "the key must not be printed:\n{text}");
    assert_eq!(after, before, "raw-detect must not write");
}

#[test]
fn rejects_a_folder_that_is_not_a_game() {
    let base = std::env::temp_dir().join(format!("raw-detect-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&base).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_raw-detect"))
        .arg(&base)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&base);
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("不是可辨識的")
    );
}
