# 1.0.4 更新紀錄

日期：2026-12-24

程式行為沒有變動。

## 改了什麼

- 依使用者指示，移除 git 歷史中所有 AI 工具的共同作者署名（commit 訊息裡的 Co-Authored-By 行）。每個 commit 的檔案內容、作者、日期與標題不變，但帶過署名的 commit 及其後續 commit 的雜湊都改變了；標籤 `v0.8.0-beta.1` 與 `v1.0.0` 改指向對應的新 commit，`v0.5.5` 不受影響。
- 文件與 `raw-core/src/lib.rs` 註解引用的三個 commit 雜湊改成新的。
- `.oxlintrc.json` 拿掉一個用不到的工具資料夾排除項；lint 只掃 `src`、`tests`、`scripts`，結果不變。
- AGENTS.md 新增規則：commit 訊息、PR 說明與檔案都不加 AI 工具署名。

## 驗證

- 改寫前後逐一比對 `main` 與三個標籤的 commit：檔案樹、作者、提交者、日期與標題完全相同。
- 版號一致檢查與提交前 hook。程式只改了一行註解，未重跑測試。
