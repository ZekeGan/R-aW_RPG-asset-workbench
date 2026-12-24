# RPG Asset Workbench（R-aW）

<img src="../../resources/icon.png" alt="R-aW" width="96" height="96" />

[English](../../README.md) · 繁體中文 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

**替換 RPG Maker 遊戲圖片，原圖都幫你留著。**

[![在 Ko-fi 支持開發](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E9%96%8B%E7%99%BC-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW 是給 RPG Maker MV／MZ 用的圖片替換工具，在 Windows 上執行。把新圖拖進來，確認沒問題，遊戲裡就換成新圖了；原本的圖會自動另存一份，隨時能換回來。

## 能做什麼

把圖片拖到素材的替換格就能匯入。PNG、JPG、WebP 都可以，寫進遊戲時會統一轉成 PNG。

換之前可以先比對新舊兩張圖，看是要並排、用滑桿拉，還是來回切換。尺寸或透明度跟原圖不一樣時，工具會提醒你。

圖很多的話，直接把整個資料夾拖進來，工具會照檔名自動配對，對不上或需要你判斷的會排在最前面。

## 操作示範

示範畫面是英文介面，首頁可以切換成繁體中文。

### 拖進圖片，匯入並套用

把圖拖到替換格，比對一下新舊，再按「檢視並套用」。

![把圖片拖到替換格，確認差異、比對新舊，再檢視並套用到遊戲](images/replace-image.gif)

### 拖進資料夾，建立專案

把遊戲資料夾拖進首頁，工具認出遊戲後會掃描一遍，把原圖存起來。

![把遊戲資料夾拖進首頁，辨識遊戲並掃描建立專案](images/create-project.gif)

## 畫面一覽

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作臺：依資料夾瀏覽素材"><br><sub><b>工作臺</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量匯入：自動依檔名配對"><br><sub><b>批量匯入</b></sub></td>
</tr>
</table>

## 開始使用

1. 到 **Releases** 下載 Windows x64 的 ZIP，整包解壓縮後開啟 `RPG Asset Workbench.exe`。
2. 把遊戲資料夾拖進視窗，或按「建立專案」自己選。確認之後，工具會掃描遊戲裡所有圖片並存下原圖。
3. 點一個素材，把新圖拖進去，再按底部的「檢視並套用」。

更細的操作、資料放在哪裡、怎麼升級和刪除專案，都寫在[使用說明](GUIDE.zh-TW.md)。

## 你的遊戲檔案是安全的

原圖不會被覆寫，隨時能換回來。匯入新圖不會動到遊戲，要按「套用」才會寫進去。遊戲檔案如果被別的程式改過，工具會停下來，不會蓋掉那些變更。

## 支援範圍

- RPG Maker MV／MZ，圖片未加密或使用標準加密。自訂加密或改過引擎的遊戲不一定能用。
- Windows x64。
- 只處理靜態圖片，GIF、APNG 和動態 WebP 不支援。

## 授權

[GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

可以使用、修改和分享。散布修改版時，必須用相同的授權公開原始碼。用 R-aW 做的遊戲可以拿去賣。

官方版本免費，只在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench) 發布。R-aW 的名稱和 logo 不包含在授權內，修改版請換成自己的名稱和 logo。

## 專案狀態

目前是 **1.0.5** 版，使用前請先備份遊戲。程式沒有簽章，Windows 可能會跳出「未驗證的發行者」。專案方向與驗收由人決定，程式由 AI 開發。

[版本更新](../updates/UPDATE_1.0.5.md) · [使用說明](GUIDE.zh-TW.md) · [開發與 AI 文件](../README.md)
