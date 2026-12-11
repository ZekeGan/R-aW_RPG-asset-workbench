# 0.7.15 更新紀錄

日期：2026-12-12

只改文件與宣傳素材，程式沒有變動。

## 改了什麼

- 四個語言的 README 改成短版：標語、三項功能、兩段操作示範 GIF、兩張畫面截圖、開始使用、三個安全承諾、支援範圍、授權、回報問題、專案狀態。
- 原本 README 裡的完整操作流程、資料位置、升級與刪除、圖片格式與限制，搬到各語言的使用說明 `docs/user/GUIDE.<語言>.md`（en、zh-TW、zh-CN、ja）。
- 修正過度承諾：標語不再寫「隨時可以換回原圖」，簡介不再寫「不用自己備份」（使用說明仍建議先備份遊戲）；開始使用註明正式發布前沒有下載檔。
- 贊助：頂部 Ko-fi 徽章，授權區補一句「贊助不會解鎖任何功能，也不影響授權」；新增 `.github/FUNDING.yml`。
- `docs/user/images/` 新增：兩段操作示範 GIF（`create-project.gif`、`replace-image.gif`，寬 560 px）、五張範例畫面截圖（用程式繪製的範例素材，沒有第三方圖片）、itch.io 的封面與橫幅。
- 打包腳本 `scripts/pack.mjs` 把四份使用說明一併放進 ZIP。

## 已知限制

- 兩段 GIF 錄的是第三方遊戲與桌面，不是範例素材，之後可以重錄。
- 打包後的 ZIP 只含 README 與使用說明，不含 `images/`，README 內的圖片在 ZIP 裡不會顯示（0.5.13 起就是如此）。
- `readme-overview.png`、`readme-safe-workflow.png`、`demo.gif`、`shot-compare.png`、`shot-apply.png`、`shot-result.png` 目前沒有任何 README 引用。

## 驗證

- `node scripts/check-version.mjs` 與提交前 hook（版號一致、文件連結）。
- 程式未變動，未重跑 `cargo`、`npm test`。
