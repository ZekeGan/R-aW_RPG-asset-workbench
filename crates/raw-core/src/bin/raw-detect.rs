//! Read-only game check: `raw-detect <game folder> [--check]`.
//!
//! Prints what R-aW would detect (engine, asset root, title, encryption) and how many images each
//! `img/` folder holds. `--check` also reads every image and lists the ones a scan would mark as
//! unusable. Nothing is written: no project, no database, no file in the game. This makes it safe
//! to try on real games, which the project rules otherwise keep out of tests.
//! Adapted from morph_media-browser's `pnpm detect`.

use raw_core::{detect, fs::list_game_images_with, scan::inspect_image};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let check = args.iter().any(|a| a == "--check");
    let Some(folder) = args.iter().find(|a| !a.starts_with("--")) else {
        eprintln!("用法：raw-detect <遊戲資料夾> [--check]");
        return ExitCode::from(2);
    };
    let game = match detect::detect_game(&PathBuf::from(folder)) {
        Ok(game) => game,
        Err(e) => {
            println!("不是可辨識的 RPG Maker MV／MZ 遊戲：{e}");
            return ExitCode::FAILURE;
        }
    };
    println!("引擎：{:?}", game.engine);
    println!("名稱：{}", game.name);
    println!("素材根目錄：{}", game.root_string());
    // The key itself is never printed.
    println!(
        "圖片加密：{}",
        if game.encryption_key.is_some() {
            "是"
        } else {
            "否"
        }
    );

    let mut links = Vec::new();
    let images = match list_game_images_with(&game.root, |path| {
        links.push(path.to_string());
        Ok(())
    }) {
        Ok(images) => images,
        Err(e) => {
            println!("無法列出 img/：{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
    for path in &images {
        *folders
            .entry(path.rsplit_once('/').map_or("", |(dir, _)| dir))
            .or_default() += 1;
    }
    println!("圖片：{} 張", images.len());
    for (dir, count) in &folders {
        println!("  {dir}：{count}");
    }
    if !links.is_empty() {
        println!("連結（掃描會拒絕整個來源）：{}", links.len());
        for path in &links {
            println!("  {path}");
        }
    }

    if check {
        let mut problems = 0;
        for path in &images {
            let result = std::fs::read(game.root.join(path))
                .map_err(raw_core::Error::from)
                .and_then(|bytes| {
                    inspect_image(path, game.engine, game.encryption_key.as_deref(), &bytes)
                });
            if let Err(e) = result {
                problems += 1;
                println!("  ✗ {path}：{e}");
            }
        }
        println!(
            "檢查：{} 張可用，{problems} 張有問題",
            images.len() - problems
        );
    }
    ExitCode::SUCCESS
}
