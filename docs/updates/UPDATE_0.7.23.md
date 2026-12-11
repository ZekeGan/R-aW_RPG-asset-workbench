# 0.7.23 更新紀錄

日期：2026-12-12

oxlint 改用 React＋TypeScript 專案通用的規則組合，現有警告全部處理掉；提交前 hook 改成有警告也擋。另外修正 0.7.21 搬檔後標題列標誌不顯示的問題。

## lint 規則

`.oxlintrc.json` 開啟這些外掛：eslint、typescript、unicorn、oxc、react、jsx-a11y、import、promise，測試檔另加 vitest。對應的是社群常用的幾組推薦規則：ESLint recommended、typescript-eslint recommended、React／React Hooks（含 React Compiler 的檢查）、jsx-a11y、import、promise。

- 類別：correctness 為錯誤，suspicious 與 perf 為警告。
- 另外開啟的寫法規則：`eqeqeq`、`no-var`、`prefer-const`、`object-shorthand`、`prefer-template`、`curly`（多行時要大括號）、`no-console`、`one-var: never`（一行只宣告一個變數）、`no-nested-ternary`、`max-lines`（600 行）、`no-explicit-any`、`ban-ts-comment`、`consistent-type-imports`、`import/no-cycle` 等。
- 關閉兩條：`react-in-jsx-scope`（React 17 以後不需要）、oxlint 自己的 `exhaustive-effect-dependencies`（與標準的 `react-hooks/exhaustive-deps` 重複，還會誤報）。
- `scripts/`、`tests/` 允許 `console`、迴圈內 `await` 與 `__TAURI_INTERNALS__` 這類名稱。
- 每條規則開或關的理由都以註解寫在設定檔裡。
- hook 從 `--quiet`（只擋錯誤）改成 `--deny-warnings`。AGENTS 的驗證規則同步更新。

`tsconfig.json` 的 `target` 從 ES2022 改成 ES2023，才能用 `toSorted()`。WebView2 本來就支援，這只影響型別檢查。

## 怎麼處理

`one-var`、`curly`、`prefer-template` 大部分由 `oxlint --fix` 自動改好。其餘逐項判斷，原則是行為不變：

- 「換了東西就重設狀態」的 effect 改成在渲染時比對後重設。涉及：素材清單換資料夾、群組、搜尋或分頁時重設筆數與勾選；縮圖與預覽換圖。
- Inspector 原本已用素材 id 當 `key` 掛載，換素材時本來就會重建，所以多餘的重設 effect 直接刪掉。
- 只為了拿到最新回呼的寫法改用 React 19 的 `useEffectEvent`。涉及：對話框的 Esc、提示條的 8 秒計時、圖片檢視器的「適合畫面」、拖放遊戲資料夾的回呼、批量匯入回報忙碌、首頁初次載入。依賴清單與原本相同，觸發時機不變。
- 套用面板的操作紀錄改在 effect 內直接 `.then` 讀取。
- 「最近刪除」的剩餘天數原本在渲染時呼叫 `Date.now()`。現在改用 `useProjects` 讀取清單當下記錄的時間，結果與原本相同。
- 巢狀三元改成先算好的變數或小函式，例如素材列的狀態標籤、替換格、Inspector 的比對區、群組對話框的欄位。
- `sort()` 改成 `toSorted()`，被遮蔽的變數改名，只用模組層級值的小函式移到模組層級。
- 下列刻意的寫法逐行以 `oxlint-disable-next-line` 標出並註明原因：
  - 3 處 `autoFocus`：打開後直接打字的搜尋框與輸入框。
  - 素材列與 Inspector 的拖放區：鍵盤另有上下鍵與「上傳替換圖」可用。
  - 資料夾欄的拖曳分隔線。
  - 批量匯入逐張檢查的迴圈內 `await`。

## 修正

- 標題列左上角的標誌圖片：0.7.21 把 `TitleBar.tsx` 移到 `src/app/` 時，相對路徑 `../resources/icon.png` 沒有跟著改，圖片指向不存在的位置。現在改成 `../../resources/icon.png`。
- 過程中發現並避開一個陷阱：新版 WebView2 的 `scrollTo()` 會回傳 Promise。effect 若寫成 `() => el.scrollTo(0, 0)`，React 會把回傳值當成清理函式呼叫，整個畫面崩潰。所有 effect 都改成大括號區塊，不回傳值。

## 驗證

- `npm run typecheck`、`npm test`（10 項）、`node scripts/check-layers.mjs`、`npm run format:check`：通過；`npm run lint -- --deny-warnings`：沒有任何錯誤或警告。
- `npm run build:debug` 後 `npm run test:tauri`：PASS。
- 用暫存的 Playwright 腳本走過與 0.7.22 相同的 28 個畫面，和 0.7.22 的截圖與 DOM 比對：
  - DOM 先正規化素材 ID、版號與標誌圖片路徑，28 個畫面中 27 個完全相同。剩下 1 個是已知的 Ctrl+F 後第一個字母有時漏掉。
  - 截圖差異集中在左上角標誌（現在有顯示），另外有零星幾個像素的渲染雜訊；這些畫面的 DOM 都相同。
- 真實遊戲、乾淨 Windows：未測。
