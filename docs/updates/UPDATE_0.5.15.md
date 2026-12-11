# 0.5.15 更新紀錄

日期：2026-12-11

## 架構整理（無使用者可見功能變更）

- 主程序依職責分層：`src/main/core`（領域邏輯，不依賴 Electron）、`src/main/infra`（SQLite、資料表、檔案、PNG、加密容器）、`src/main/ipc`（通道、參數驗證、原生對話框），`index.ts` 只負責視窗與生命週期，`services.ts` 集中延遲建立的服務。說明見 [程式架構](../architecture/ARCHITECTURE.md)。
- 資料表定義集中到 `infra/schema.ts`，取代原本散在 7 個類別建構子的建表語句。資料庫版本維持 `user_version` 1，既有資料庫與 0.5.14 可互相開啟；之後的結構變更以遷移追加。
- IPC 參數改為宣告式守衛，寫入類通道以 `mutation: true` 標示，取代手寫 `typeof` 與另行維護的通道清單；通道與寫入鎖範圍和 0.5.14 逐一比對相同（43 個通道、25 個寫入類）。
- 移除前端已不使用的 PoC 通道（`poc:load`、`poc:save`、`poc:png`）與 `window.poc` 橋接；`poc_note` 資料表為相容保留。
- 合併重複程式：SHA-256、受限路徑與穩定讀取、獨佔寫入＋讀回驗證、`img` 掃描、遊戲與工具資料重疊檢查、首次掃描與重新掃描共用的原圖登記流程、單張替換的暫存流程、批量匯入預檢。
- 儲存故障阻擋訊息在繁中介面不再多出 `Error:` 前綴。

## 驗證

- `npm run typecheck`、完整 7 檔 91 項測試（PoC 存取測試改為資料表建立、舊版補表及拒絕新版資料庫 3 項）、`npm run build` 通過。
- `npm run native:electron` 後，隔離 Electron 驗收 `tests/electron-smoke.cjs` 基本、`FEATURE_UI_QA`、`NEXT_UI_QA`、`SCAN_UI_QA` 四種模式皆 PASS。證據檔只有大圖預覽耗時數值不同，未更新。
- 未做乾淨 Windows、舊資料升級或真實遊戲驗收。

## 開發回顧

- 以舊版 `index.ts` 的寫入通道清單與新宣告逐一比對，確保搬移不改變寫入鎖範圍。
