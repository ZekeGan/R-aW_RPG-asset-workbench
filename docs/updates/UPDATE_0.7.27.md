# 0.7.27 更新紀錄

日期：2026-12-12

拿掉視窗最外圍那條很細的淺色外框。

## 改了什麼

- 視窗是無邊框，Windows 11 會把四個角裁成圓角。介面自己在最外層（`#root`）畫了一條 1 px 的方形外框，四角被圓角裁掉，看起來就是邊框斷掉、角落缺一塊。
- 刪除這條外框（`global.css`），以及 `TitleBar` 為了「最大化時隱藏外框」設定的 `data-maximized` 屬性（沒有其他地方使用）。視窗邊緣的輪廓與陰影由系統繪製，圓角自然貼合。
- 最大化按鈕的圖示切換不受影響。

## 驗證

- `npm run typecheck`、`npm run lint`、`npm test`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`：本版修改前通過，本版只動樣式與一個屬性。
- 用打包後的 EXE 目視確認邊框：未測，須使用者在 Windows 11 上看一眼。
