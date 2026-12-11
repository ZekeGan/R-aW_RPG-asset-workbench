# 0.6.0-rust.3 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

## Rust 重寫第三階段

- `detect`：MV／MZ 遊戲辨識（含 www 包裝、兩個核心並存時依 index.html／main.js 判斷、加密金鑰驗證），只讀檔不執行遊戲腳本。
- `scan`：首次掃描建立固定原圖（連結／接合點、無效圖片逐項記錄）、可從其他執行緒取消與讀取進度、重新開啟時把中斷的掃描標為 interrupted、確認後續掃（只新增，不改既有基準）、重新連結搬移後的遊戲。
- `catalog`：編解碼、遊戲設定驗證、離線判斷、原圖讀取與雜湊驗證。
- `versions`：版本檢查（尺寸、比例、透明差異）、批次匯入（全部或全無）、選用、刪除保護與損壞偵測；匯入不寫遊戲。
- `operations`：套用與還原（先檢查外部變更、備份、意圖、逐檔原子替換、單一交易提交）、失敗自動恢復、恢復遭外部變更阻擋時保持阻擋直到處理。
- 新增依賴 `serde_json`（使用者 2026-12-11 同意）。刻意差異見 [Rust 重寫](../architecture/RUST_REWRITE.md)。Electron 應用程式與 TypeScript 程式碼無變更。

## 驗證

- `cargo test -p raw-core`：58 項單元測試與 1 項跨語言一致性測試通過。新增項目含 MV／MZ 與 www 辨識、雙核心判斷、junction 跳過、取消後續掃、續掃與重新連結、加密遊戲掃描→匯入→套用→還原、外部變更阻擋、提交前失敗回復，以及子行程在 intent／after-write／before-commit 結束後的恢復。
- `cargo clippy -p raw-core --all-targets` 無警告。
- 本階段未改 TypeScript，未重跑 npm 測試或 Electron 驗收；未以真實遊戲測試。

## 開發回顧

- 測試共用的 `Workspace` fixture 以真實遊戲資料夾掃描建立專案，比直接插入資料列更接近 TypeScript 測試，也同時涵蓋掃描本身。
