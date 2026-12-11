# 0.5.19 更新紀錄

日期：2026-12-11

依使用者同意，參考 morph_media-browser 把 `docs/` 分類整理。只搬位置、修正連結與路徑說明，文件內容不變，程式行為不變。

## 新的目錄

| 位置 | 內容 |
| --- | --- |
| `docs/README.md` | 開發與 AI 入口（原 `docs/development/INDEX.md`），文末新增目錄分工表 |
| `docs/architecture/` | ARCHITECTURE |
| `docs/releasing/` | RELEASE_PREPARATION、RELEASE_NOTES_DRAFT、MANUAL_RELEASE_CHECKLIST、TEST_REPORT、`evidence/` |
| `docs/updates/` | 全部 `UPDATE_<版號>.md` |
| `docs/history/` | DEVELOPMENT_0.5、DEVELOPMENT_LANGUAGES、DEVELOPMENT_NEXT、NEXT_REQUESTS、IMPLEMENTATION、TECHNICAL_BASELINE，以及 AGENTS／README／START_HERE 的歷史原文 |

`docs/development/` 已移除。`docs/handoff-2026-10-23/` 與 `docs/spec-v1.0.0/` 留在原路徑：`INTEGRATION_MANIFEST.json`（不可改寫）記錄了這些路徑，內容也不可改。

`INTEGRATION_MANIFEST.json` 也列了 `docs/UPDATE_0.3.0.md`、`docs/UPDATE_0.4.0.md` 與 `docs/evidence/`，這些已搬走。清單是當時交付的快照，依規則不改寫；0.5.7、0.5.17 移除檔案後，它本來就有對不上現況的路徑。

## 判斷

- NEXT_REQUESTS 與 DEVELOPMENT_NEXT 的內容（四語、R-aW 品牌、專案管理等）在 0.5 已完成，所以放進 `history/`。原本提議的 `planning/` 因此沒有內容，沒有建立。
- IMPLEMENTATION 與 TECHNICAL_BASELINE 是 0.4／PoC 時期的紀錄，ARCHITECTURE 已註明它們是歷史，所以也放進 `history/`。
- AGENTS_HISTORY 的連結搬移後仍有效，原文一字未改。

## 程式與規則

- `scripts/prepare-release.cjs`：更新紀錄改從 `docs/updates/UPDATE_<版號>.md` 取，發行包內也放在同一路徑，README 的連結因此仍然有效。移除開發文件連結的規則改為比對新的 `docs/README.md`。
- `tests/electron-smoke.cjs`：截圖證據改寫到 `docs/releasing/evidence`。
- AGENTS：升版規則改為 `docs/updates/UPDATE_<版號>.md` 與文件索引 `docs/README.md`；接手入口改為 `docs/README.md`；下一個版號 0.5.20。
- 四語 README 的「版本更新」連結原本停在 0.5.17，現在指向本版。

## 驗證

- 全 repo 44 份 Markdown（不含原封保留的交接包與原規格）的相對連結全部指向存在的檔案。
- 把新規則套到四份 README 上：只移除結尾的開發文件連結，其他內容不變。
- `node --check` 兩支改過的腳本通過。
- 未執行 `pack:win`／`pack:zip` 打包，所以打包腳本只驗證了路徑與規則，沒有實際產出發行包。

## 開發回顧

- 連結重寫用腳本，依「舊位置 → 舊目標 → 新目標 → 新位置」重算相對路徑，比逐檔手改可靠。
