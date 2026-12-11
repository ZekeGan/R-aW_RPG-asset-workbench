# 0.7.17 更新紀錄

日期：2026-12-12

全專案統一排版，只改排版，行為不變。

## 改了什麼

- 前端（TS／TSX／CSS／JSON／腳本）以 Prettier 重排，Rust 以 rustfmt 重排，各跑一次。這是一次性的大 diff，之後的修改 diff 不再夾帶排版。
- 提交前 hook 增加 `npm run format:check` 與 `cargo fmt --check`；排版不符時提交會失敗，修正用 `npm run format` 與 `cargo fmt`。
- `AGENTS.md` 原本寫「不格式化來源」，改為由 Prettier 與 rustfmt 統一負責。
- `.prettierrc.json` 加 `endOfLine: auto`（Windows 工作目錄是 CRLF，Git 以 `.gitattributes` 正規化）；`.prettierignore` 加入 `INTEGRATION_MANIFEST.json`（當時交付紀錄不改寫）與 `tests/compat`（相容測試的預期資料）。

## 驗證

- `npm run format:check`、`cargo fmt --check`：通過。
- `npm run typecheck`、`npm test`：通過。
- `cargo clippy --workspace --all-targets`：無警告。`cargo test --workspace`：全部通過。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- 真實遊戲、乾淨 Windows：未測。
