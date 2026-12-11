# 0.7.24 更新紀錄

日期：2026-12-12

程式碼不再寫行尾分號。只改排版，程式行為不變。

## 改了什麼

- `.prettierrc.json` 的 `semi` 從 `true` 改成 `false`，再用 `npm run format` 重新排版 `src`、`tests`、`scripts` 與根目錄的設定檔。
- 行首若是 `(`、`[` 或樣板字串，少了分號會和上一行連在一起。這種情況 Prettier 會自動在該行開頭補一個分號。
- 之後新寫的程式也一樣：存檔或提交前跑 `npm run format`，提交前 hook 的 `format:check` 會擋下還有分號的檔案。

## 驗證

- `npm run typecheck`、`npm run lint -- --deny-warnings`、`npm test`（10 項）：通過。
- 用 Vite 分別打包改動前後的前端：輸出的 JS、CSS 與圖片逐位元組相同，可確認只動了排版。
- 真實遊戲、乾淨 Windows：未測。
