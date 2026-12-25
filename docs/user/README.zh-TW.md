# RPG Asset Workbench（R-aW）

<img src="../../resources/icon.png" alt="R-aW" width="96" height="96" />

[English](../../README.md) · 繁體中文 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

**幫 RPG Maker 遊戲換圖片，不滿意隨時能換回原圖。**

[![在 Ko-fi 支持開發](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E9%96%8B%E7%99%BC-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW 是給 RPG Maker MV／MZ 用的圖片替換工具，在 Windows 上執行。把新圖拖進來，和原圖比對過、按下套用，遊戲裡的圖就換好了。原圖會自動備份，之後想換回來也可以。

## 能做什麼

想換哪張圖，就把新圖拖到那張圖的「拖入替換圖」格子裡。PNG、JPG、WebP 都可以用，R-aW 會自動轉成遊戲需要的 PNG。

換之前可以先比對新舊兩張圖：並排、用滑桿拉，或來回切換。如果新圖的尺寸或透明度和原圖不同，R-aW 也會提醒你。

如果要換的圖很多，可以把整個資料夾一起拖進來，R-aW 會依檔名自動配對。配不起來或需要你決定的圖，會另外列出來讓你處理。

## 操作示範

示範用的是英文介面，你可以在首頁切換成繁體中文。

### 換一張圖

把新圖拖進格子，比對新舊之後，按「檢視並套用」。

![把新圖拖進格子，確認差異、比對新舊，再檢視並套用到遊戲](images/replace-image.gif)

### 加入一款遊戲

把遊戲資料夾拖進首頁。R-aW 認出遊戲後，會掃描裡面的圖片，並把原圖備份起來。

![把遊戲資料夾拖進首頁，辨識遊戲並掃描建立專案](images/create-project.gif)

## 畫面一覽

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作臺：依資料夾瀏覽素材"><br><sub><b>工作臺</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量匯入：自動依檔名配對"><br><sub><b>批量匯入</b></sub></td>
</tr>
</table>

## 開始使用

1. 到 **Releases** 下載 Windows x64 的 ZIP，全部解壓縮後，開啟 `RPG Asset Workbench.exe`。
2. 把遊戲資料夾拖進視窗，或按「建立專案」選擇資料夾。確認之後，R-aW 會掃描遊戲裡的圖片，並備份原圖。
3. 找到想換的圖，把新圖拖進它的格子，確認匯入後，再按底部的「檢視並套用」。

想知道更詳細的操作方式、資料存放的位置，或怎麼升級和刪除專案，請看[使用說明](GUIDE.zh-TW.md)。

## 你的遊戲檔案是安全的

在你按下「套用」之前，遊戲檔案都不會有任何變動。R-aW 備份的原圖也不會被覆寫，所以隨時都能換回來。

如果 R-aW 發現遊戲裡的圖片被其他程式改過，會先停下來，不會直接蓋過去。

## 支援範圍

- 支援 RPG Maker MV／MZ 遊戲，圖片沒有加密或使用標準加密都可以。如果遊戲用了自訂加密，或改過引擎，就不一定能用。
- 只有 Windows x64 版本。
- 只能替換靜態圖片，不支援 GIF、APNG 和動態 WebP。

## 授權

[GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

你可以自由使用、修改和分享 R-aW。如果要散布修改過的版本，必須以相同的授權公開原始碼。用 R-aW 做的遊戲不受影響，可以拿去販售。

官方版本完全免費，只在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench) 發布。R-aW 的名稱和 logo 不在授權範圍內，所以修改過的版本請換上你自己的名稱和 logo。

## 專案狀態

目前可以下載的版本是 1.0.0。這份說明隨原始碼更新到 **1.0.6**，程式功能和 1.0.0 相同。

使用前請先備份遊戲。因為程式沒有簽章，開啟時 Windows 可能會顯示「未驗證的發行者」。

方向和驗收由我決定，程式由 AI 寫。

[版本更新](../updates/UPDATE_1.0.6.md) · [使用說明](GUIDE.zh-TW.md) · [開發與 AI 文件](../README.md)
