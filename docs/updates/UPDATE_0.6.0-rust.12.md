# 0.6.0-rust.12 更新紀錄

日期：2026-12-11

使用者決定：匯入改為接受 JPG／WebP 並自動轉成 PNG。原規格（PRD、測試計畫、交接決策）明訂拒收 JPG；那些文件凍結不改，新規則記在 AGENTS「不變的產品規則」。

## 規則

- 寫入遊戲、工具儲存的版本一律是靜態 PNG，這點不變。
- 單張匯入、批量匯入、專案封面都接受 `.png`、`.jpg`、`.jpeg`、`.webp`。
- JPG／WebP 解碼後套用 EXIF 方向，轉成 8 位元 PNG。來源有透明才保留透明通道，JPG 一律沒有。
- 轉出的 PNG 之後照原流程處理：像素上限、大圖確認、完整驗證、差異確認。
- 差異清單第一行列出「格式：JPG → PNG」，所以轉換過的圖一定要勾選接受才能匯入。原圖有透明而 JPG 沒有時，也會照常列出「透明通道：有 → 無」。
- 版本名稱改成 `.png`。批量配對時 `hero.jpg` 會配到遊戲的 `hero.png`。
- 仍然拒絕：
  - GIF、APNG，以及 VP8X 標頭帶動畫旗標的 WebP；
  - 內容和副檔名不符的檔案（例如 PNG 改名為 .jpg）。JPEG 改名為 .png 也照舊被 PNG 檢查擋下；
  - 解碼失敗、超過像素上限的檔案。像素上限在解碼前就先檢查。

## 修改

- **Rust**
  - 新增 `crates/raw-core/src/upload.rs`；`raw-core` 新增依賴 `image` 0.25（只開 jpeg、png、webp）。
  - `batch.rs` 的預檢、重讀與配對都經過轉換。預檢記下的是轉換後 PNG 的雜湊；同一檔案轉換結果固定，重讀時仍能比對。
  - Tauri 指令 `stage_replacement` 和封面選擇都經過轉換。檔案選擇器改名為 `pick_image`，篩選改成 PNG／JPG／WebP。
- **TS（Electron）**
  - 新增 `src/main/infra/upload.ts`，用 sharp 做相同轉換，錯誤訊息與 Rust 逐字相同。
  - 批量、單張、封面三處的接法和 Rust 相同；選擇器改名 `pickImage`。
- **介面**：批量頁與封面對話框的說明改寫；四語字典新增 5 條（篩選名稱、3 條錯誤、格式差異）。

## 測試

- Rust：`upload.rs` 新增 4 個測試，分別檢查：
  - JPG 依 EXIF 轉正，轉換結果可重現；
  - WebP 保留透明；
  - 各種拒收情況；
  - 檔名對應。

  `batch.rs` 新增 JPG 配對、差異、存成 PNG、遊戲不被寫入的測試；原本「bad.jpg 有錯誤」改為斷言確切訊息「檔案內容與副檔名不符」。
- TS：新增 `tests/upload.test.ts`，與 Rust 用同一組樣本（`crates/raw-core/tests/fixtures/upload/`）和同樣的斷言。`tests/manager.test.ts` 新增相同的 JPG 批量流程測試。
- 樣本：`rotated.jpg` 是 12×8，左紅右藍，EXIF 方向 6；`alpha.webp` 是 12×8 無損，帶透明。兩者都由 sharp 產生。

## 本次驗證

- `cargo clippy --workspace --all-targets`：無警告。
- `cargo test --workspace`：全部通過，其中 raw-core 80 個。
- `npm run typecheck`：通過。
- vitest：12 個檔案、104 個測試通過（Node ABI）。
- Tauri debug 建置後 `npm run test:tauri`：PASS。這個測試仍只上傳 PNG，沒有涵蓋 JPG。
- `npm run build`（Electron）：成功。

未測：
- 在 Electron 或 Tauri 實際介面中拖入 JPG；
- 手機直拍、帶 EXIF 方向的真實照片；
- CMYK JPEG；
- 真實遊戲。

驗收清單已新增對應項目：TAURI_ACCEPTANCE 6.4b、MANUAL_RELEASE_CHECKLIST。
