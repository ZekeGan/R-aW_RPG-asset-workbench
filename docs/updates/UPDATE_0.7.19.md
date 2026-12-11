# 0.7.19 更新紀錄

日期：2026-12-12

前端呼叫後端的方式從全域 `window.xxx` 改成 `import { api }`，行為不變。

## 改了什麼

- 以前 `tauri-bridge.ts` 把 `catalog`、`versions`、`operations`、`manager`、`shell` 掛到 `window` 上（沿用 Electron preload 的介面），元件用 `window.manager.cover(id)` 呼叫，共 65 處，型別宣告散在 `ui.tsx` 與 `Workbench.tsx` 的 `declare global`。
- 現在 `tauri-bridge.ts` 匯出一個 `api` 物件，元件 `import { api } from './tauri-bridge'` 後用 `api.manager.cover(id)`。名字取 `api` 是因為 `versions` 在元件裡常當區域變數，直接匯出會撞名。
- 兩處 `declare global` 刪除；入口 `src.tsx` 不再動態載入 bridge，直接 import。
- `TitleBar.tsx` 拿掉「`window.shell` 可能不存在」的判斷：bridge 一載入就取得視窗，本來就不會不存在。
- lint 順便抓到 5 個用不到的型別 import，一併移除。

## 驗證

- `npm run typecheck`、`npm test`、`node scripts/check-layers.mjs`、`npm run format:check`：通過。
- `npm run lint`：0 個錯誤（警告數不變，仍是既有的 React 規則警告）。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- Rust 未動，未重跑 `cargo`。真實遊戲、乾淨 Windows：未測。
