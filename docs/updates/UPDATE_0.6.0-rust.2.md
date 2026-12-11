# 0.6.0-rust.2 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

## Rust 重寫第二階段

- `raw-core` 新增 `model`（對應 contracts.ts 的 Project／Asset／Group，serde camelCase；專案狀態與引擎為列舉，並實作 rusqlite 欄位轉換）、`catalog`（專案與素材查詢）、`operations`（未完成操作檢查與 assertEditable）。
- 移植 `groups`（建立、改名、加入／移除成員、刪除群組，全部或全無）與 `projects`（改名與封面同一交易、封面來源、永久刪除含先記錄意圖、連結與遊戲重疊防護、各階段失敗後可重試）。
- 與 TypeScript 版的刻意差異記錄於 [Rust 重寫](../architecture/RUST_REWRITE.md)。Electron 應用程式與 TypeScript 程式碼無變更。

## 驗證

- `cargo test -p raw-core`：28 項單元測試（新增群組 4 項、專案 5 項含 Windows junction、目錄查詢 2 項、未完成操作 1 項、模型 2 項）與 1 項跨語言一致性測試通過；`cargo clippy --all-targets` 無警告。
- 本階段未改 TypeScript，未重跑 npm 測試或 Electron 驗收。

## 開發回顧

- 以 `cargo clippy` 取代手動格式化找出非慣用寫法，修正後再跑測試。
