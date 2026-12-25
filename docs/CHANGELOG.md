# 版本索引

每個版本一行摘要，細節在各自的 `updates/UPDATE_<版號>.md`（打包腳本依此檔名收錄更新紀錄，檔案不合併、不改名）。驗證結果以 [測試報告](releasing/TEST_REPORT.md) 為準；歷史 PASS 不代表新版通過。

## 未發布

- 四語 README 和使用說明整份重寫，各語言照當地平常的說法寫，不逐句翻譯。
- 四語 README 最上方改放橫幅，取代小圖示；打包時一併收進 ZIP。
- 簡中介面改用大陸慣用說法，例如「检视并应用」改成「查看并应用」、「复原」改成「撤销」、「搜寻档名」改成「搜索文件名」；簡中 README 和使用說明的按鈕名稱同步更新。
- GitHub 新增問題回報與功能建議範本（英、繁中、簡中、日文）。
- 升版規則改為只有要發布時才升版。

## 已完成的版本

1.0.6 以前每個修改批次都會升版，所以下表有些版本沒有對外發布；對外發布的版本以 [GitHub Releases](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 為準。

| 版本 | 日期 | 摘要 | 細節 |
| --- | --- | --- | --- |
| 1.0.6 | 2026-12-25 | 四語 README 和使用說明改寫得更通順，使用說明改為依情境分段 | [UPDATE](updates/UPDATE_1.0.6.md) |
| 1.0.5 | 2026-12-25 | 授權改為 GPL-3.0-or-later；四語 README 寫明官方發布處，以及名稱和 logo 不在授權內 | [UPDATE](updates/UPDATE_1.0.5.md) |
| 1.0.4 | 2026-12-24 | 移除 git 歷史中 AI 工具的共同作者署名，之後的 commit 也不再加；文件引用的 commit 雜湊隨之更新 | [UPDATE](updates/UPDATE_1.0.4.md) |
| 1.0.3 | 2026-12-19 | 推廣文案記下：README 兩段 GIF 中的第三方遊戲已取得作者授權，可用於宣傳 | [UPDATE](updates/UPDATE_1.0.3.md) |
| 1.0.2 | 2026-12-19 | README 的兩段 GIF 換回原本有滑鼠拖曳的版本；示範遊戲錄的 GIF 另存在 images/unused，不使用 | [UPDATE](updates/UPDATE_1.0.2.md) |
| 1.0.1 | 2026-12-19 | README 預覽圖與兩段 GIF 用新介面和程式繪製的示範遊戲重拍；記下 1.0.0 的驗收與發布 | [UPDATE](updates/UPDATE_1.0.1.md) |
| 1.0.0 | 2026-12-19 | 版號升為 1.0.0，四語 README 拿掉「測試版」；補齊簡中介面缺的 15 個繁轉簡字；新增四語 Release 說明與推廣文案草稿 | [UPDATE](updates/UPDATE_1.0.0.md) |
| 0.8.0-beta.3 | 2026-12-19 | 四語 README 與使用說明改寫成各語言的口語、精簡；左側資料夾樹加縮排線、箭頭常顯；選資料夾時清單依子資料夾分段，可收合、可「只看這個資料夾」 | [UPDATE](updates/UPDATE_0.8.0-beta.3.md) |
| 0.8.0-beta.2 | 2026-12-15 | 資料夾自動改名為 `%APPDATA%\R-aW RPG Asset Workbench`；清掉 Electron 版留下的快取；「最近刪除」顯示總大小並可全部永久刪除 | [UPDATE](updates/UPDATE_0.8.0-beta.2.md) |
| 0.8.0-beta.1 | 2026-12-12 | 第一個 Beta 測試版：版號改為 0.8.0-beta.1，四語 README 標明 Beta，新增 Beta 版 Release 說明草稿；程式碼與 0.7.27 相同 | [UPDATE](updates/UPDATE_0.8.0-beta.1.md) |
| 0.7.27 | 2026-12-12 | 移除最外層 1 px 方形外框：視窗被系統裁成圓角後，外框的四角會被切掉 | [UPDATE](updates/UPDATE_0.7.27.md) |
| 0.7.26 | 2026-12-12 | 刪除 common.module.css 中沒有元件使用的 45 個 class（1003 → 347 行），畫面不變 | [UPDATE](updates/UPDATE_0.7.26.md) |
| 0.7.25 | 2026-12-12 | 拆開 common／layout 兩個大 CSS 檔：只屬於一個元件的樣式搬到元件旁的 *.module.css，跨功能共用的留在 styles；468 條規則前後一致，畫面不變 | [UPDATE](updates/UPDATE_0.7.25.md) |
| 0.7.24 | 2026-12-12 | Prettier 改為不寫行尾分號並重新排版；打包結果與改動前逐位元組相同 | [UPDATE](updates/UPDATE_0.7.24.md) |
| 0.7.23 | 2026-12-12 | oxlint 改用 React＋TypeScript 通用規則組合並處理所有警告，提交前有警告也擋；修正 0.7.21 搬檔後標題列標誌不顯示 | [UPDATE](updates/UPDATE_0.7.23.md) |
| 0.7.22 | 2026-12-12 | 拆開 1525 行的 Workbench.tsx：頁面共用狀態留在 Workbench，開啟中專案的狀態與動作移到 useWorkspace，輪詢與重複邏輯改成自訂 hook，畫面拆成元件；畫面與行為不變 | [UPDATE](updates/UPDATE_0.7.22.md) |
| 0.7.21 | 2026-12-12 | src/ 依功能分資料夾（app、features、shared、styles），只搬檔案與改 import，行為不變 | [UPDATE](updates/UPDATE_0.7.21.md) |
| 0.7.20 | 2026-12-12 | 元件裡的 CSS 模組名字 s／l 改成 common／layout，刪除沒人引用的 style.module.css；只改名字，行為不變 | [UPDATE](updates/UPDATE_0.7.20.md) |
| 0.7.19 | 2026-12-12 | 前端呼叫後端改用 import { api }，不再掛在全域 window；只改寫法，行為不變 | [UPDATE](updates/UPDATE_0.7.19.md) |
| 0.7.18 | 2026-12-12 | 新增 oxlint（React hooks 規則）：rules-of-hooks 違反會擋提交，其餘 18 條警告留待拆分 Workbench；只改工具設定 | [UPDATE](updates/UPDATE_0.7.18.md) |
| 0.7.17 | 2026-12-12 | 全專案統一排版：Prettier（TS／CSS／JSON）與 rustfmt（Rust）跑過一次，提交前 hook 開始檢查排版；只改排版，行為不變 | [UPDATE](updates/UPDATE_0.7.17.md) |
| 0.7.16 | 2026-12-12 | 修正批量匯入除第一列外都停在「檢查中…」：配對檢查改為排隊等候，不再與縮圖讀取搶鎖而失敗；檢查失敗時顯示在該列 | [UPDATE](updates/UPDATE_0.7.16.md) |
| 0.7.15 | 2026-12-12 | 四語 README 改成短版（功能、操作示範、畫面一覽、開始使用、安全承諾），細節搬到各語言使用說明；新增示範 GIF、截圖與 itch.io 封面／橫幅素材 | [UPDATE](updates/UPDATE_0.7.15.md) |
| 0.7.14 | 2026-12-11 | 刪除專案先移到「最近刪除」，30 天內可還原，到期自動永久刪除；資料庫第一次使用時才升到第 2 版 | [UPDATE](updates/UPDATE_0.7.14.md) |
| 0.7.13 | 2026-12-11 | 掃描進度改成進度條與「已處理 / 總數」，只顯示在建立專案頁與重新掃描對話框；取消掃描不再跟著檔名移動 | [UPDATE](updates/UPDATE_0.7.13.md) |
| 0.7.12 | 2026-12-11 | 建立專案頁精簡：拿掉「未修改遊戲」提示與重複的返回按鈕，只留「取消」（Esc 同效），掃描中同一顆變成「取消掃描」 | [UPDATE](updates/UPDATE_0.7.12.md) |
| 0.7.11 | 2026-12-11 | 拖放遊戲資料夾建立專案：拖曳中先辨識並提示放開的結果，已有專案的遊戲直接開啟，空白首頁有拖放提示框 | [UPDATE](updates/UPDATE_0.7.11.md) |
| 0.7.10 | 2026-12-11 | 掃描全有全無：建立專案或重新掃描時取消／失敗不留下新增資料，當機留下的半成品啟動時清掉；拿掉繼續掃描，舊版未完成專案提示刪除後重建 | [UPDATE](updates/UPDATE_0.7.10.md) |
| 0.7.9 | 2026-12-11 | 新增 ROADMAP：掃描全有全無（已同意、待排程）與替換 PNG 以外素材（長期構想）；修正 0.7.8 升版造成的 6 份文件亂碼 | [UPDATE](updates/UPDATE_0.7.9.md) |
| 0.7.8 | 2026-12-11 | 標題列不斷行、窄視窗依序收合，點 logo 回首頁；字符全換 SVG 圖示；素材列與面板精簡；左側欄可拉寬，資料夾顯示待套用（黃）與遊戲中（綠）數字 | [UPDATE](updates/UPDATE_0.7.8.md) |
| 0.7.7 | 2026-12-11 | 掃描加速約 6 倍（1,000 張：36.2 → 5.8 秒）：多執行緒讀檔、解碼與備份，資料庫批次提交，去掉重複 hash；原圖寫入磁碟的保證不變 | [UPDATE](updates/UPDATE_0.7.7.md) |
| 0.7.6 | 2026-12-11 | 介面改版（DESIGN 批次 A–E）：無外框視窗、三欄加右側檢視面板、底部托盤部分套用、可復原動作改用提示條、批量配對選擇器、鍵盤操作、用詞與說明精簡；批次匯入可分次完成 | [UPDATE](updates/UPDATE_0.7.6.md) |
| 0.7.5 | 2026-12-11 | 後端支援部分套用：只寫入選取的待套用素材，未選取者不動；外部變更與恢復機制不變 | [UPDATE](updates/UPDATE_0.7.5.md) |
| 0.7.4 | 2026-12-11 | DESIGN 加入無外框視窗與自訂標題列（拖動、雙擊最大化、三顆視窗按鈕），排進批次 B | [UPDATE](updates/UPDATE_0.7.4.md) |
| 0.7.3 | 2026-12-11 | 新增介面設計 DESIGN.md（右側檢視面板、可復原動作改用提示條、底部托盤部分套用、批量配對選擇器、用詞與說明精簡），AGENTS 改以 DESIGN 取代 Mockup 為準 | [UPDATE](updates/UPDATE_0.7.3.md) |
| 0.7.2 | 2026-12-11 | 原始交接包與原規格收進 `docs/baseline/`（內容不變，manifest 保留舊路徑），更新現行文件連結、prettier 與 pre-commit 排除路徑 | [UPDATE](updates/UPDATE_0.7.2.md) |
| 0.7.1 | 2026-12-11 | 修正 main 測試失敗：Tauri UI 測試改用 `node:zlib` 產生 PNG（sharp 已移除），Rust 訊息檢查支援 CRLF 工作目錄 | [UPDATE](updates/UPDATE_0.7.1.md) |
| 0.7.0 | 2026-12-11 | 移除 Electron（Tauri 驗收通過後）：刪除 TS 後端、preload、Electron 打包與測試及 6 個依賴；前端整理成 `src/`＋`src/i18n/`；指令改為 dev／build／pack；分層檢查與文件改寫 | [UPDATE](updates/UPDATE_0.7.0.md) |
| 0.6.0-rust.13 | 2026-12-11 | 移除 Electron 第 1 階段：Tauri 版單一執行個體（資料夾檔案鎖）、`pack:tauri` 免安裝 ZIP 與 SHA-256、由 cargo metadata 產生的第三方授權清單（247 crate，無 GPL／LGPL） | [UPDATE](updates/UPDATE_0.6.0-rust.13.md) |
| 0.6.0-rust.12 | 2026-12-11 | 匯入接受 JPG／WebP 並轉成 PNG（套用 EXIF 方向，差異列出格式轉換）；GIF、APNG、動態 WebP、副檔名不符仍拒絕。Rust 與 TS 兩版同步，新增 image 依賴 | [UPDATE](updates/UPDATE_0.6.0-rust.12.md) |
| 0.6.0-rust.11 | 2026-12-11 | 縮圖載入加速：畫面端快取、預覽不再完整解壓檢查、預覽移到鎖外限量平行、dev 版依賴最佳化（第一次進入 11.4 秒 → 1.5 秒，返回列表約 14 秒 → 2 毫秒） | [UPDATE_0.6.0-rust.11](updates/UPDATE_0.6.0-rust.11.md) |
| 0.6.0-rust.10 | 2026-12-11 | rust-rewrite 合併進 main；文件改為單一分支寫法（Electron 與 Tauri 並存，驗收前 Electron 為發行對象） | [UPDATE_0.6.0-rust.10](updates/UPDATE_0.6.0-rust.10.md) |
| 0.6.0-rust.9 | 2026-12-11 | （rust-rewrite 分支）合併 main 的改名與文件分類整理；Rust 文件搬進 architecture、releasing、updates，檢查腳本改用新路徑 | [UPDATE_0.6.0-rust.9](updates/UPDATE_0.6.0-rust.9.md) |
| 0.6.0-rust.8 | 2026-12-11 | （rust-rewrite 分支）提交前 hook（typecheck、分層、版號、文件連結）與唯讀遊戲辨識工具 raw-detect | [UPDATE_0.6.0-rust.8](updates/UPDATE_0.6.0-rust.8.md) |
| 0.6.0-rust.7 | 2026-12-11 | （rust-rewrite 分支）舊資料相容樣本（TS 與 Rust 共用答案）、Rust 訊息翻譯檢查、Playwright 經 CDP 的 Tauri 介面測試 | [UPDATE_0.6.0-rust.7](updates/UPDATE_0.6.0-rust.7.md) |
| 0.6.0-rust.6 | 2026-12-11 | （rust-rewrite 分支）新增 Tauri 版驗收清單（文件，無程式變更） | [UPDATE_0.6.0-rust.6](updates/UPDATE_0.6.0-rust.6.md) |
| 0.6.0-rust.5 | 2026-12-11 | （rust-rewrite 分支）Rust 第五階段：Tauri 外殼（43 個指令、對話框、縮圖、拖放、關閉保護），前端雙外殼共用；專案改名 R-aW_RPG-asset-workbench | [UPDATE_0.6.0-rust.5](updates/UPDATE_0.6.0-rust.5.md) |
| 0.6.0-rust.4 | 2026-12-11 | （rust-rewrite 分支）Rust 第四階段：儲存故障鎖、建立專案候選、批量配對匯入、匯出 | [UPDATE_0.6.0-rust.4](updates/UPDATE_0.6.0-rust.4.md) |
| 0.6.0-rust.3 | 2026-12-11 | （rust-rewrite 分支）Rust 第三階段：遊戲辨識、首次掃描／確認續掃／重新連結、版本匯入與選用、套用／還原與中斷恢復 | [UPDATE_0.6.0-rust.3](updates/UPDATE_0.6.0-rust.3.md) |
| 0.6.0-rust.2 | 2026-12-11 | （rust-rewrite 分支）Rust 第二階段：model、目錄查詢、groups、projects（改名、封面、永久刪除） | [UPDATE_0.6.0-rust.2](updates/UPDATE_0.6.0-rust.2.md) |
| 0.6.0-rust.1 | 2026-12-11 | （rust-rewrite 分支）Rust 重寫第一階段：raw-core 移植 codec／png／fs／store，資料表共用 SQL，跨語言一致性測試 | [UPDATE_0.6.0-rust.1](updates/UPDATE_0.6.0-rust.1.md) |
| 0.5.19 | 2026-12-11 | 文件分類整理：docs 分為 architecture、releasing、updates、history，入口改為 docs/README.md；打包腳本改從 docs/updates 取更新紀錄 | [UPDATE_0.5.19](updates/UPDATE_0.5.19.md) |
| 0.5.18 | 2026-12-11 | 專案改名 R-aW_RPG-asset-workbench（套件名稱、appId、發行 ZIP 檔名），固定原資料夾避免舊資料失聯，規格移至 docs/spec-v1.0.0 | [UPDATE_0.5.18](updates/UPDATE_0.5.18.md) |
| 0.5.17 | 2026-12-11 | 移除未使用的 ProjectDeletion、已完成計畫文件與舊驗收腳本（無功能變更） | [UPDATE_0.5.17](updates/UPDATE_0.5.17.md) |
| 0.5.16 | 2026-12-11 | 掃描與批量預檢改為只驗證不產生縮圖、CRC 改用內建 zlib、路徑比對改 Map／Set；首次掃描約快 2.7 倍 | [UPDATE_0.5.16](updates/UPDATE_0.5.16.md) |
| 0.5.15 | 2026-12-11 | 主程序分層為 core／infra／ipc，資料表集中定義，IPC 參數宣告式驗證，移除 PoC 通道並合併重複程式（無功能變更） | [UPDATE_0.5.15](updates/UPDATE_0.5.15.md) |
| 0.5.14 | 2026-11-07 | 修正同目錄混留 MV／MZ 核心時無法辨識遊戲；依標準啟動引用消除歧義 | [UPDATE_0.5.14](updates/UPDATE_0.5.14.md) |
| 0.5.13 | 2026-11-05 | 四語 README 重整閱讀路徑，加入共用英文實機展示圖與安全替換流程圖 | [UPDATE_0.5.13](updates/UPDATE_0.5.13.md) |
| 0.5.12 | 2026-11-01 | 授權改為 MIT + Commons Clause（禁止販售軟體，含換 LOGO 轉售） | [UPDATE_0.5.12](updates/UPDATE_0.5.12.md) |
| 0.5.11 | 2026-11-01 | 四語 README 加註「人類主導專案、AI 負責程式開發」 | [UPDATE_0.5.11](updates/UPDATE_0.5.11.md) |
| 0.5.10 | 2026-11-01 | 根目錄 README 改為預設英文；繁中移至 docs/user/README.zh-TW.md | [UPDATE_0.5.10](updates/UPDATE_0.5.10.md) |
| 0.5.9 | 2026-11-01 | 修正 AGENTS.md 的下一版號與推送狀態（無程式變更） | [UPDATE_0.5.9](updates/UPDATE_0.5.9.md) |
| 0.5.8 | 2026-11-01 | 去除交接包內約 9 MB 重複副本；截圖輸出列入 .gitignore；新增 .gitattributes | [UPDATE_0.5.8](updates/UPDATE_0.5.8.md) |
| 0.5.7 | 2026-11-01 | 移除 `docs/evidence` 內 40 張測試截圖（約 4.3 MB），文字紀錄保留 | [UPDATE_0.5.7](updates/UPDATE_0.5.7.md) |
| 0.5.6 | 2026-11-01 | 文件整理：精簡 AGENTS、版本索引、INDEX 快速路徑（無程式變更） | [UPDATE_0.5.6](updates/UPDATE_0.5.6.md) |
| 0.5.5 | 2026-10-25 | 確認新增／續掃後，視窗立即顯示旋轉圖示與「掃描中…」並停用按鈕 | [UPDATE_0.5.5](updates/UPDATE_0.5.5.md) |
| 0.5.4 | 2026-10-25 | `pack:zip` 改用 .NET SHA-256，修正無 `Get-FileHash` 時校驗失敗 | [UPDATE_0.5.4](updates/UPDATE_0.5.4.md) |
| 0.5.3 | 2026-10-25 | 發行候選準備：四語說明、MIT、第三方聲明、ZIP 打包 | [UPDATE_0.5.3](updates/UPDATE_0.5.3.md) |
| 0.5.2 | 2026-10-25 | 套用方案 02 圖示（PNG／ICO、Header、視窗、EXE） | [UPDATE_0.5.2](updates/UPDATE_0.5.2.md) |
| 0.5.1 | 2026-10-25 | 群組改名、歷史窄視窗排版、預覽頂端對齊、首頁語言圖示 | [UPDATE_0.5.1](updates/UPDATE_0.5.1.md) |
| 0.5.0 | 2026-10-25 | 核心功能（回原圖、續掃、批量配對）、專案管理、四語介面與品牌 | [UPDATE_0.5.0](updates/UPDATE_0.5.0.md) |
| 0.4.0 | 2026-10-23 | MVP 開發測試版，Mockup 對齊 | [UPDATE_0.4.0](updates/UPDATE_0.4.0.md) |
| 0.3.0 | 2026-10-22 | MVP 開發測試版 | [UPDATE_0.3.0](updates/UPDATE_0.3.0.md) |

## 0.5.0 的詳細設計記錄

- [核心開發](history/DEVELOPMENT_0.5.md)：回原圖待套用、重新連結與離線提示、續掃、批量配對。
- [專案管理與工作臺](history/DEVELOPMENT_NEXT.md)：封面／改名／刪除、群組選圖、側欄、全視窗預覽。
- [四語與拖放](history/DEVELOPMENT_LANGUAGES.md)：四語介面、單張拖放確認、多張批量分流、大圖匯入。
- [需求與決策紀錄](history/NEXT_REQUESTS.md)：各需求的確認狀態；已完成項以對應版本為準。
