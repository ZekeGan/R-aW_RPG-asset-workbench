# 0.6.0-rust.13 更新紀錄

日期：2026-12-11

移除 Electron 的第 1 階段：補齊 Tauri 版發行前缺的三件事。Electron 版仍保留，要等 Tauri 打包版驗收通過後，才在第 3 階段一次移除。

## 單一執行個體

- 啟動時鎖住資料夾裡的 `instance.lock`，用標準函式庫的 `File::try_lock`，沒有新增依賴。
  - 一開始評估的 `tauri-plugin-single-instance` 以程式識別碼上鎖，會讓自動測試（用 `RAW_DATA_DIR` 指向另一個資料夾）在使用者開著程式時無法執行。真正要保護的是資料夾，所以改鎖資料夾。
- 拿不到鎖時，第二個程序顯示四語提示「R-aW 已在執行，請使用已開啟的視窗」，按確定後結束，不碰資料夾。
  - 啟動時前端還沒送語言設定，所以提示同時寫四種語言。`tests/rust-messages.test.ts` 把這句列為不需翻譯。
- 主視窗改成啟動時隱藏（`tauri.conf.json` 的 `visible: false`），拿到鎖後才顯示，避免第二個程序閃出空白視窗。
- 和 Electron 版的差異：不會把焦點交給已開的視窗。Electron 與 Tauri 兩版彼此不互鎖，所以不要同時開啟。

## 打包：`npm run pack:tauri`

- 先執行 `tauri:build`，再由 `scripts/pack-tauri.mjs` 產出 `release/R-aW_RPG-asset-workbench-<版號>-tauri-win-x64.zip`，以及同名的 `.sha256`。
- ZIP 為免安裝格式，內容：
  - `RPG Asset Workbench.exe`；
  - `Documentation/`：四語 README（已移除開發文件連結）、LICENSE、當版 UPDATE、圖示、THIRD_PARTY_NOTICES.md、`third-party/`。
- 檔名帶 `tauri`，以免和 Electron 版的 ZIP 混淆。

## 第三方授權清單

- **Rust crate**：用 `cargo metadata --filter-platform x86_64-pc-windows-msvc` 解析，從 `raw-app` 沿一般依賴走到的全部套件，就是實際編進 EXE 的部分。建置腳本與測試用依賴不會出貨，所以不列入。
- **npm 套件**：打包進畫面的 react、react-dom、scheduler、@tauri-apps/api。
- **授權檔**：複製每個套件發布時附的授權檔。
  - 5 個套件沒有附授權檔：alloc-stdlib、selectors、3 個 webview2-com。清單照實列出，並指向 SPDX 標準授權全文，不自行補造。
  - 5 個 MPL-2.0 套件：cssparser、cssparser-macros、dtoa-short、option-ext、selectors。都未經修改使用，清單附上 crates.io 原始碼連結。
- 本次成品共 247 個 crate、4 個 npm 套件。
  - 授權類型以 MIT／Apache-2.0 為主，另有 Unicode-3.0、Zlib、BSD、MPL-2.0 等。
  - **沒有 GPL／LGPL**。Electron 版因 sharp 內含 libvips，有 LGPL 義務待核對；Tauri 版沒有這個問題。

## 本次驗證

- `cargo clippy --workspace --all-targets`：無警告。
- `cargo test -p raw-app`：4 個通過，新增資料夾鎖測試，驗證第二個持有者被拒、釋放後可再取得。
- vitest：12 個檔案、104 個測試通過。
- `npm run pack:tauri`：成功，ZIP 約 6.4 MB。
  - 第一次執行失敗：有些 crate 的檔案時間是 1970 年，ZIP 無法存 1980 年以前的時間。另外 PowerShell 發生錯誤時沒有回報失敗。
  - 已修正：壓縮前把所有檔案時間設為打包當下，並讓 PowerShell 一出錯就中止。
- 打包版 EXE 的單一執行個體實測，使用暫存資料夾，不碰正式資料：
  - 第一個程序正常開啟主視窗；
  - 第二個程序只顯示標題為「R-aW」的提示，沒有主視窗；
  - 強制結束第一個程序後，第三個程序正常開啟。
- Tauri debug 建置後 `npm run test:tauri`：PASS（啟動時隱藏、拿到鎖後才顯示的流程正常）。

未測：
- 按下提示的「確定」後，第二個程序是否自行結束（無法代為點擊）；
- 乾淨 Windows；
- 真實遊戲。

這些已列入 [TAURI_ACCEPTANCE](../releasing/TAURI_ACCEPTANCE.md) 第 12 節。
