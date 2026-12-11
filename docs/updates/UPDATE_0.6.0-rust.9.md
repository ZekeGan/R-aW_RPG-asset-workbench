# 0.6.0-rust.9 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

把 main 的 0.5.18（專案改名）與 0.5.19（文件分類整理）合併進 rust-rewrite（經 `docs-reorg` 分支，main 尚未快轉），並把本分支專有的文件搬進新目錄。

## 合併

- 衝突處理原則：版號沿用本分支，路徑改用新目錄。
- package-lock 的 license 保留本分支的 `SEE LICENSE IN LICENSE`（main 的 lock 仍是舊的 `MIT`）。
- `src/main/index.ts` 的註解合併兩邊：main 修正的套件名稱大小寫，加上本分支「Tauri 共用同一資料夾」的說明。
- CHANGELOG：本分支 8 行 rust 版本在前，接著 main 的完整清單（含 0.5.19、0.5.18），連結都指向 `updates/`。
- 舊的 `docs/development/INDEX.md` 刪除。本分支在它開頭加的版號與 Rust 文件連結，移到新入口 `docs/README.md`。

## 文件搬移

- `RUST_REWRITE.md` → `docs/architecture/`。
- `TAURI_ACCEPTANCE.md` → `docs/releasing/`。
- git 自動判斷這兩份應放進 `history/`，但它們是現行文件，所以改放在上面兩處。
- `UPDATE_0.6.0-rust.1`～`rust.8` → `docs/updates/`。
- 這些檔案的相對連結依新位置重新計算。

## 腳本

- `scripts/check-version.mjs`：文件索引改為 `docs/README.md`，更新紀錄改為 `docs/updates/UPDATE_<版號>.md`。
- `scripts/check-layers.mjs`：架構文件路徑改為 `docs/architecture/ARCHITECTURE.md`。
- `scripts/prepare-release.cjs` 與 `tests/electron-smoke.cjs` 的新路徑隨 main 合併進來。

## 驗證

- `node scripts/check-version.mjs`、`node scripts/check-layers.mjs` 通過；全 repo 56 份 Markdown（不含原封保留的交接包與原規格）的相對連結全部有效。
- `npx tsc --noEmit` 通過；`npx vitest run`：10 個檔、96 項通過。
- `cargo test --workspace` 全部通過；`npm run build`（Electron）通過。
- 合併對程式只改了一行註解和兩支腳本的路徑，沒有重跑 `npm run test:tauri`。
- 這次提交由使用者啟用的 pre-commit hook 檢查。

## 開發回顧

- 解衝突用腳本、套同一套規則，並在殘留衝突標記時拒絕寫入。第一次就是這個檢查擋下了 CRLF 造成的誤判。
- 連結重寫只對本分支專有的文件執行。main 那邊已改好的文件若再套一次，連結會被改壞。
