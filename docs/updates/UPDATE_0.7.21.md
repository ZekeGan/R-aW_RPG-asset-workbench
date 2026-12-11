# 0.7.21 更新紀錄

日期：2026-12-12

前端 `src/` 依功能分資料夾，只搬檔案與改 import，行為不變。

## 新結構

```
src/
  main.tsx index.html   進入點（原 src.tsx）
  app/                  Workbench.tsx、TitleBar.tsx
  features/projects/    ProjectDialogs.tsx、ProjectDrop.tsx
  features/browse/      Sidebar.tsx、Inspector.tsx、Thumbnail.tsx
  features/import/      BatchPanel.tsx、UploadDialog.tsx
  features/apply/       ApplySheet.tsx
  shared/               tauri-bridge.ts、contracts.ts、ui.tsx、LocaleSelect.tsx、preview-cache.ts
  styles/               global.css、common.module.css（原 workbench.module.css）、layout.module.css
  i18n/                 不變
```

## 改了什麼

- 用 `git mv` 搬動 19 個檔案，歷史可用 `git log --follow` 追蹤。檔案內容除了 import 路徑，沒有任何改動；import 路徑由腳本依解析結果重算，不是手改。
- `workbench.module.css` 改名 `common.module.css`，和元件裡的 `common` 對應。
- `src/index.html` 的入口改成 `/main.tsx`；`tests/preview-cache.test.ts` 的路徑跟著改。
- `tests/i18n.test.ts` 原本只掃 `src/` 第一層，現在遞迴掃整個 `src/`（排除 `src/i18n/`），否則搬進子資料夾的元件會被漏掉。
- `ARCHITECTURE.md` 的結構圖，以及 Rust 註解裡的 `src/contracts.ts`、`src/tauri-bridge.ts` 路徑一併更新。歷史文件（`docs/history`、`docs/baseline`、舊的 UPDATE）保持原樣。

## 沒做的事

- 兩個 CSS 檔還是各 1000 行以上，沒有拆；`Workbench.tsx` 仍是 1500 行的單一元件。這兩件事要動邏輯與樣式歸屬，另外處理。

## 驗證

- `npm run typecheck`、`npm test`、`node scripts/check-layers.mjs`、`npm run format:check`：通過；`npm run lint`：0 個錯誤。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- Rust 只改了兩行註解，`cargo fmt --check` 通過，未重跑 `cargo test`。真實遊戲、乾淨 Windows：未測。
