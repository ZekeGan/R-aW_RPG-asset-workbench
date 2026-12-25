# 1.0 發行準備狀態

0.7.0 起只剩 Tauri 版。這份文件記錄的是發行準備；1.0.0 已於 2026-12-19 在 GitHub Release 發布（見下方最後一項）。Electron 時期的準備紀錄（0.5.x 的 ZIP、hash、LGPL 待辦）原文保存在 [歷史存檔](../history/RELEASE_PREPARATION_ELECTRON.md)。

## 目前狀態

- **打包**：`npm run pack` 產出免安裝 ZIP 和同名 `.sha256`。ZIP 內含 EXE、四語 README、LICENSE、當版 UPDATE，以及第三方授權（`Documentation/THIRD_PARTY_NOTICES.md` 與 `third-party/`）。
- **授權**：
  - R-aW 自 1.0.5 起為 GPL-3.0-or-later。
  - 清單由 `cargo metadata` 列出實際編進 EXE 的 Rust crate，加上打包進畫面的 npm 套件。0.6.0-rust.13 時為 247 個 crate、4 個 npm 套件。
  - 沒有 GPL／LGPL。Electron 版因 sharp 內含 libvips 而有 LGPL 義務待核對，移除 Electron 後這項不再適用。
  - 5 個 MPL-2.0 套件都未經修改，已附上原始碼連結。
  - 5 個套件沒有附授權檔，已列出並指向 SPDX 的標準授權全文。
- **驗收**：使用者 2026-12-11 回報 [Tauri 驗收清單](TAURI_ACCEPTANCE.md) 已通過，所用的成品是 0.6.0-rust.13 的打包版。這是摘要回報，沒有逐項紀錄，所以清單的結果欄沒有補填。
- **執行環境**：需要 Microsoft Edge WebView2。Windows 11 已內建，更新過的 Windows 10 通常也有。ZIP 裡沒有附帶 WebView2。

## Beta 測試版（0.8.0-beta.1）

使用者 2026-12-12 決定目前不走 1.0.0，先以 Beta 釋出。版號 0.8.0-beta.1，GitHub 勾 pre-release；說明草稿見 [RELEASE_NOTES_BETA_DRAFT](RELEASE_NOTES_BETA_DRAFT.md)。四語 README 已標明 Beta、未簽章、需要 WebView2、請先備份。

Beta 發布前仍須由使用者確認：

- [ ] 用打包的 0.8.0-beta.1 EXE 看過視窗外觀與基本流程，記下 SHA-256、Windows 版本和結果。
- [ ] 人工看一次 `THIRD_PARTY_NOTICES.md`（Beta 也會散布這些元件）。
- [ ] 推送、tag、發布與 Release 說明定稿由使用者操作。

下方的 1.0 項目維持不變，留給正式版。

## 發行前仍須完成（1.0.0）

使用者 2026-12-19 指示開始準備 1.0：版號已升為 1.0.0，Release 說明見 [RELEASE_NOTES_1.0.0](RELEASE_NOTES_1.0.0.md)，itch.io 與社群文案見 [PROMOTION](PROMOTION.md)。以下未勾的項目要使用者進行或決定。

- [ ] 介面依 [DESIGN](../architecture/DESIGN.md) 改版（0.7.6），[Tauri 驗收清單](TAURI_ACCEPTANCE.md) 中涉及詳細頁、套用頁、批量配對的步驟需要用新介面重新走一次（清單本身是 0.6.0-rust.13 的紀錄，不改寫）。
- [x] 用最終版號（1.0.0）重新打包並驗收該成品：使用者 2026-12-19 摘要回報「跑過一輪，沒什麼問題」，沒有逐項紀錄，Windows 版本未記。SHA-256 `ce1334bedf26e9e1ac81f5b33bb94cd8074727b65c49883dd5f58003299ac75d`。上一項詳細頁、套用、批量配對的新介面步驟也以這次摘要回報為準。
- [ ] 乾淨 Windows x64 驗收（驗收清單 12.6）；如果缺 WebView2，決定是改做安裝程式，還是在說明中註明。
- [ ] 人工檢視 `THIRD_PARTY_NOTICES.md` 一次，特別是沒有附授權檔的 5 個套件。
- [x] 更新四語 README 的版本與發布狀態（1.0.0，拿掉「測試版」）。回報入口寫在 Release 說明與 itch 頁面，README 不另設一節。
- [ ] 簽章：沒有簽章時，Windows 可能顯示「未驗證的發行者」，說明中不應要求使用者停用安全防護。
- [x] 升到 1.0.0、製作 Release 說明。
- [x] Git tag、推送與發布：使用者 2026-12-19 打了 `v1.0.0`（指向 35cd2b6）並推送；同日依使用者指示以 GitHub CLI 建立 Release「RPG Asset Workbench 1.0.0」（Latest，附 ZIP 與 `.sha256`），重新下載的 ZIP 雜湊與上面一致。

## 1.0.6（2026-12-25 發布）

- 依使用者指示推送 `main`、打 `v1.0.6`（指向 c5a009b）並建立 GitHub Release（Latest，附 ZIP 與 `.sha256`）。說明見 [RELEASE_NOTES_1.0.6](RELEASE_NOTES_1.0.6.md)。
- SHA-256 `7e21b906a7cffc7308a7e63c36ccc6012b8dc8a3a42d55e1f2070f0f4fc35985`；從 GitHub 重新下載的 ZIP 與本機成品相同。程式功能與 1.0.0 相同，這是第一份附 GPL 授權的成品。
- 沒有另外記錄這份 EXE 的驗收結果，也沒有跑 `npm run test:tauri`。上方 1.0.0 未勾的項目（乾淨 Windows、人工檢視第三方清單、簽章）仍未完成。
