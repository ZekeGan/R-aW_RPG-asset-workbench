# 0.8.0-beta.2 更新紀錄

日期：2026-12-15

使用者回報：資料夾仍是舊名稱 `rpg-image-tool-poc`，而且刪除專案後資料夾還是很大。

## 改了什麼

- **資料夾改名**：啟動時把 `%APPDATA%\rpg-image-tool-poc` 改名為 `%APPDATA%\R-aW RPG Asset Workbench`。直接改名，不複製。
  - 舊版程式還在執行時，會提示已在執行，不改名。
  - 改名失敗（例如裡面的檔案被占用）時繼續用舊資料夾，下次啟動再試。
  - 新舊兩個資料夾都有資料時使用新的，舊的原封不動，不合併也不覆蓋。
- **清理舊快取**：刪除 Electron 版留下的 8 個快取資料夾（`Cache`、`Code Cache`、`GPUCache` 等，完整清單在 `src-tauri/src/data_folder.rs`），其他檔案不碰。只在預設資料夾執行，`RAW_DATA_DIR` 指定的資料夾不清。
- **最近刪除**：標題顯示總佔用空間；有兩個以上專案時可「全部永久刪除」，仍須確認。保留 30 天的規則不變。

## 注意

改名後，0.8.0-beta.1 與更早的版本找不到資料，會顯示空的專案清單。要退回舊版，須先關閉程式，再把資料夾改回 `rpg-image-tool-poc`。

## 驗證

- `npm run typecheck`、`npm run lint`、`npm test`（10 項）、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 通過；新增資料夾改名與快取清理的測試 6 項。
- `npm run build:debug` 後 `npm run test:tauri`：第一次在建立專案步驟因程式視窗關閉而失敗，沒有留下本程式的當機紀錄，原因未明；之後以同一個執行檔重跑兩次都通過，包含新增的「全部永久刪除」步驟。
- 改名與清理只用暫存資料夾測試，尚未在使用者的正式資料夾執行。乾淨 Windows、真實遊戲、`npm run pack`：未測。
