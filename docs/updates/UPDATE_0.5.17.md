# 0.5.17 更新紀錄

日期：2026-12-11

## 清理（無使用者可見變更）

- 移除只有測試在用的 `core/deletion.ts`（`ProjectDeletion`）與其 3 項測試；應用程式的永久刪除一直走 `Projects.remove`，相關測試保留。`deletion_jobs` 資料表為相容舊資料庫保留於 schema。
- 移除已完成的 0.5.13 README 展示計畫與設計（`docs/superpowers/`）、0.4 舊驗收腳本 `docs/evidence/ui-harness-0.4.mjs`、未接 npm script 的 PoC 檢查 `scripts/native-smoke.cjs`。這些檔案仍可從 git 歷史取回；`INTEGRATION_MANIFEST.json` 等歷史交付紀錄不改寫。
- 本機（不在 git 內）另清除舊版 release 封裝（0.5.1–0.5.5 zip 與 win-unpacked，約 1.1GB）、`out/qa-*` 驗收暫存與已忽略的驗收截圖。

## 驗證

- `npm run typecheck`、完整 7 檔 91 項測試、`npm run build` 通過。移除的模組未被主程序引用，打包內容除註解外不變，未重跑 Electron 驗收。
