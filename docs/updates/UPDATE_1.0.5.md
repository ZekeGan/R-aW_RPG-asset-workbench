# 1.0.5 更新紀錄

日期：2026-12-25

程式行為沒有變動。

## 改了什麼

- 依使用者指示，授權由 MIT + Commons Clause 改為 GPL-3.0-or-later，`LICENSE` 換成標準全文，不加自訂條款。
- 原因：使用者願意讓別人取用核心功能做成產品，但不希望有人原封不動拿去賣，讓原作看起來像盜版。Commons Clause 連前者也擋住，而且不算開源；GPL 要求散布時公開原始碼並保留版權聲明。
- 取捨：GPL 不能禁止別人販售，包括沒改過的版本。所以四語 README 另外寫明官方版本只在 GitHub 和 itch.io 免費發布，名稱和 logo 不在授權內。
- `package.json`、`package-lock.json`、`Cargo.toml`（原本只寫 MIT，與實際授權不符）、打包腳本的授權說明與推廣文案同步更新。
- 已散布的舊版維持當時的授權：0.5.11 以前為 MIT，0.5.12 至 1.0.4 為 MIT + Commons Clause。

## 驗證

- `LICENSE` 與 GitHub 提供的 GPL-3.0 標準全文比對，內容相同。
- 編進 EXE 的 crate 與打包進畫面的 4 個 npm 套件，宣告的授權都能與 GPL-3.0 併用（MIT、Apache-2.0、BSD、Zlib、Unicode-3.0、MPL-2.0 等）。
- 版號一致與文件連結檢查。未重跑測試，未重新打包。
