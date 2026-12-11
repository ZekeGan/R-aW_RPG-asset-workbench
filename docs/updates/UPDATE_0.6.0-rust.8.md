# 0.6.0-rust.8 更新紀錄（rust-rewrite 分支）

日期：2026-12-11

參考 morph_media-browser，加上提交前檢查、分層檢查與唯讀遊戲辨識工具。

## 工具

- **提交前 hook**（`.githooks/pre-commit`，`npm run hooks` 啟用）：typecheck、分層檢查、版號一致、暫存區 Markdown 的連結檢查。
  - 不檢查格式：目前有 64 個檔案不符 Prettier，而規則禁止格式化來源。
  - `.gitattributes` 讓 hook 固定用 LF，並把 `*.sqlite` 標為二進位。
- **`scripts/check-layers.mjs`**：依 `index → ipc → services → core → infra` 擋下反向 import；renderer／shared 不得 import Electron 或 Node 模組，`import type` 不受限。
  - 改寫自 Morph 的同名腳本，並修正原版回報行號可能少一行的問題。
- **`scripts/check-version.mjs`**：核對 package.json、lock 檔兩處、Cargo.toml、四語 README、INDEX、AGENTS、`UPDATE_<版號>.md`、CHANGELOG 的版號。
- **`scripts/check-docs.mjs`**：Markdown 相對連結必須指向存在的檔案（不檢查錨點）。
- `npm run check`：手動跑 typecheck、分層與版號檢查。
- **`raw-detect`**：`cargo run -p raw-core --bin raw-detect -- <遊戲資料夾> [--check]`。
  - 印出引擎、素材根目錄、名稱、是否加密（不印金鑰）、各資料夾圖片數與連結。
  - `--check` 用掃描相同的判斷，列出會被標為不可用的圖片。
  - 只讀，可安全用在真實遊戲。

## 程式

- `scan::inspect_image` 改為 public，讓 `raw-detect` 與掃描用同一個判斷，行為不變。

## 文件

- AGENTS 驗證規則：提交前 hook 的用法；真實遊戲只用 `raw-detect` 唯讀檢查。
- Rust 重寫文件：新增開發工具說明。

## 驗證

- `scripts/check-layers.mjs`：目前程式通過；暫時加入的違規檔被擋下，行號正確；`import type` 不報錯。
- `scripts/check-docs.mjs`：全 repo 文件（不含歷史交接包、spec-v1.0.0、AGENTS_HISTORY）通過；暫時加入的壞連結被擋下。
- `scripts/check-version.mjs`：通過。
- `cargo test -p raw-core --test detect_cli`：2 項通過。測試在假的加密 MV 遊戲上確認輸出正確、不印金鑰、遊戲檔案沒有變動，非遊戲資料夾則回失敗。
- `cargo clippy --workspace --all-targets` 無警告。
- hook 的四個步驟已對這次提交的檔案逐一手動執行並通過；hook 本身還沒有由 git 觸發過。啟用設定（`npm run hooks`）會寫入整個 repo 共用的 git 設定，這個工作階段不允許修改，留給使用者執行。
- 未測：`raw-detect` 未在真實遊戲上執行（需要使用者指定遊戲）。

## 開發回顧

- 測試用的壞圖要考慮 API 本身的檢查：`encode_game` 拒絕非 PNG 與壞 CRC，最後改用截短的加密檔。
- CLI 一開始自己重寫了一套判斷，結果和掃描不一致；直接共用 `inspect_image` 才對。
