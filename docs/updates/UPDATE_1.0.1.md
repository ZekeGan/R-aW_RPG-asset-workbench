# 1.0.1 更新紀錄

日期：2026-12-19

只改文件與示範素材，程式沒有變動。

## 改了什麼

- **預覽圖重拍**：README 用的 `shot-workbench.png`、`shot-batch.png`、`create-project.gif`、`replace-image.gif` 改用新介面重拍。畫面是用程式畫出的示範遊戲 Moonlit Archive（風景、角色、頭像都是程式繪製，沒有第三方素材），英文介面。原本兩段 GIF 錄的是第三方遊戲，這次一併換掉。工作臺截圖選的是有子資料夾的 `pictures`，可以看到左側縮排線與清單分段。
- **發布紀錄**：1.0.0 已於 2026-12-19 發布。發行準備記下使用者的摘要驗收（跑過一輪沒什麼問題，未逐項紀錄）、ZIP 的 SHA-256 與 GitHub Release 的建立方式；推廣文案的素材清單勾掉截圖與 GIF。

## 驗證

- 預覽圖由 debug 版實際操作產生，逐張看過畫面。
- 版號一致檢查與提交前 hook。程式未變動，未重跑 `cargo`、`npm test`、`npm run pack`。
