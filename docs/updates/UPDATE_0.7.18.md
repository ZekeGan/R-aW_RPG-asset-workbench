# 0.7.18 更新紀錄

日期：2026-12-12

新增 React 的 lint，只改工具設定，程式行為不變。

## 改了什麼

- 新增 devDependency `oxlint`（設定在 `.oxlintrc.json`），`npm run lint` 檢查 `src`、`tests`、`scripts`。
- 沒用 ESLint：專案的 TypeScript 是 7.x，沒有 typescript-eslint 需要的 JS 介面（它要求 TypeScript 低於 6.1），oxlint 自己解析 TS，沒有這個限制。
- 規則：`rules-of-hooks` 設為錯誤，違反時提交會失敗；其餘 React 規則設為警告，不擋提交。提交前 hook 只顯示錯誤（`--quiet`），完整清單用 `npm run lint` 看。
- Rust 的 lint 本來就是 `cargo clippy`，沒有變動。

## 目前的 18 條警告

`npm run lint` 現在有 18 條警告，沒有錯誤。這些是既有程式碼，修起來會動到邏輯（補依賴可能造成重複執行），所以這次不修，留給之後拆分 `Workbench.tsx` 時處理：

- `exhaustive-deps` 9 條：`Thumbnail.tsx`、`ui.tsx`（4）、`BatchPanel.tsx`（2）、`ApplySheet.tsx`、`Workbench.tsx`。
- `set-state-in-effect` 7 條：`ProjectDrop.tsx`、`Thumbnail.tsx`、`ui.tsx`、`ApplySheet.tsx`、`Inspector.tsx`、`Workbench.tsx`（2）。
- `refs` 1 條（`ProjectDrop.tsx`，渲染時讀 ref）、`purity` 1 條（`Workbench.tsx`，渲染時呼叫 `Date.now`）。

## 驗證

- `npm run lint`：0 個錯誤、18 條警告。刻意寫一個條件式 `useState`，確認會報錯，之後已刪除。
- `npm run format:check`、`npm run typecheck`：通過。
- 沒有動程式碼，未重跑 `cargo` 與 `test:tauri`。
