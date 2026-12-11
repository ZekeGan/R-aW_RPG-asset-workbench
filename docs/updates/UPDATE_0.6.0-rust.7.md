# 0.6.0-rust.7 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

參考 morph_media-browser 的做法，補上 Tauri 取代 Electron 前需要的三項自動檢查。

## 測試

- **舊資料相容樣本**：新增 `tests/compat/0.5.18/`，是用 TS（Electron）程式建立的資料。內容有兩個專案：MZ 未加密、MV 加密，含已套用的操作、待套用版本、群組、自訂封面和一張壞圖。`tests/compat.test.ts` 與 `crates/raw-core/tests/compat.rs` 確認兩邊讀出相同摘要（`expected.json`），而且開啟不改寫任何檔案。新樣本用 `$env:UPDATE_COMPAT='<版本>'` 建立。
- **Rust 訊息翻譯檢查**：`tests/rust-messages.test.ts` 抽出 Rust 核心與外殼所有會顯示的中文句子，確認在英文介面不會殘留中文。
- **Tauri 介面測試**：`npm run test:tauri`（`tests/tauri-ui.mts`）。Playwright 經 CDP 操作 debug 版視窗，在暫存資料夾裡建立假 MZ 遊戲的專案、上傳替換圖、套用到遊戲，並確認遊戲檔被換掉。

## 程式

- 翻譯：補上 5 句 Rust 才有的錯誤訊息（素材路徑不一致的完整句、圖片解碼失敗、操作紀錄損壞、未知的專案狀態、未知的引擎）。
- 前綴翻譯：以「。」結尾的句子也可以當前綴，後面接的若也是已知訊息，一併翻譯（例如「儲存故障：請先重試儲存檢查。」加上原因）。
- 佔位值：佔位值本身是介面用語（例如「無」）時也翻譯，路徑等使用者資料不受影響。
- Tauri：新增 `src-tauri/src/scripted.rs`。只在 debug 版、設定 `RAW_TEST_DIALOGS` 時，原生對話框改讀腳本檔的答案並記錄到 `.log`；release 版沒有這段程式。

## 依賴（使用者 2026-12-11 同意）

- `playwright-core` 1.66.0（devDependency，Apache-2.0，只用於測試）。

## 文件

- 驗收清單第 0 節：執行檔已存在就不必重建；加上 cargo 不在 PATH 時的處理方式。新增「自動化的部分」一節。
- Rust 重寫文件：補上三項檢查、`playwright-core` 依賴與 debug 對話框腳本的說明。

## 驗證

- `npx tsc --noEmit` 通過；`npx vitest run`：10 個檔、96 項通過。
- `cargo clippy --workspace --all-targets` 無警告；`cargo clippy -p raw-app --release` 無警告。
- `cargo test --workspace` 全部通過（core 74、app 2、compat 1、parity 1）。
- `npm run build`（Electron）通過。
- `npx tauri build --debug --no-bundle` 後執行 `npm run test:tauri`：PASS（本機 Windows 11）。測後沒有殘留程序或暫存資料夾。
- 未測：真實遊戲、對話框外觀與翻譯（腳本模式不顯示對話框），以及驗收清單其餘手動項目。

## 開發回顧

- 測試要找介面文字時，一開始就用完整字串精確比對，可以避免兩次因找到多個元素而失敗。
- 這台機器上的 `python` 是 Windows Store 的佔位程式，不能用來改檔；改用 Edit 工具或 sed。
