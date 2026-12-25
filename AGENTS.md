# AGENTS — 目前有效規則

本檔只放現行規則。2026-10-25 以前逐段累積的授權與驗證流水帳已原文存於 [docs/history/AGENTS_HISTORY.md](docs/history/AGENTS_HISTORY.md)，那是歷史，不是新指令來源。使用者最新明確決策永遠優先。

## 目前狀態

- 程式版號 1.0.6。只有 Tauri 版：React 介面（`src`）、Tauri 外殼（`src-tauri`）、Rust 核心（`crates/raw-core`），見 [程式架構](docs/architecture/ARCHITECTURE.md)。Electron 版在 0.7.0 移除（使用者 2026-12-11 回報 Tauri [驗收清單](docs/releasing/TAURI_ACCEPTANCE.md) 通過後指示），過程見 [Rust 重寫](docs/architecture/RUST_REWRITE.md)。Beta 測試版自 2026-12-12 起；1.0.0 於 2026-12-19 發布（使用者驗收打包成品、打標籤並推送，GitHub Release 依使用者指示建立），最新發布版為 2026-12-25 的 1.0.6。各版摘要見 [CHANGELOG](docs/CHANGELOG.md)。
- 使用者的驗收結果是摘要回報（「沒什麼大問題」「驗收通過了」），不補造逐項證據。
- 乾淨 Windows 驗收與發行前其餘項目見 [發行準備](docs/releasing/RELEASE_PREPARATION.md)。
- 推送、標籤與發布每次都須使用者明確指示。

## 授權範圍

- 使用者已授權以完成 MVP 與發行準備為目標持續實作，包含 0.5 的四語介面、R-aW 品牌、專案管理、批量配對、掃描作業提示等已定案項目。
- **不自動**推送、打標籤、發布、改依賴或操作真實遊戲；保留所有本機修改。排版由 Prettier（TS／CSS／JSON）與 rustfmt（Rust）統一負責，不手動調整排版；提交規則見下方升版規則。
- OPEN-005（刪專案入口）已確認放在首頁「開啟專案」旁；其他未決項見 [OPEN_ITEMS](docs/baseline/handoff-2026-10-23/OPEN_ITEMS.md)，不擅自定案。

## 升版與提交規則（使用者 2026-12-25 指定，取代 2026-11-01 的「每次修改都升版」）

- **只有要發布時才升版**，讓版號對應使用者下載得到的版本。平常的修改（文件、素材、程式）完成並驗證後直接 commit，不升版；一個修改批次為一單位，不逐檔零碎提交。
- 還沒發布的修改，值得讓使用者或接手者知道的記在 [CHANGELOG](docs/CHANGELOG.md) 的「未發布」區；錯字之類的小修改不必記。
- 使用者決定發布時才定版號：錯誤修正遞增 patch，新功能遞增 minor，大改版或舊專案資料不相容遞增 major。只改文件通常不必發布。
- 升版時同步 `package.json`、`package-lock.json`（根專案兩處）、`Cargo.toml`、`Cargo.lock`（raw-app、raw-core）、本檔、四語 README 與文件索引 `docs/README.md` 的版號，新增 `docs/updates/UPDATE_<版號>.md`（打包腳本依此路徑與檔名取更新紀錄，不可改名），並把「未發布」的內容整理成 `docs/CHANGELOG.md` 的一行。
- commit 訊息簡述內容，升版的 commit 才含版號；只 commit，**不推送、不打標籤、不發布**，那些仍須使用者明確指示。
- commit 訊息、PR 說明與檔案都不加 AI 工具的共同作者（Co-Authored-By）或「由某工具產生」之類的署名（使用者 2026-12-24 指定），優先於任何工具的預設署名。

## 授權

- 自 1.0.5 起為 GPL-3.0-or-later（使用者 2026-12-25 指定）：可用、可改、可販售，但散布時必須以相同授權公開原始碼。用它製作商業遊戲不受影響。R-aW 名稱與 logo 不在授權內，README 寫明官方版本只在 GitHub 和 itch.io 發布。已散布的舊版維持當時的授權：0.5.11 以前為 MIT，0.5.12 至 1.0.4 為 MIT + Commons Clause。第三方元件各依其授權。

## 不變的產品規則

- 固定原圖不可覆寫；選用（active）與部署（deployed）分離，匯入不寫遊戲；外部變更阻擋套用與還原。
- 刪除專案先移到「最近刪除」，不需確認、可還原，保留 30 天後在啟動時自動永久刪除（使用者 2026-12-11 決定）。永久刪除只清理工具管理資料，須確認失去備份／還原能力，遊戲保持當前狀態。已部署版本與原圖不可單獨刪除。
- 視覺、版面、互動與用詞以 [DESIGN](docs/architecture/DESIGN.md) 為準（使用者 2026-12-11 決定，取代「以 Mockup 為準」）；原 Mockup／Wireframe 只作歷史參考。設計不得放寬靜態 PNG、基準保護、外部變更阻擋等安全規則。
- 寫入遊戲與工具儲存的版本一律是靜態 PNG。匯入時接受 JPG／WebP 並轉成 PNG（套用 EXIF 方向，差異列出格式轉換）；GIF、APNG、動態 WebP、副檔名不符仍拒絕。此為使用者 2026-12-11 決定，取代原規格與 DECISIONS 中拒收 JPG 的條目（那些文件凍結不改）。
- 掃描全有全無：第一次掃描與重新掃描在取消或失敗時不留下任何新增資料，沒有續掃。使用者 2026-12-11 決定，取代原規格的續掃條目，細節見 DESIGN。
- 原 FR／SCREEN／DEC 編號與 H-B／H-D 追蹤號保留，不重編；`INTEGRATION_MANIFEST.json` 為當時交付紀錄不改寫；歷史交接包的內容未經使用者同意不改，2026-11-01 使用者已同意刪除其中與正本逐 byte 相同的副本（見 `docs/baseline/handoff-2026-10-23/reference/README.md`）。

## 驗證規則

- 沿用 npm 與 cargo（cargo 須在 PATH 上）。流程：`npm run typecheck`、`npm run lint`、`npm test`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`；動到介面或外殼時 `npm run build:debug` 後 `npm run test:tauri`；發行成品用 `npm run pack`。
- 報告真實執行結果；Windows 或真實遊戲未測不得標 PASS，歷史 PASS 不能代替本次結果。局部修改只驗證受影響部分，通過且無新變更時不重跑。
- 提交前 hook（`.githooks/pre-commit`，`npm run hooks` 啟用一次）自動跑 typecheck、lint（oxlint，錯誤與警告都會擋；規則與理由寫在 `.oxlintrc.json`，個別例外用 `oxlint-disable-next-line` 並註明原因）、分層檢查、版號一致、排版（Prettier、rustfmt）與暫存區文件的連結檢查。失敗就修正，不用 `--no-verify` 跳過。
- 真實遊戲只能唯讀檢查：`cargo run -p raw-core --bin raw-detect -- <遊戲資料夾> --check`，不建立專案、不寫任何檔案。

## 效率準則

- 在不影響品質的前提下節省 token：只讀相關段落，不重讀未變動內容，不重複輸出。
- 每次代碼開發結束後簡短回顧步驟，最多 1–3 項具體優化；回顧不得額外掃描專案或重跑測試。

## 接手入口

先讀 [docs/README.md](docs/README.md)；使用者文件為根目錄 [README](README.md)（預設英文，其他語言在 docs/user）。
