# 0.7.22 更新紀錄

日期：2026-12-12

拆開 1525 行的 `src/app/Workbench.tsx`。只改程式結構，畫面與行為不變。

## 改了什麼

`Workbench.tsx` 原本是一個元件：約 50 個 `useState`、17 個 `useEffect`，首頁、建立專案頁、工作臺、托盤與所有對話框都寫在裡面。現在分成：

- `app/Workbench.tsx`（207 行）：標題列、三個頁面之一、底部托盤。只保留頁面之間共用的狀態：忙碌、托盤訊息、提示條、儲存狀態、目前專案、刪除確認、建立專案頁的輸入。
- `app/workspace/useWorkspace.ts`：開啟中專案的資料、篩選、版面設定、對話框狀態，以及按鈕背後的動作（開啟專案、匯入、套用、重新掃描、群組、匯出）。各段以註解分隔。
- `app/workspace/` 的四個元件讀取它：`WorkspaceToolbar`（標題列中段）、`WorkspaceView`（資料夾欄、素材列表或批量匯入、檢視面板）、`WorkspaceTray`（托盤右側）、`WorkspaceDialogs`（專案內的對話框）。
- 輪詢與重複邏輯變成名字看得懂的 hook：`useStorageHealth`（儲存狀態，每 1.5 秒）、`useGameAvailability`（遊戲位置，每 5 秒）、`useScanProgress`（掃描進度，掃描時每 0.4 秒）、`useTrayMessage`（托盤訊息與 8 秒淡出）、`usePersistentState`（記在 localStorage 的版面設定）、`useWindowWidth`。
- 畫面拆成元件：`ProjectList`（首頁，含封面與最近刪除）、`CreateProjectPage`、`AssetList`（素材列表與每一列 `AssetRow`）、`ExportDialog`、`GroupDialog`、`RescanDialog`、`ScanMeter`。篩選邏輯在 `useAssetFilter`。
- 對話框自己的輸入（群組名稱、目標群組、匯出範圍）改由對話框自己保存，開啟時帶入初始值，與原本「開啟時設定」相同。匯出的「來源」仍由工作臺保存，下次開啟時沿用上次的選擇，和原本一樣。

## 刻意維持原樣的地方

- 開啟另一個專案時仍逐項重設狀態（不是用 `key` 重新掛載整個工作臺），因此沒有任何狀態的保留或重設時機改變。
- 對話框的出現順序與原本相同；它們都經 `createPortal` 掛到 `body`，不受元件位置影響。
- lint 警告數從 18 條變成 17 條：遊戲位置輪詢的依賴問題因為改傳 id 與路徑而消失；其餘警告只是跟著程式碼搬家，留給下一批處理。

## 驗證

- `npm run typecheck`、`npm test`、`node scripts/check-layers.mjs`、`npm run format:check`：通過；`npm run lint`：0 個錯誤。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- 另用暫存腳本以 Playwright 驅動 debug 版，走過 28 個畫面（首頁、建立專案、工作臺、鍵盤上下移動、Ctrl+F 搜尋、狀態分頁、勾選、建立／加入／重新命名群組、新增素材、匯出、重新掃描、專案設定、批量匯入、套用、還原遊戲、三種視窗寬度、回首頁、刪除與最近刪除），拆分前後各存截圖與 DOM：
  - DOM（素材 ID 正規化後）28 個畫面中 27 個完全相同；另 1 個是 Ctrl+F 後立刻打字，第一個字母有時早於搜尋框取得焦點，舊版連跑兩次也會這樣。
  - 截圖 27 張逐像素相同（同一個例外）。舊版自己跑兩次會有 1 px 的差異，比對以舊版第二次為準。
  - 打包出來的 CSS 與拆分前逐位元組相同。
- 真實遊戲、乾淨 Windows：未測。
