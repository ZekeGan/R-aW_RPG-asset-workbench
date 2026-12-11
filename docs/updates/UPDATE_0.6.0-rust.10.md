# 0.6.0-rust.10 更新紀錄

日期：2026-12-11

rust-rewrite 已由使用者快轉合併進 main（`57b9a5a`），版號沿用 0.6.0-rust.N。這一版把文件中「分支」的描述改成單一分支的寫法。

## 文件

- AGENTS：目前狀態改為「main 同時有 Electron 版（目前的發行對象）與 Tauri 版；Tauri 版通過驗收清單前不移除 Electron」；下一個版號改為 0.6.0-rust.11，不再分 main／本分支兩套版號。
- `docs/README.md`：版號說明改為「Electron 版與 Tauri 版並存」。
- `docs/architecture/RUST_REWRITE.md`：開頭改為「原在 `rust-rewrite` 分支開發，2026-12-11 合併進 `main`」，並說明驗收前兩個外殼都要能建置與測試。
- `docs/releasing/TAURI_ACCEPTANCE.md`：對象不再寫分支名稱。
- 已完成版本的更新紀錄（`UPDATE_0.6.0-rust.1`～`rust.9`）照原樣保留，不改寫「rust-rewrite 分支」字樣。

## 驗證

- 只改文件與版號。`node scripts/check-version.mjs` 通過；全 repo Markdown 的相對連結全部有效。提交由 pre-commit hook 檢查。
- 未重跑程式測試（沒有程式變更）。

## 開發回顧

- 主資料夾在使用者手上，本工作階段不能移動 main。所以在 rust-rewrite 上修改，再請使用者快轉 main；兩個分支內容保持一致。
