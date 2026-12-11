# 0.7.25 更新紀錄

日期：2026-12-12

拆開兩個大 CSS 檔：`styles/common.module.css`（1351 行）與 `styles/layout.module.css`（1019 行）。只屬於一個元件的樣式搬到元件旁的同名 `*.module.css`。class 名稱與每條規則的內容都不變，畫面不變。

## 怎麼分

- 只被一個元件用到的 class，搬到那個元件旁。例如 `AssetList.module.css`、`Inspector.module.css`、`BatchPanel.module.css`、`ProjectList.module.css`、`ui.module.css`，共 18 個新檔。
- 同一個選擇器裡一起出現的 class 一起搬，例如 `.sidebar .folderName`。CSS Modules 的 class 名稱以檔案為範圍，拆開就對不上了。`@keyframes` 跟著使用它的規則走。
- 逗號隔開的選擇器按段分開，各段帶著同一組宣告到各自的檔案。
- 兩組跨兩個元件的樣式指定一個主人：
  - 標題列放在 `app/TitleBar.module.css`，`WorkspaceToolbar` 也從這裡引用。
  - 資料夾欄放在 `features/browse/Sidebar.module.css`，`WorkspaceView` 也從這裡引用。
- 跨功能共用的留在 `styles/`：
  - `common.module.css`（約 1000 行）：`.app .primary`、`.app .card`、對話框等。
  - `layout.module.css`（約 120 行）：工作臺外框與比對面板、分段按鈕、圖示按鈕。
- 元件裡自己的樣式以 `styles.x` 引用，共用的仍是 `common.x`／`layout.x`。

## 沒有動的

- `common.module.css` 裡有 35 個 class 已經沒有任何元件使用。這次只搬不刪，原樣留在共用檔，之後另行清理。
- `ui.tsx` 的 `layout.toastClose` 原本就指向不存在的 class，現在改成 `styles.toastClose`，一樣是沒有 class，畫面不變。

## 驗證

- `npm run typecheck`、`npm run lint -- --deny-warnings`、`node scripts/check-layers.mjs`、`npm test`（10 項）、`npm run format:check`：通過。
- 拆分前後各自解析所有 CSS，逐條比對「選擇器＋宣告」：前後都是 468 條，完全一致。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- 用暫存的 Playwright 腳本走過 28 個畫面，拆分前後比對：
  - DOM 去掉 class 雜湊後，28 個畫面全部相同。
  - 每個元素和它的 `::before`／`::after` 最終算出的樣式，約 6900 個元素中只有 12 個不同。這 12 個都只差在只有 `:hover` 才會變的屬性：捲軸顏色、資料夾箭頭透明度。原因是截圖當下滑鼠停在不同元素上，與規則順序無關。
  - 截圖 26 張逐像素相同，另 2 張的差異也是同樣的懸停狀態，以及底部 1 px 的已知雜訊。
- 真實遊戲、乾淨 Windows：未測。
