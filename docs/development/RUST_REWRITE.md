# Rust 重寫計畫與進度

分支 `rust-rewrite`。目標是把後端改成純 Rust 程式庫 `crates/raw-core`，最後以 Tauri 外殼取代 Electron，React 介面沿用。`main` 的 TypeScript 版照常準備 1.0；本分支功能與驗收跟上後再決定是否取代。

## 結構

```
Cargo.toml                 workspace
crates/raw-core/           純 Rust，不依賴任何 UI
  sql/schema_v1.sql        資料表唯一來源，Rust 與 TypeScript 共用
  src/error.rs             Error / Result、bail!
  src/codec.rs             ← src/main/infra/codec.ts
  src/png.rs               ← src/main/infra/png.ts（validatePng）
  src/fs.rs                ← src/main/infra/fs.ts
  src/store.rs             ← src/main/infra/store.ts + schema.ts
  src/model.rs             ← src/shared/contracts.ts 的 Project／Asset／Group（serde camelCase）
  src/catalog.rs           ← catalog.ts 的查詢部分（掃描在第 3 階段）
  src/operations.rs        ← operations.ts 的 assertEditable／未完成檢查（套用在第 3 階段）
  src/groups.rs            ← src/main/core/groups.ts
  src/projects.rs          ← src/main/core/projects.ts
  src/testing.rs           測試用暫存目錄與專案 fixture（只在 cargo test 編譯）
  tests/parity.rs          跨語言一致性
  tests/fixtures/parity/   共用測試圖片與 expected.tsv
```

## 階段

| 階段 | 內容 | 狀態 |
| --- | --- | --- |
| 1 | `codec`、`png`、`fs`、`store`／schema、跨語言一致性測試 | 完成（0.6.0-rust.1） |
| 2 | `projects`、`groups`：資料表讀寫、`serde` 結構 | 完成（0.6.0-rust.2） |
| 3 | `catalog`、`versions`、`operations`：掃描、版本、套用／還原與中斷恢復 | 未開始 |
| 4 | `write-guard`、`batch`、`exporter` | 未開始 |
| 5 | Tauri 外殼、IPC 對應 `ipc/handlers.ts`、縮圖、打包 | 未開始 |

每階段都以對應的 vitest 測試為標準答案改寫成 `cargo test`，並盡量用共用 fixture 讓兩邊對答案。

## 驗證方式

```powershell
cargo test -p raw-core
npx vitest run tests/rust-parity.test.ts
```

`tests/rust-parity.test.ts` 以 TypeScript 實作產生 `expected.tsv`（`$env:UPDATE_PARITY='1'` 時重建圖片與答案），平時兩邊各自比對同一份答案。解碼失敗只比對類別，因為 libvips 與 `png` crate 的錯誤字句不同；其餘規則訊息逐字比對。

## 刻意的行為差異

與 TypeScript 版不同之處，全部偏向更嚴格或更安全：

- `confined` 會先把根目錄解析為實際路徑再比對；TypeScript 版假設呼叫端已傳入實際路徑。
- 相對路徑任一段含 `:` 即拒絕，避免 Windows 上 `C:x` 這類片段讓 `Path::join` 換磁碟。
- `stable_read` 以大小與修改時間判斷讀取期間是否變更；Rust 標準庫不提供 Windows 的 ChangeTime（Node 的 `ctime`）。
- `write_new` 寫入失敗時自行刪除剛建立的半成品檔案，呼叫端不必追蹤。
- 解碼失敗訊息為 `圖片解碼失敗：<原因>`；接上介面前需把 `圖片解碼失敗：` 加入 `src/shared/error-messages.ts`。
- 尚未移植縮圖產生（`decodePng` 的 `dataUrl`），留到 Tauri 階段；屆時若需要新 crate 須先取得同意。
- 服務內的 `busy` 旗標不移植：Tauri 外殼會把核心放在單一鎖後面，兩個寫入不可能交錯，改由型別系統保證。長時間掃描期間的「刪除／儲存須等掃描結束」檢查在第 3 階段隨掃描一併處理。
- 專案狀態與引擎改為列舉；資料庫出現未知值時讀取即失敗，而不是當字串繼續流動。
- `Projects::cover` 回傳封面來源（自訂圖片位元組，或代表素材的 ID），縮圖由外殼產生；`save` 的封面參數改為 `CoverChange::Keep／Reset／Set`，取代 `undefined／null／Buffer`。
- 名稱長度與去空白依 JavaScript 規則（UTF-16 長度、`trim` 含 U+FEFF），與介面一致。
- Rust 測試以 SQL 直接建立專案與素材列，不經掃描；TypeScript 測試以真實掃描建立。

## 依賴（使用者 2026-12-11 同意）

`rusqlite`（bundled SQLite）、`png`、`sha2`、`thiserror`、`uuid`、`serde`，皆為 MIT 或 Apache-2.0。不使用 libvips，因此沒有 LGPL 義務。
