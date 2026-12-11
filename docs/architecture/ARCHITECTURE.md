# 程式架構（現行）

本頁描述 0.5.15 起的程式結構。原規格的 ARCHITECTURE 與 [實作紀錄](../history/IMPLEMENTATION.md) 是當時的歷史，路徑可能已不同；以本頁為準。

## 分層

```
src/
  main/                Electron 主程序
    index.ts           視窗建立、單一實例、關閉守門；不含業務邏輯
    services.ts        延遲建立的服務容器（共用一個資料庫與 userData）
    ipc/
      handlers.ts      所有 IPC 通道：來源驗證、參數宣告、寫入鎖、儲存故障阻擋
      validate.ts      參數型別守衛（同時是處理函式內的型別）
      dialogs.ts       原生對話框（選檔、選資料夾、大圖確認、匯出衝突）
    core/              領域邏輯，不依賴 Electron
      catalog.ts       遊戲辨識、首次掃描、重新掃描、重新連結、原圖預覽
      versions.ts      版本匯入、選用、刪除
      operations.ts    套用／還原到遊戲、中斷恢復
      projects.ts      專案名稱、封面、永久刪除
      groups.ts batch.ts exporter.ts project-drafts.ts write-guard.ts
    infra/             與領域無關的基礎設施
      store.ts         SQLite 連線與 PRAGMA 驗證
      schema.ts        資料表定義與 user_version（唯一來源）
      fs.ts            受限路徑、穩定讀取、獨佔寫入＋驗證、SHA-256、img 掃描
      png.ts           PNG 結構檢查與解碼
      codec.ts         MV／MZ 標準加密容器
  preload/             contextBridge 窄介面
  shared/              前後端共用合約與四語翻譯
  renderer/            React UI
```

依賴方向只能往下：`index → ipc → services → core → infra`。`core` 與 `infra` 不 import `electron`，可直接用 vitest 測試。

## 規則

- **資料表只在 `infra/schema.ts` 定義。** 新增或變更結構時追加遷移並提高 `SCHEMA_VERSION`，不可改寫已發行的語句。`user_version` 1 為 0.5.x 的結構；較新版本的資料庫會被拒絕開啟。
- **IPC 參數以宣告方式驗證。** 每個通道在 `handle()` 的 `args` 宣告參數守衛；會改變狀態的通道標 `mutation: true`，由外層統一處理寫入鎖、儲存故障阻擋與故障記錄。新增通道時不要在處理函式內手寫 `typeof`。
- **檔案寫入走 `infra/fs.ts`。** 新檔一律 `writeNew`（獨佔建立＋sync）；需要讀回驗證時用 `writeNewVerified`。路徑一律經 `confined`。
- 錯誤以繁中原文拋出，於 IPC 邊界用 `t()` 翻譯；新訊息須加入 `shared/error-messages.ts`。
- 專案永久刪除只有 `Projects.remove` 一條路徑。0.5.17 移除了只有測試在用的 `ProjectDeletion`；它建立的 `deletion_jobs` 資料表為相容舊資料庫保留在 schema，但已無程式讀寫。

## 與 Rust 重寫的對應

`core` + `infra` 對應未來的純 Rust 程式庫（例如 `raw-core`），`ipc` + `index.ts` 對應 Tauri 外殼，`renderer` 沿用。`validate.ts` 的守衛可直接對應 `serde` 結構，`schema.ts` 讓兩邊共用同一份資料庫結構。
