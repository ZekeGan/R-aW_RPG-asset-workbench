# 0.8.0-beta.1 更新紀錄

日期：2026-12-12

第一個 Beta 測試版。功能與 0.7.27 相同，這一版只改版號與對外說明：使用者 2026-12-12 決定目前不走 1.0.0 正式版，先以 Beta 釋出給人試用與回報問題。

## 改了什麼

- 版號 0.7.27 → 0.8.0-beta.1（`package.json`、`package-lock.json`、`Cargo.toml`、`Cargo.lock`）。
- 四語 README 的「專案狀態」改為 Beta 測試版，註明：供試用與回報問題、尚未發布 1.0、使用前先備份遊戲、未簽章會顯示「未驗證的發行者」、需要 WebView2。
- 新增 [Beta 版 Release 說明草稿](../releasing/RELEASE_NOTES_BETA_DRAFT.md)；[發行準備](../releasing/RELEASE_PREPARATION.md) 加上 Beta 的現況，1.0 的項目保留。
- 版號規則：下一個 Beta 為 0.8.0-beta.2，依此遞增；1.0.0 仍須使用者明確確認。

## 驗證

- 本版修改前後的程式碼相同；`npm run typecheck`、`npm run lint`、`npm test`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 在 0.7.27 通過。
- 以 `npm run pack` 打包，確認 ZIP 檔名、EXE 與帶 `-beta.1` 後綴的版號相容：見下方補記。
- 乾淨 Windows、真實遊戲：未測。
