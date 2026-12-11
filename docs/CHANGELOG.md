# 版本索引

每個版本一行摘要，細節在各自的 `updates/UPDATE_<版號>.md`（打包腳本依此檔名收錄更新紀錄，檔案不合併、不改名）。驗證結果以 [測試報告](releasing/TEST_REPORT.md) 為準；歷史 PASS 不代表新版通過。

| 版本 | 日期 | 摘要 | 細節 |
| --- | --- | --- | --- |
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
