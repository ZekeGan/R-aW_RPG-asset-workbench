# Rust 重寫紀錄

**已完成。** 0.7.0（2026-12-11）移除 Electron，現行結構見 [程式架構](ARCHITECTURE.md)。本頁保留重寫的過程、驗證方式與刻意的行為差異。下方「結構」一節的 `←` 標示對應的原 TypeScript 檔案，這些檔案已刪除，留在 git 歷史中（commit `c301b49`）。

重寫原在 `rust-rewrite` 分支開發，2026-12-11 合併進 `main`（0.6.0-rust.9），與 Electron 版並存到驗收通過。目標是把後端改成純 Rust 程式庫 `crates/raw-core`，再以 Tauri 外殼取代 Electron，React 介面沿用。

## 結構

```
Cargo.toml                 workspace
crates/raw-core/           純 Rust，不依賴任何 UI
  sql/schema_v1.sql        資料表唯一來源，Rust 與 TypeScript 共用
  src/error.rs             Error / Result、bail!
  src/codec.rs             ← src/main/infra/codec.ts
  src/png.rs               ← src/main/infra/png.ts（validatePng）
  src/fs.rs                ← src/main/infra/fs.ts
  src/store.rs             ← src/main/infra/store.ts + schema.ts
  src/model.rs             ← src/shared/contracts.ts 的 Project／Asset／Group（serde camelCase）
  src/catalog.rs           ← catalog.ts 的查詢、編解碼、遊戲驗證與原圖讀取
  src/detect.rs            ← catalog.ts 的 detectGame／bootEngine（不執行遊戲腳本）
  src/scan.rs              ← catalog.ts 的首次掃描、確認續掃、重新連結與掃描進度
  src/versions.rs          ← src/main/core/versions.ts
  src/time.rs              與 JavaScript toISOString 相同格式的時間字串
  src/write_guard.rs       ← src/main/core/write-guard.ts（儲存故障鎖）
  src/drafts.rs            ← src/main/core/project-drafts.ts（建立專案候選）
  src/batch.rs             ← src/main/core/batch.ts（批量配對匯入）
  src/exporter.rs          ← src/main/core/exporter.ts
  src/operations.rs        ← src/main/core/operations.ts（套用、還原、中斷恢復）
  src/groups.rs            ← src/main/core/groups.ts
  src/projects.rs          ← src/main/core/projects.ts
  src/testing.rs           測試用暫存目錄與專案 fixture（只在 cargo test 編譯）
  tests/parity.rs          跨語言一致性
  tests/fixtures/parity/   共用測試圖片與 expected.tsv
src-tauri/                 Tauri 外殼（取代 src/main 與 src/preload）
  tauri.conf.json          視窗、CSP、圖示；bundle 暫時關閉
  capabilities/default.json 頁面只拿到事件與 webview 權限；對話框只從 Rust 開
  src/main.rs              ← src/main/index.ts（啟動、關閉保護）
  src/state.rs             ← src/main/services.ts 與 handlers.ts 的鎖、儲存故障檢查、對話框
  src/commands.rs          ← src/main/ipc/handlers.ts（43 個指令，一一對應）
  src/preview.rs           縮圖（image crate）與 data URL
src/tauri-bridge.ts        ← src/preload/index.ts（安裝 window.catalog 等；0.7.0 前在 src/renderer）
vite.config.mts            前端建置（0.7.0 前名為 vite.tauri.config.mts）
```

### 啟動 Tauri 版

```powershell
npm run dev
npm run build
```

`build` 產生 `target\release\RPG Asset Workbench.exe`（`--no-bundle`）；`npm run pack` 再做成 ZIP。cargo 須在 PATH 上。資料夾是 `%APPDATA%\R-aW RPG Asset Workbench`；0.8.0-beta.1 以前（含 Electron 版）的 `%APPDATA%\rpg-image-tool-poc` 在啟動時自動改名沿用；設定環境變數 `RAW_DATA_DIR` 可改用其他資料夾做測試。

## 階段

| 階段 | 內容 | 狀態 |
| --- | --- | --- |
| 1 | `codec`、`png`、`fs`、`store`／schema、跨語言一致性測試 | 完成（0.6.0-rust.1） |
| 2 | `projects`、`groups`：資料表讀寫、`serde` 結構 | 完成（0.6.0-rust.2） |
| 3 | `catalog`、`versions`、`operations`：掃描、版本、套用／還原與中斷恢復 | 完成（0.6.0-rust.3） |
| 4 | `write-guard`、`project-drafts`、`batch`、`exporter` | 完成（0.6.0-rust.4） |
| 5 | Tauri 外殼、IPC 對應 `ipc/handlers.ts`、縮圖 | 完成（0.6.0-rust.5）；打包與授權清單 0.6.0-rust.13 完成；[驗收清單](../releasing/TAURI_ACCEPTANCE.md) 使用者 2026-12-11 回報通過 |
| 6 | 移除 Electron：TS 後端、preload、Electron 打包與測試、依賴；前端整理成 `src/` | 完成（0.7.0） |

