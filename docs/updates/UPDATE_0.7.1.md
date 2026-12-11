# 0.7.1 更新紀錄

日期：2026-12-11

修正 0.7.0 之後 main 上的兩個測試失敗。程式行為不變。

## 修正

- **`npm run typecheck` 找不到 `sharp`**：0.7.0 移除了 sharp 依賴，但 `tests/tauri-ui.mts` 仍用它產生測試圖片。改用 `node:zlib`（`deflateSync`、`crc32`）手寫 12×8 純色 RGBA PNG，不加回依賴。
- **`npm test` 的 Rust 訊息翻譯檢查誤報**：`tests/rust-messages.test.ts` 用 `'#[cfg(test)]\nmod tests'` 切掉測試模組，但 Windows 上 `core.autocrlf=true` 的工作目錄是 CRLF，切不到，於是把測試用字串（「過期」「新名稱」等）當成缺翻譯的訊息。改成接受 `\r?\n`。

## 驗證

- `npm run typecheck`：通過。
- `npm test`：3 個檔案、9 項通過。
- `cargo clippy --workspace --all-targets`：無警告。
- `cargo test --workspace`：全部通過（raw-core 單元 80 項及其他整合測試）。
- `npm run build:debug` 後 `npm run test:tauri`：通過（首頁、建立專案、上傳替換圖、套用到遊戲、對話框與頁面錯誤檢查，PASS）。
