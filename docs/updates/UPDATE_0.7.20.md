# 0.7.20 更新紀錄

日期：2026-12-12

元件裡的 CSS 模組名字改成看得懂的名字，行為不變。

## 改了什麼

- 元件裡 `import s from './workbench.module.css'` 與 `import l from './layout.module.css'` 的單字母名字，改成 `common`（`workbench.module.css`）與 `layout`（`layout.module.css`）。`s.sidebar` 變成 `common.sidebar`、`l.work` 變成 `layout.work`，共 18 個檔案。
- 只改名字，不動 class 與 CSS 檔。改名時只取代 CSS 檔裡真的有的 class，`ProjectDrop.tsx` 裡剛好也叫 `s` 的區域變數沒有被誤改。
- 刪除沒有任何地方引用的 `src/style.module.css`（0.7.0 搬動 Electron 前端時留下的舊檔，全域樣式在 `global.css`）。
- 注意：`workbench.module.css` 與 `layout.module.css` 各 1000 行以上，這次沒有拆；等搬資料夾後依功能跟著元件拆開。
- `ui.tsx` 有一個 `layout.toastClose`，CSS 裡沒有這個 class（既有狀況，按鈕樣式是靠 `.toast button` 套上的），這次不動。

## 驗證

- `npm run typecheck`、`npm test`、`node scripts/check-layers.mjs`、`npm run format:check`：通過。`npm run lint`：0 個錯誤。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。該測試不比對樣式，改名不會改變 class 名稱，所以沒有再做截圖比對。
- Rust 未動。真實遊戲、乾淨 Windows：未測。
