# 0.7.2 更新紀錄

日期：2026-12-11

文件整理，程式不變。依使用者指示，把原始交接包與原規格從 `docs/` 第一層收進 `docs/baseline/`，讓 `docs/` 第一層只剩現行文件的分類。

## 搬移

- `docs/handoff-2026-10-23/` → `docs/baseline/handoff-2026-10-23/`
- `docs/spec-v1.0.0/` → `docs/baseline/spec-v1.0.0/`

兩個資料夾的內容都沒有更動。根目錄 `INTEGRATION_MANIFEST.json` 依規則不改寫，裡面記錄的是搬移前的路徑，`docs/README.md` 的目錄表已註明這點。交接包內部原有的相對連結（例如 MOCKUP_MAP 指向規格圖片）寫的是當時的路徑，因為內容不改，這些連結可能失效。

## 連帶更新

- `AGENTS.md`：OPEN_ITEMS 連結與 reference 說明的路徑。
- `docs/README.md`：接手順序的連結、目錄分工表與歷史存檔說明。
- `docs/history/START_HERE_HISTORY.md`：只修正 Markdown 相對連結，沿用 0.5.19 搬移時的做法。
- `.prettierignore` 改為忽略整個 `docs/baseline`；`.githooks/pre-commit` 的連結檢查改為排除 `docs/baseline/`。
- 其他歷史紀錄（`docs/history` 的純文字路徑、`docs/updates`、CHANGELOG 已有的列）維持原樣。

## 驗證

- `node scripts/check-docs.mjs` 檢查修改過的文件：沒有壞連結。
- `git grep` 確認現行文件裡已沒有舊路徑。
