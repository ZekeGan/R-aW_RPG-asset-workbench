<img src="images/itch-banner.png" alt="R-aW：RPG Maker MV／MZ 圖片替換工具" width="100%" />

# RPG Asset Workbench（R-aW）

[English](../../README.md) · 繁體中文 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

**幫 RPG Maker 遊戲換圖片，不滿意隨時能換回原圖。**

[![在 Ko-fi 支持開發](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E9%96%8B%E7%99%BC-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

我想在遊戲裡試試新圖，又怕把舊圖弄丟，所以做了 R-aW。

它會先把遊戲的原圖全部備份好。你把新圖拖進來，跟舊圖比一比，滿意了再套用。支援 RPG Maker MV 和 MZ，在 Windows 上使用。

## 能做什麼

- 換圖用拖的就好，PNG、JPG、WebP 都收，會自動轉成遊戲吃的 PNG。
- 新舊兩張圖可以並排看、拉滑桿看，或來回切換。尺寸、透明度跟原圖不一樣時會提醒你。
- 要換一大批圖，就把整個資料夾拖進來，照檔名自動配對，配不到的再自己選。
- 換完後悔了，可以只還原一張，也可以整個遊戲一起還原。

## 操作示範

錄影用的是英文介面，在首頁可以切換成繁體中文。

### 換圖

把新圖拖進格子，看過沒問題，按「檢視並套用」。

![把新圖拖進格子，比對新舊，再套用到遊戲](images/replace-image.gif)

### 加入遊戲

把遊戲資料夾拖進首頁，R-aW 會掃描一遍，順便把原圖備份起來。

![把遊戲資料夾拖進首頁，掃描後建立專案](images/create-project.gif)

## 畫面

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作臺：依資料夾瀏覽圖片"><br><sub><b>工作臺</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量匯入：照檔名自動配對"><br><sub><b>批量匯入</b></sub></td>
</tr>
</table>

## 開始使用

1. 到 [Releases](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 下載 Windows x64 的 ZIP，解壓縮後打開 `RPG Asset Workbench.exe`。
2. 把遊戲資料夾拖進視窗，確認沒選錯，等它掃描完。
3. 找到要換的圖，把新圖拖進旁邊的格子，匯入後按底部的「檢視並套用」。

其他功能怎麼用，都寫在[使用說明](GUIDE.zh-TW.md)裡。

## 會不會弄壞遊戲？

按下「套用」之前，遊戲裡的檔案一個都不會動。備份的原圖也不會被蓋掉，套用之後想反悔，一樣換得回來。

要是遊戲裡的圖被別的程式改過，R-aW 會停下來告訴你，不會直接蓋過去。

不過它只備份圖片，不會備份整個遊戲。第一次用之前，還是先自己備份一份比較保險。

## 支援範圍

- RPG Maker MV、MZ。圖片沒加密，或是用 RPG Maker 內建的加密，都沒問題。用其他方式加密，或引擎改過的遊戲，就不一定能用。
- 目前只有 Windows x64 版。
- 只能換靜態圖片，GIF、APNG 和會動的 WebP 都不行。

## 授權

R-aW 採用 [GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

你可以隨意使用、修改、分享。如果把改過的版本給別人用，原始碼也要用同樣的授權公開。用 R-aW 換過圖的遊戲不受影響，要拿去賣也可以。

官方版本免費，只放在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench)。R-aW 這個名字和 logo 不包含在授權裡，改過的版本請另外取名、換掉 logo。

## 專案狀態

目前版本是 **1.0.6**。程式沒有簽章，打開時 Windows 可能會跳出「未驗證的發行者」。

方向和驗收由我決定，程式由 AI 寫。

[版本更新](../updates/UPDATE_1.0.6.md) · [使用說明](GUIDE.zh-TW.md) · [開發與 AI 文件](../README.md)
