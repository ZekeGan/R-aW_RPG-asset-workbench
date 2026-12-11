# 0.6.0-rust.1 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

## Rust 重寫第一階段

- 新增 cargo workspace 與純 Rust 程式庫 `crates/raw-core`，移植 `codec`（MV／MZ 標準加密容器）、`png`（結構檢查與嚴格解碼驗證）、`fs`（受限路徑、穩定讀取、獨佔寫入與驗證、img 掃描）、`store`（SQLite 設定與資料表）。計畫與行為差異見 [Rust 重寫](../architecture/RUST_REWRITE.md)。
- 資料表定義改放 `crates/raw-core/sql/schema_v1.sql`，Rust 以 `include_str!`、TypeScript 以 Vite `?raw` 共用同一份；資料庫版本仍為 `user_version` 1。
- 新增跨語言一致性測試：TypeScript 產生的 19 個案例（16 項圖片驗證、3 項加密）兩邊逐字比對。
- 新增 Rust 依賴（使用者同意）：`rusqlite`（bundled）、`png`、`sha2`、`thiserror`、`uuid`、`serde`。Electron 應用程式本身無功能變更。

## 驗證

- `cargo test -p raw-core`：14 項單元測試（含 Windows junction 拒絕）與 1 項一致性測試通過。
- `npm run typecheck`、完整 8 檔 92 項測試、`npm run build` 通過；建置後主程序內含 13 張資料表定義。
- `npm run native:electron` 後隔離 Electron 基本 smoke PASS。未做乾淨 Windows、舊資料升級或真實遊戲驗收。

## 開發回顧

- 以 TypeScript 實作產生答案、Rust 比對同一份檔案，避免兩邊各寫各的測試而各自通過。