每階段都以對應的 vitest 測試為標準答案改寫成 `cargo test`，並盡量用共用 fixture 讓兩邊對答案。0.7.0 刪除 TS 程式後，那些 fixture 與答案成為固定紀錄，只由 `cargo test` 比對。

## 驗證方式

開發工具（參考 morph_media-browser）：

- `raw-detect`（`crates/raw-core/src/bin/raw-detect.rs`）：`cargo run -p raw-core --bin raw-detect -- <遊戲資料夾> [--check]`。印出引擎、素材根目錄、名稱、是否加密（不印金鑰）、各 `img/` 資料夾的圖片數；`--check` 用掃描同一個 `scan::inspect_image` 檢查每張圖。只讀，可用在真實遊戲；`tests/detect_cli.rs` 確認它不寫入任何檔案。
- `scripts/check-layers.mjs`：依 [架構](ARCHITECTURE.md) 的依賴方向檢查：`raw-core` 不依賴 tauri，`src/` 不 import Node 模組，`src/i18n/` 只 import 自己（`import type` 不受限）。
- `scripts/check-version.mjs`：package.json、lock 檔兩處、Cargo.toml、四語 README、INDEX、AGENTS、`UPDATE_<版號>.md` 與 CHANGELOG 的版號一致。
- `scripts/check-docs.mjs <檔案…>`：Markdown 相對連結指向的檔案存在。
- 上面三支腳本與 typecheck 由 `.githooks/pre-commit` 在提交前執行；`npm run check` 可手動跑 typecheck、分層與版號檢查。

```powershell
cargo test -p raw-core
```

