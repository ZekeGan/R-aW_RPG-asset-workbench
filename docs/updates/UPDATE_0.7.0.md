# 0.7.0 更新紀錄

日期：2026-12-11

移除 Electron 的第 3 階段。使用者回報 0.6.0-rust.13 打包版的 [Tauri 驗收清單](../releasing/TAURI_ACCEPTANCE.md) 已通過後指示執行。這是摘要回報，清單的結果欄沒有逐項補填。從這版起只剩 Tauri 版，版號結束 `0.6.0-rust.N` 的編號。

使用者看到的功能不變。資料夾仍是 `%APPDATA%\rpg-image-tool-poc`，Electron 版建立的專案會直接沿用。

## 刪除

- **Electron 程式**：`src/main`（TS 後端：core、infra、ipc）、`src/preload`、`electron.vite.config.ts`。
- **打包與工具**：`scripts/prepare-release.cjs`、`scripts/make-release.ps1`，以及 package.json 的 electron-builder 設定。另刪除 `scripts/build-icon.cjs`（依賴 sharp）；要重做圖示時可改用 `npx tauri icon`。
- **測試**：
  - 5 個 `tests/electron-*.cjs`、`tests/fixtures/crash-worker.ts`；
  - TS 後端測試：catalog、core、encryption、large-images、manager、versions、upload。Rust 都有對應的測試。
  - `tests/rust-parity.test.ts`、`tests/compat.test.ts`、`tests/support/compat-sample.ts`。這三個是用 TS 程式產生並比對標準答案的工具。
- **npm 依賴**：electron、electron-builder、electron-vite、better-sqlite3、sharp、@types/better-sqlite3。現在 package.json 沒有任何執行期依賴，只剩建置與測試工具。

## 保留下來的固定紀錄

- `crates/raw-core/tests/fixtures/parity/`（含 `expected.tsv`）與 `tests/compat/0.5.18/`（含 `expected.json`）是 TS 版留下的答案。`cargo test` 繼續拿 Rust 和它們比對。
- 產生這些答案的 TS 程式已刪除，所以答案不能再重新產生。日後資料格式若改變，需要另寫 Rust 版的樣本產生器。
- Rust 模組註解中「Port of `src/main/...`」寫的是原始檔名，已在 `raw-core/src/lib.rs` 統一說明。原始檔留在 git 歷史中（commit `0de8b74`）。

## 結構

| 原位置 | 新位置 |
| --- | --- |
| `src/renderer/*` | `src/*` |
| `src/shared/i18n.ts` | `src/i18n/index.ts` |
| `src/shared/messages.ts`、`error-messages.ts`、`simplified-characters.json` | `src/i18n/` |
| `src/shared/contracts.ts` | `src/contracts.ts` |
| `vite.tauri.config.mts` | `vite.config.mts`（輸出到 `out/`） |
| `scripts/pack-tauri.mjs` | `scripts/pack.mjs` |

- 搬移都用 `git mv`，保留檔案歷史。
- `src.tsx` 改為直接載入 bridge，不再判斷是否在 Tauri 內。
- ZIP 檔名不再帶 `tauri`：`R-aW_RPG-asset-workbench-<版號>-win-x64.zip`。

## npm 指令

| 指令 | 作用 |
| --- | --- |
| `npm run dev` | Tauri 開發模式（原 `tauri:dev`） |
| `npm run build` | release 版 EXE（原 `tauri:build`） |
| `npm run build:debug` | debug 版 EXE，供 `test:tauri` |
| `npm run pack` | 建置並做成 ZIP 與 SHA-256（原 `pack:tauri`） |
| `npm run ui`、`ui:build` | 只啟動／建置前端（Tauri 內部使用） |

`native:*`、`pack:win`、`pack:zip`、`tauri:*` 已移除。不必再在 Node 和 Electron 之間切換原生模組 ABI。

## 檢查與文件

- **`scripts/check-layers.mjs` 改寫成新的分層規則**：
  - `raw-core` 不依賴 tauri、不使用外殼；
  - `src/` 不 import Node 模組；
  - `src/i18n/` 只 import 自己。

  這次刻意在 `src/i18n` 加了一行反向 import，確認會被擋下，測完已還原。
- `tests/i18n.test.ts` 改成掃描 `src/` 內所有 `.ts`／`.tsx`。原本只掃 `.tsx`，加上 Electron 的 IPC 檔；現在也涵蓋 `tauri-bridge.ts`。
- **[程式架構](../architecture/ARCHITECTURE.md)**：改寫成 Tauri 結構。
- **[Rust 重寫](../architecture/RUST_REWRITE.md)**：改為完成紀錄，新增第 6 階段。
- **[發行準備](../releasing/RELEASE_PREPARATION.md)**：改寫成 Tauri 版的現況與待辦；舊內容保存在 [歷史存檔](../history/RELEASE_PREPARATION_ELECTRON.md)。
- **其他**：
  - AGENTS 的狀態與驗證規則、文件索引的開發流程同步更新。
  - TEST_REPORT 頂端註明它是 Electron 時期的紀錄。
  - 驗收清單與手動清單改用新指令名稱。
- `INTEGRATION_MANIFEST.json` 與原始交接包依規則不改，裡面的舊路徑是當時的紀錄。

## 本次驗證

- `npm run typecheck`、`check-layers`：通過。
- vitest：3 個檔案、9 個測試通過（i18n、preview-cache、rust-messages）。
- `cargo clippy --workspace --all-targets`：無警告。
- `cargo test --workspace`：全部通過，其中 raw-core 80 個、raw-app 4 個；compat、parity、detect_cli 整合測試照常通過。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- `npm run pack`：release 建置後產出 `release/R-aW_RPG-asset-workbench-0.7.0-win-x64.zip`（約 6.4 MB，247 個 crate、4 個 npm 套件），SHA-256 `5fcf3a9b65e70df50e62cbe369853130de15fbc146954b8ef153f0ca059776f0`。第一次執行時，因為 UPDATE 檔還沒寫好而失敗，補上後重跑成功。
- 打包版 EXE 用暫存資料夾啟動：主視窗正常出現，資料庫建立成功（只確認能啟動，沒有做其他操作）。

未測：乾淨 Windows、真實遊戲。這次沒有改動功能，所以沒有重做手動驗收。
