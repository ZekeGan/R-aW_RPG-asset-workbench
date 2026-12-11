//! Cross-language parity: the Rust port must give exactly the answers the former TypeScript
//! implementation recorded in `fixtures/parity/expected.tsv`. The fixtures and answers are fixed
//! records; the TypeScript code that produced them was removed in 0.7.0.
//!
//! Integration tests live outside `src/` and only see the crate's public API, the same way
//! the Tauri shell does.

use raw_core::{Error, codec, fs::sha256_hex, png};
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/parity")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Same classification as the TypeScript side: rule messages verbatim, decoder errors as a
/// category because libvips and the `png` crate word them differently.
fn outcome(e: Error) -> String {
    match e.to_string() {
        m if m.starts_with("圖片解碼失敗：") => "err\tdecode".to_string(),
        m => format!("err\t{m}"),
    }
}

#[test]
fn rust_matches_typescript_fixtures() {
    let expected = String::from_utf8(fixture("expected.tsv")).unwrap();
    let mut checked = 0;
    for line in expected.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let actual = match f[0] {
            "validate" => {
                let large = f[3] == "1";
                let result = match png::validate_png(&fixture(f[1]), f[2], large) {
                    Ok(i) => format!(
                        "ok\t{}\t{}\t{}\t{}",
                        i.width, i.height, i.has_alpha as u8, i.sha256
                    ),
                    Err(e) => outcome(e),
                };
                format!("validate\t{}\t{}\t{}\t{result}", f[1], f[2], f[3])
            }
            "encode" => {
                let png = fixture(f[1]);
                let game = codec::encode_game(&png, f[2], Some(f[3])).unwrap();
                let back = codec::decode_game(&game, f[2], Some(f[3])).unwrap();
                assert_eq!(&*back, &png[..], "round trip {}", f[2]);
                format!(
                    "encode\t{}\t{}\t{}\t{}",
                    f[1],
                    f[2],
                    f[3],
                    sha256_hex(&game)
                )
            }
            other => panic!("unknown fixture kind {other}"),
        };
        assert_eq!(actual, line);
        checked += 1;
    }
    assert_eq!(checked, 19, "fixture count changed; regenerate both sides");
}
