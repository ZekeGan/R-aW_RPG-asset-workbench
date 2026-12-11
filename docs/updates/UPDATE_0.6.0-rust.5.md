# 0.6.0-rust.5 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

## Rust 重寫第五階段：Tauri 外殼

- 新增 `src-tauri`：43 個指令一一對應 Electron 的 IPC 通道，寫入沿用「一次一個、儲存故障時拒絕並記錄」的規則；掃描進度與取消在掃描進行中仍可使用。
- 資料夾、PNG、大圖確認、匯出同名檔、關閉保護（掃描中先取消、操作中不關、儲存故障時重試或放棄）等對話框改由 Rust 開啟，文字依介面語言翻譯。
- 縮圖改用 `image` crate 產生；完整預覽沿用原檔。
- 前端新增 `tauri-bridge.ts`，在 Tauri 內提供與 preload 相同的 `window.catalog`／`versions`／`operations`／`manager`，React 元件未修改；拖放由原生路徑轉成元件既有的 drop 事件。
- 核心：批量匯入的大圖確認回呼改為可跨執行緒並能回傳「已取消大圖處理」，與 TypeScript 相同。
- 新增 npm scripts：`tauri:ui`、`tauri:ui:build`、`tauri:dev`、`tauri:build`；新增依賴見 [Rust 重寫](../architecture/RUST_REWRITE.md)。

## 專案改名

- 專案改名為 R-aW_RPG-asset-workbench：`package.json` 名稱、說明與 `appId`、發行 ZIP 檔名（`R-aW_RPG-asset-workbench-<版號>-win-x64.zip`）、Tauri 識別碼一併更新。顯示名稱與 EXE 名稱仍為「RPG Asset Workbench」。
- 為了不讓舊資料失聯，Electron 與 Tauri 都固定使用原資料夾 `%APPDATA%\rpg-image-tool-poc`。
- `spec-v1.0.0` 已移到 `docs/spec-v1.0.0`，更新 `.prettierignore` 與開發索引的連結；歷史文件中的舊路徑不改。

## 驗證

- `cargo test --workspace`：核心 74 項、外殼 2 項（base64、縮圖尺寸）與 1 項跨語言一致性測試通過；`cargo clippy --workspace --all-targets` 無警告。
- `npx tsc --noEmit` 通過；`npx vitest run` 8 檔 92 項通過；`npm run build`（Electron）通過。
- `npx tauri build --no-bundle` 成功產生 `RPG Asset Workbench.exe`。以 `RAW_DATA_DIR` 指向暫存資料夾啟動：視窗標題正確、WebView2 子行程存在、資料庫建立成功。
- **未驗證**：Tauri 版介面畫面與實際操作（掃描、匯入、套用、拖放、對話框）未做手動或自動驗收；Electron 驗收未重跑（此 worktree 的 node_modules 以 `--ignore-scripts` 安裝，未下載 Electron 執行檔）；未以真實遊戲測試。

## 開發回顧

- worktree 的 `node_modules` 狀態要先確認再裝套件；這次以為是連結，實際是獨立資料夾。
- Git Bash 中 `$USERPROFILE` 是 Windows 路徑，放進 PATH 會失效，要用 `/c/Users/...`。
