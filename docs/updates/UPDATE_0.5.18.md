# 0.5.18 更新紀錄

日期：2026-12-11

## 專案改名

- 專案改名為 R-aW_RPG-asset-workbench：`package.json` 名稱改為 `R-aW-rpg-asset-workbench`，說明與 `appId`（`local.r-aw.rpg-asset-workbench`）一併更新。
- 發行 ZIP 檔名改為 `R-aW_RPG-asset-workbench-<版號>-win-x64.zip`。顯示名稱與 EXE 名稱仍為「RPG Asset Workbench」。
- 套件名稱會決定 Electron 的資料夾位置，所以改為明確固定原資料夾 `%APPDATA%\rpg-image-tool-poc`，既有專案不受改名影響。
- `spec-v1.0.0` 移到 `docs/spec-v1.0.0`（內容未改），更新 `.prettierignore` 與開發索引的連結；歷史文件中的舊路徑不改。
- 與 rust-rewrite 分支 0.6.0-rust.5 的改名內容一致。

## 驗證

- `tsc --noEmit` 通過；`vitest run` 7 檔 91 項通過；`electron-vite build` 通過，產物含固定資料夾 `rpg-image-tool-poc`。
- 資料夾固定只改 Electron 啟動設定；未以實機確認舊資料仍可開啟，未重跑 Electron 驗收。

## 開發回顧

- 改套件名稱前先確認它是否影響使用者資料位置，再決定是否固定舊路徑。
