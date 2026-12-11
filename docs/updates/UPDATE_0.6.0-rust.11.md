# 0.6.0-rust.11 更新紀錄

日期：2026-12-11

修正使用者回報的問題：進入專案時圖片要好幾秒才出現，切換分類再回到同一群組又要重等。

## 原因

- 縮圖完全沒有快取：畫面和後端都不保留結果，每次顯示都重做一遍。
- 每張預覽都完整解壓檢查 PNG，但檔案在匯入時已經檢查過。
- Tauri 版整個預覽過程都鎖住核心，一次只能處理一張。
- debug 版的依賴套件沒有最佳化，影像解碼慢好幾倍。

## 修改

- **A 畫面端快取**（`src/renderer/preview-cache.ts`，Electron 與 Tauri 共用）。
  - 已載入的縮圖存在記憶體，再次顯示時立即出現，不必等捲到畫面內。
  - 原圖不會改變，版本 ID 也永遠指向同一張圖，所以快取不會過期。
  - 總量超過約 48M 字元時，丟掉最久沒用的。
  - 同一張圖同時被要求時，共用同一個請求。
  - 失敗的結果不快取。
- **B 不再完整解壓檢查**：`raw-core` 新增 `Versions::source` 與 `ImageSource`，尺寸和透明通道取自資料庫，檔案仍會比對 SHA-256。`bytes()` 改由它實作，行為不變。
- **C 移到鎖外並限量平行**：`version_preview` 只在查資料時持鎖，讀檔、驗證、縮圖都在鎖外。同時最多 2～4 張（依 CPU 數），避免大圖同時解碼耗盡記憶體。
- **E dev 版依賴最佳化**：`Cargo.toml` 的 `[profile.dev.package."*"] opt-level = 3`。第一次建置會比較久，之後不影響。

Electron 版只受惠於 A；B、C 是 Tauri 版的改動。

## 量測（Tauri debug 版）

假遊戲共 40 張雜訊圖：35 張 816×624、5 張 1632×1248。量測可見縮圖全部出現所需的時間，修改前後用同一支腳本：

| | 修改前 | 修改後 |
| --- | --- | --- |
| 第一次進入專案 | 11,383 ms | 1,508 ms |
| 進詳細頁再返回列表（第 1 次） | 14,026 ms | 2 ms |
| 進詳細頁再返回列表（第 2 次） | 14,646 ms | 1 ms |

## 測試

- 新增 `versions::source_metadata_matches_full_validation`：加密原圖與版本由 `source()` 回報的尺寸、透明通道、SHA-256，與完整驗證的結果完全相同。
- 新增 `preview::gate_limits_parallel_previews`：同時 12 張時不超過上限，結束後名額全數歸還。
- 新增 `tests/preview-cache.test.ts`（3 項）：共用請求、失敗不快取、超過上限時淘汰最久沒用的。

## 驗證

- `npx tsc --noEmit` 通過；`npx vitest run`：11 個檔、99 項通過。
- `cargo clippy --workspace --all-targets` 無警告；`cargo test --workspace` 全部通過。
- `npm run build`（Electron）通過。
- `npx tauri build --debug --no-bundle` 後執行 `npm run test:tauri`：PASS。
- 未測：真實遊戲；Electron 版的實際體感（只有 A 生效）。

## 開發回顧

- 量測時判斷「可見」要考慮捲動區域的裁切，否則會一直等一張其實看不到的圖。
- 先量修改前的速度，修改後的效果才有可比的數字。
