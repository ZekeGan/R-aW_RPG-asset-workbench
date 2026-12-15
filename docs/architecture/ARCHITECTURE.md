# 程式架構（現行）

本頁說明 0.7.0 起的程式結構：只有 Tauri 版，沒有 Electron。0.5.x 的 Electron 架構保存在 git 歷史中，可在 0.6.0-rust.13（commit `0de8b74`）的本檔找到。重寫的過程與刻意的行為差異見 [Rust 重寫](RUST_REWRITE.md)。

## 分層

```
src/                    React 介面（在 WebView2 中執行）
  main.tsx index.html   進入點：bridge 接受語言後才繪製
  app/                  外殼：Workbench.tsx（標題列、三個頁面之一、底部托盤；頁面共用的狀態）、TitleBar.tsx、
                        useStorageHealth.ts（儲存狀態輪詢）、useTrayMessage.ts（托盤訊息）
  app/workspace/        開啟中的專案：useWorkspace.ts（資料、篩選、對話框與操作）、useGameAvailability.ts（遊戲位置輪詢）、
                        WorkspaceToolbar／WorkspaceView／WorkspaceTray／WorkspaceDialogs.tsx（標題列中段、主畫面、托盤右側、對話框）
  features/projects/    專案：ProjectList.tsx（首頁）、CreateProjectPage.tsx、useProjects.ts、ProjectDialogs.tsx、ProjectDrop.tsx、
                        RescanDialog.tsx
  features/browse/      瀏覽：AssetList.tsx、useAssetFilter.ts、Sidebar.tsx、Inspector.tsx、Thumbnail.tsx、ExportDialog.tsx、
                        GroupDialog.tsx
  features/import/      匯入：BatchPanel.tsx（批量）、UploadDialog.tsx（單張）
  features/apply/       套用：ApplySheet.tsx
  shared/               共用：tauri-bridge.ts（匯出 `api`：api.catalog／versions／operations／manager／shell → Tauri 指令；翻譯錯誤；拖放轉譯）、
                        contracts.ts（前端與 Rust 之間的資料型別，Rust 以 serde 對應）、ui.tsx、LocaleSelect.tsx、preview-cache.ts（縮圖快取）、
                        ScanMeter.tsx（掃描進度與輪詢）、usePersistentState.ts（記在 localStorage 的設定）、useWindowWidth.ts
  styles/               global.css（變數、捲軸、基本元素）、common.module.css（跨功能共用：按鈕、卡片、對話框、
                        清單等 `.app` 底下的樣式）、layout.module.css（工作臺外框、比對面板、分段按鈕等跨元件的版面）；
                        只屬於一個元件的樣式放在元件旁的同名 `*.module.css`
  i18n/                 四語翻譯：index.ts（t、語言）、messages.ts、error-messages.ts
src-tauri/              Tauri 外殼（raw-app）
  src/main.rs           視窗、單一執行個體、關閉守門
  src/data_folder.rs    資料夾位置與鎖、舊資料夾改名、清理 Electron 快取
  src/state.rs          Core 與鎖、原生對話框、寫入／讀取的執行方式
  src/commands.rs       每個 bridge 呼叫一個指令
  src/preview.rs        縮圖與完整預覽、平行數上限
  src/scripted.rs       debug 版限定：自動測試用的對話框腳本
crates/raw-core/        核心程式庫，不依賴任何 UI
  codec png upload fs store time      基礎：加密容器、PNG 檢查、JPG／WebP 轉換、安全檔案操作、SQLite
  detect scan catalog projects groups 遊戲辨識、掃描、專案與群組
  versions operations                 版本、套用／還原到遊戲與中斷恢復
  batch exporter drafts write_guard   批量匯入、匯出、建立候選、儲存故障鎖
  bin/raw-detect.rs                   唯讀辨識工具（真實遊戲檢查用）
```

依賴方向只能往下：`src → src-tauri → crates/raw-core`。`scripts/check-layers.mjs` 在提交前檢查以下幾點：
- `raw-core` 沒有依賴 tauri，也沒有使用外殼；
- `src/` 沒有引入 Node 模組；
- `src/i18n/` 只引入自己。

## 規則

- **資料表只在 `crates/raw-core/sql/schema_v1.sql` 定義。** 要變更結構時，追加遷移並提高 `store.rs` 的 `SCHEMA_VERSION`，不可改寫已發行的語句。`user_version` 1 是 0.5.x 起的結構，Electron 版寫的資料庫可以直接開啟；比目前更新的資料庫會被拒絕開啟。
- **檔案寫入走 `raw-core` 的 `fs`。** 新檔一律用 `write_new`（獨佔建立並 sync）；需要讀回驗證時用 `write_new_verified`。路徑一律經過 `confined`。
- **錯誤以繁中原文回傳。** `src/shared/tauri-bridge.ts` 用 `t()` 翻譯；新訊息要加進 `src/i18n/error-messages.ts`。`tests/rust-messages.test.ts` 會檢查 Rust 裡每句中文都有翻譯。
- **寫入指令用 `try_lock`**，核心被占用時立即回「另有操作正在執行」；讀取指令則會等待。讀檔、解碼這類慢的工作盡量放在鎖外。
- **一個資料夾只允許一個程序。** `instance.lock` 由系統檔案鎖保護，程序結束時（包括當掉）系統會自動釋放。
- **專案永久刪除只有 `Projects::remove` 一條路徑。** `deletion_jobs` 資料表為了相容舊資料庫保留在 schema 中，但已經沒有程式讀寫。

## 測試

| 指令 | 內容 |
| --- | --- |
| `cargo test --workspace` | 核心單元與整合測試；`tests/compat` 舊資料樣本、`fixtures/parity` 跨語言對照答案（兩者都是 Electron 版留下的固定紀錄） |
| `npm test` | 翻譯完整性、Rust 訊息翻譯、縮圖快取 |
| `npm run build:debug` 後 `npm run test:tauri` | 在真正的 Tauri 視窗跑主流程（Playwright 透過 CDP 連線） |
| `npm run check` | 型別、分層、版號一致 |
