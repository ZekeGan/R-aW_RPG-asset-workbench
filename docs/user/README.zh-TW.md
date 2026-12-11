# RPG Asset Workbench（R-aW）

<img src="../../resources/icon.png" alt="R-aW" width="96" height="96" />

[English](../../README.md) · 繁體中文 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

**替換 RPG Maker 遊戲圖片，原圖都幫你留著。**

[![在 Ko-fi 支持開發](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E9%96%8B%E7%99%BC-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

適用於 Windows 的 RPG Maker MV／MZ 圖片替換工具。把新圖拖進來、確認，遊戲就會換上新圖；每張圖的原圖都會自動保存。

## 功能

- **拖曳替換**：把圖片拖到素材的替換格就完成匯入，支援 PNG、JPG、WebP（寫入遊戲時一律轉成 PNG）。
- **新舊比對**：並排、滑桿、切換三種方式比對原圖與新圖，尺寸或透明度不同時會提醒。
- **批量匯入**：一次拖進一整個資料夾，自動依檔名配對，只把需要你決定的排在前面。

## 操作示範

示範畫面為英文介面，可在首頁切換成繁體中文。

### 拖進圖片，匯入並套用

拖到替換格 → 比對新舊 → 檢視並套用。

![把圖片拖到替換格，確認差異、比對新舊，再檢視並套用到遊戲](images/replace-image.gif)

### 拖進資料夾，建立專案

拖進遊戲資料夾 → 辨識遊戲 → 掃描並保存原圖。

![把遊戲資料夾拖進首頁，辨識遊戲並掃描建立專案](images/create-project.gif)

## 畫面一覽

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作臺：依資料夾瀏覽素材"><br><sub><b>工作臺</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量匯入：自動依檔名配對"><br><sub><b>批量匯入</b></sub></td>
</tr>
</table>

## 開始使用

1. 到 **Releases** 下載 Windows x64 ZIP（正式發布前還沒有下載檔），**整個解壓縮**後開啟 `RPG Asset Workbench.exe`。
2. 把遊戲資料夾拖進視窗（或按「建立專案」選擇資料夾），確認後工具會掃描所有圖片並保存原圖。
3. 點選素材、拖進新圖，按底部的「檢視並套用」。

詳細操作、資料存放位置、升級與刪除專案，請看[使用說明](GUIDE.zh-TW.md)。

## 三個安全承諾

1. **原圖不會被覆寫。** 建立專案時保存的原圖是還原的依據。
2. **匯入不等於寫入遊戲。** 只有按「套用」或「還原」才會動到遊戲檔案。
3. **遊戲檔案被別的程式改過時，停止寫入。** 不會蓋掉你不知道的變更。

## 支援範圍

- RPG Maker MV／MZ，未加密或標準加密的圖片。自訂加密或修改過的引擎不保證支援。
- Windows x64。
- 只處理靜態圖片：GIF、APNG、動態 WebP 不支援。

## 授權

[MIT License with the Commons Clause](../../LICENSE)，Copyright © 2026 Zeke Gan。

- ✅ 可以免費使用、修改本工具。
- ✅ 可以用 R-aW 製作並販售商業遊戲。
- ❌ 不可販售本工具，或販售以本工具為主要價值的產品、服務；改名或換 LOGO 也一樣。

0.5.11（含）以前的版本維持純 MIT。第三方元件與遊戲素材各自保留原本的授權。

R-aW 免費提供；贊助（[Ko-fi](https://ko-fi.com/zekegan)）不會解鎖任何功能，也不影響授權。

## 回報問題

請到儲存庫的 Issues，附上 R-aW、Windows 與 RPG Maker 的版本、重現步驟和截圖。請遮蔽個人路徑，不要上傳私人遊戲、加密金鑰或沒有授權的素材。

## 專案狀態

目前原始碼版本為 **0.8.0-beta.1**，是 Beta 測試版：供試用與回報問題，尚未發布 1.0。使用前請先備份遊戲；此版本未簽章，Windows 可能顯示「未驗證的發行者」，並需要 Microsoft Edge WebView2（Windows 11 已內建）。由人主導方向、需求與驗收，AI 負責軟體開發。

[版本更新](../updates/UPDATE_0.8.0-beta.1.md) · [使用說明](GUIDE.zh-TW.md) · [開發與 AI 文件](../README.md)