另有三項跨語言或介面的檢查（細節見 [驗收清單](../releasing/TAURI_ACCEPTANCE.md#自動化的部分不取代手動驗收)）：

- `crates/raw-core/tests/compat.rs`：舊資料樣本 `tests/compat/<版本>/`（0.5.18 Electron 版所寫），讀出的摘要要等於 `expected.json`，且開啟不寫入。產生樣本的 TS 程式已移除；日後資料格式若改變，需要另寫 Rust 版的樣本產生器，先存一份改變前的樣本。
- `tests/rust-messages.test.ts`：Rust 程式碼裡會顯示的中文句子都必須能翻譯。
- `npm run test:tauri`（`tests/tauri-ui.mts`）：Playwright 經 CDP（`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port`）操作 debug 版視窗。依賴 `playwright-core`（使用者 2026-12-11 同意，Apache-2.0，只用於測試）。

`crates/raw-core/tests/fixtures/parity/expected.tsv` 是當時 TypeScript 實作的答案（產生它的 `tests/rust-parity.test.ts` 已於 0.7.0 刪除），`tests/parity.rs` 比對 Rust 是否給出相同答案。解碼失敗只比對類別，因為 libvips 與 `png` crate 的錯誤字句不同；其餘規則訊息逐字比對。

## 刻意的行為差異

與 TypeScript 版不同之處，全部偏向更嚴格或更安全：

- `confined` 會先把根目錄解析為實際路徑再比對；TypeScript 版假設呼叫端已傳入實際路徑。
- 相對路徑任一段含 `:` 即拒絕，避免 Windows 上 `C:x` 這類片段讓 `Path::join` 換磁碟。
- `stable_read` 以大小與修改時間判斷讀取期間是否變更；Rust 標準庫不提供 Windows 的 ChangeTime（Node 的 `ctime`）。
- `write_new` 寫入失敗時自行刪除剛建立的半成品檔案，呼叫端不必追蹤。
- 解碼失敗訊息為 `圖片解碼失敗：<原因>`；接上介面前需把 `圖片解碼失敗：` 加入 `src/shared/error-messages.ts`。
- 尚未移植縮圖產生（`decodePng` 的 `dataUrl`），留到 Tauri 階段；屆時若需要新 crate 須先取得同意。
- 服務內的 `busy` 旗標不移植：Tauri 外殼會把核心放在單一鎖後面，兩個寫入不可能交錯，改由型別系統保證。掃描同樣在鎖內進行，因此掃描期間的刪除／儲存會等掃描結束；只有進度與取消（`ScanControl`）可在鎖外存取。
- 專案狀態與引擎改為列舉；資料庫出現未知值時讀取即失敗，而不是當字串繼續流動。
- `Projects::cover` 回傳封面來源（自訂圖片位元組，或代表素材的 ID），縮圖由外殼產生；`save` 的封面參數改為 `CoverChange::Keep／Reset／Set`，取代 `undefined／null／Buffer`。
- 名稱長度與去空白依 JavaScript 規則（UTF-16 長度、`trim` 含 U+FEFF），與介面一致。
- 第 2 階段的群組／專案測試以 SQL 直接建立專案與素材列；第 3 階段起的測試與 TypeScript 相同，以真實遊戲資料夾掃描建立。
- 遊戲辨識不用正規表示式 crate，以小型掃描函式重現 TypeScript 的三個正規表示式（含 `[^>]*` 貪婪比對取最後一個 `src`）。
- 專案根目錄存成一般路徑（`C:\Game`），去掉 `canonicalize` 的 `\\?\` 前綴，與 Node `realpath` 的結果相同。
- 掃描進度與取消改用 `ScanControl`（原子變數），外殼可在掃描進行時從其他執行緒讀取進度與要求取消；`running` 由 RAII guard 在任何結束路徑重設。
- `preview` 改為 `catalog::original`，回傳驗證過的 PNG 位元組與圖片資訊，縮圖留給外殼。
- 操作紀錄的 `items` JSON 欄位名稱與順序和 TypeScript 相同，任一實作開始的操作都可由另一實作恢復。
- 儲存故障判斷改用 `io::ErrorKind`（StorageFull、PermissionDenied、ReadOnlyFilesystem 等）與 SQLite 錯誤碼，不比對 Node 錯誤碼字串，Windows 錯誤號也適用；`WriteGuard::guarded` 包住寫入並自動記錄。
- 批量配對比對路徑時不做 Unicode NFC 正規化（TypeScript 有），避免新增依賴；Windows 檔名實務上已是 NFC。資料夾內依檔名排序，結果順序固定。
- 批量的大圖同意改為同步回呼 `Box<dyn Fn(&[u8], &str) -> bool>`；`preview` 回傳圖片資訊，完整預覽改為 `bytes` 回傳位元組，data URL 由外殼產生。逐檔錯誤訊息不帶 `Error: ` 前綴。
- 中斷測試由測試執行檔以環境變數重新啟動自己，在指定檢查點 `process::exit(77)`，對應 TypeScript 的 crash-worker。

## 依賴（使用者 2026-12-11 同意）

`rusqlite`（bundled SQLite）、`png`、`sha2`、`thiserror`、`uuid`、`serde`，第 3 階段再加 `serde_json`（讀 `System.json`、操作紀錄），皆為 MIT 或 Apache-2.0。不使用 libvips，因此沒有 LGPL 義務。

第 5 階段（使用者 2026-12-11 同意）：`tauri`、`tauri-build`、`tauri-plugin-dialog`、`image`（只開 PNG）、npm 的 `@tauri-apps/api` 與 `@tauri-apps/cli`。Tauri 的間接依賴很多，發行前須產生並核對完整的第三方授權清單。

### 外殼的刻意差異

- 寫入指令以 `try_lock` 取代 `taskBusy`：核心被占用時立即回「另有操作正在執行」；讀取指令改為等待。掃描進度與取消不經過鎖。
- 錯誤由 Rust 回傳原文，前端 bridge 以 `t()` 翻譯；對話框文字由前端在 `setLocale` 時翻好送到 Rust，Rust 不另存訊息表。
- 參數型別由 serde 檢查，型別錯誤時回 Tauri 的英文錯誤，而不是「參數無效」。
- 拖放：Tauri 給的是原生路徑而不是 DOM 事件；bridge 在游標下的元素重新發出 dragenter／dragover／drop，帶上記住路徑的佔位 `File`，元件不必修改。
- 縮圖已在框內的圖片直接用原檔，不重新編碼；超過時以 Lanczos3 縮到 1200×800 內。
- debug 版設定 `RAW_TEST_DIALOGS` 時，原生對話框改讀腳本檔的答案（`scripted.rs`，`#[cfg(debug_assertions)]`）；release 版編譯成永遠回 `None` 的空函式。
- 單一執行個體：Electron 用 `requestSingleInstanceLock` 並把焦點交給已開的視窗；Tauri 版（0.6.0-rust.13）改鎖資料夾裡的 `instance.lock`（標準函式庫的檔案鎖，不加依賴），第二個程序顯示四語提示後結束，不會把焦點移過去。鎖的是資料夾而不是程式，所以測試用 `RAW_DATA_DIR` 的程序不受正式程序影響；程序結束（含當掉）系統就釋放。
- 尚未移植 Electron 的導覽封鎖與權限拒絕（Tauri 預設不開放導覽到外部，CSP 限制來源）。
