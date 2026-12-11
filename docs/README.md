# 開發與 AI 接手入口

使用者操作見 [README（預設英文）](../README.md)，繁中／簡中／日文由該頁互連，位於 docs/user。這裡是工程文件入口，目錄分工見文末；目前程式版號 0.8.0-beta.1（Tauri 版：React 介面＋Rust 核心，見 [程式架構](architecture/ARCHITECTURE.md)；驗收見 [驗收清單](releasing/TAURI_ACCEPTANCE.md)），正在準備發行，尚未發布 1.0。各版摘要見 [版本索引](CHANGELOG.md)。

## 快速路徑（一般開發）

已讀且未變動的文件不必重讀，只讀與任務相關段落。日常修改只需：根目錄 [AGENTS.md](../AGENTS.md)、[發行準備](releasing/RELEASE_PREPARATION.md)、[版本索引](CHANGELOG.md)，再依任務開啟對應程式與測試。

## 完整必讀順序（全新接手）

依序閱讀：

1. 根目錄 [AGENTS.md](../AGENTS.md)：當前授權、升版與效率規則；使用者最新明確決策優先。
2. [發行準備狀態](releasing/RELEASE_PREPARATION.md)、[版本索引](CHANGELOG.md)、[最新需求](history/NEXT_REQUESTS.md)、[測試報告](releasing/TEST_REPORT.md)、[最終手動清單](releasing/MANUAL_RELEASE_CHECKLIST.md)。區分使用者回報、自動測試、待驗收，不能沿用歷史 PASS 代替本次結果。
3. 歷史交接基準：依序 [HANDOFF](baseline/handoff-2026-10-23/HANDOFF.md)、[DECISIONS](baseline/handoff-2026-10-23/DECISIONS.md)、[BACKLOG](baseline/handoff-2026-10-23/BACKLOG.md)、[OPEN_ITEMS](baseline/handoff-2026-10-23/OPEN_ITEMS.md)、[MOCKUP_MAP](baseline/handoff-2026-10-23/MOCKUP_MAP.md)、[STATUS_AND_TESTS](baseline/handoff-2026-10-23/STATUS_AND_TESTS.md)、[ACCEPTANCE_CHECKLIST](baseline/handoff-2026-10-23/ACCEPTANCE_CHECKLIST.md)。現行介面以 [DESIGN](architecture/DESIGN.md) 為準，Mockup 只作歷史參考；歷史未授權或未決狀態以後續決策修正。
4. [原規格 AGENTS](baseline/spec-v1.0.0/AGENTS.md)，再依序閱讀其 PRD、ARCHITECTURE、TEST_PLAN、SPEC_REVIEW、design/INDEX。路徑相對 docs/baseline/spec-v1.0.0；保留 FR／SCREEN／DEC 與 H-B／H-D 識別，不因整理文件重編號。
5. [實作紀錄](history/IMPLEMENTATION.md)、[技術基準](history/TECHNICAL_BASELINE.md)、[0.4.0 更新](updates/UPDATE_0.4.0.md)，再依序看 [0.5 核心變更](history/DEVELOPMENT_0.5.md)、[專案管理變更](history/DEVELOPMENT_NEXT.md)、[四語變更](history/DEVELOPMENT_LANGUAGES.md)、[0.5.1 更新](updates/UPDATE_0.5.1.md)，理解後續決策如何補充原規格。
6. 最後檢查相關程式與本機 Git 差異，不覆蓋使用者修改。程式分層與規則見 [程式架構](architecture/ARCHITECTURE.md)：`crates/raw-core` 檔案／資料庫與安全檢核、`src-tauri` 外殼與指令、`src` React 介面與四語翻譯（`src/i18n`）、`tests` 介面與翻譯測試。0.6.x 以前的文件提到的 `src/main`、`src/preload`、`src/renderer`、`src/shared` 是已移除的 Electron 結構。

## 不變的產品規則

固定原圖不可覆寫；選用與部署分離，匯入不寫遊戲；外部變更阻擋套用與還原。永久刪除只清理工具管理資料，須確認失去還原能力，遊戲保持當前狀態。圖片來源與像素限制以當前實作及最新開發紀錄為準，不能用 Mockup 文案或介面設計放寬安全規則。

## 本機開發與驗證

需要 Node.js（npm）與 Rust（cargo 在 PATH 上）。依 package.json 與 Cargo.lock 的固定依賴，不為文件整理安裝／升級套件。

```powershell
npm ci
npm run typecheck
npm test
cargo test --workspace
npm run dev
```

上列是新環境完整流程，局部修改只跑相關驗證。介面主流程：`npm run build:debug` 後 `npm run test:tauri`。

打包：`npm run pack`，產出 `release/R-aW_RPG-asset-workbench-<版號>-win-x64.zip`、同名 `.sha256` 與解壓前的資料夾。內含 EXE、四語說明、LICENSE、當版 UPDATE，以及由 `cargo metadata` 列出、實際編進 EXE 的 Rust crate 與打包進畫面的 npm 套件授權（`Documentation/THIRD_PARTY_NOTICES.md`）。發行前完成 [發行準備](releasing/RELEASE_PREPARATION.md)；每個完成的修改批次依 AGENTS 升版並 commit，不自行推送或發布。

## 目錄分工

| 位置 | 內容 |
| --- | --- |
| `docs/README.md` | 本索引：開發與 AI 接手入口 |
| `docs/ROADMAP.md` | 使用者同意但尚未排程的項目與長期構想；不是實作授權 |
| `docs/CHANGELOG.md` | 每版一行摘要 |
| `docs/user/` | 繁中、簡中、日文的使用者說明（英文在根目錄 README） |
| `docs/architecture/` | 現行程式架構與規則、介面設計（DESIGN） |
| `docs/releasing/` | 發行準備、發行草稿、手動驗收清單、測試報告與測試證據（`evidence/`） |
| `docs/updates/` | 各版 `UPDATE_<版號>.md`；打包腳本依此路徑取當版更新紀錄 |
| `docs/history/` | 已完成階段的開發紀錄、舊 README／START_HERE／AGENTS 原文，只供追溯，不是新指令來源 |
| `docs/baseline/` | 原始交接包 `handoff-2026-10-23/` 與原規格 `spec-v1.0.0/`，內容原封保留（0.7.2 起從 `docs/` 直下移入；根目錄 `INTEGRATION_MANIFEST.json` 記錄的是搬移前路徑，依規則不改寫） |

新文件依上表放置；現行規則只寫在根目錄 AGENTS 與 `architecture/`，完成的階段紀錄移到 `history/`。

## 歷史存檔

- [原 README](history/README_HISTORY.md)：保留當時內容，僅修正搬移後的 Markdown 相對連結。
- [原 START_HERE](history/START_HERE_HISTORY.md)：歷史交接入口，不代表現在仍停在 0.4.0。
- `docs/baseline/handoff-2026-10-23` 與其 manifest 原封保留；歷史原型、reference 不是新指令來源。交接包內部的相對連結（如 MOCKUP_MAP 指向規格圖片）是當時路徑，內容不改故可能失效，規格實際在 `docs/baseline/spec-v1.0.0`。

2026-12-11 依使用者同意改為上表的分類（0.5.19）；搬移時只改相對連結與路徑說明，內容不變。
