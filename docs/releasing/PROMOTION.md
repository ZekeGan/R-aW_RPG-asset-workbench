# 推廣文案草稿（1.0.0）

給使用者自己貼上與發布的草稿，不會自動送出。`<itch 網址>` 等角括號內容發布前換成真的。

發布順序：GitHub Release 與 itch.io 同一天上線 → itch 發 devlog → 再到各社群發文。沒有下載連結前不要先宣傳。

截圖、GIF、影片只用自己的示範遊戲（Moonlit Archive）或自己有權使用的素材。別人的遊戲就算免費下載，美術仍屬於原作者，公開展示前要先取得同意。 README 的兩段 GIF 錄的是第三方遊戲，使用者 2026-12-19 表示已取得該遊戲作者授權，可以用於宣傳。

---

## itch.io 頁面

- **Classification**：Tools
- **Kind of project**：Downloadable
- **Pricing**：No payment required，或 Donate（自由付費）；Ko-fi 贊助不會解鎖功能，這點兩邊一致
- **Tags**：`rpg-maker`、`rpgmaker-mz`、`rpgmaker-mv`、`modding`、`translation`、`tool`、`windows`
- **Short description**：Replace RPG Maker MV/MZ game images, and keep the originals.
- **上傳檔案**：`R-aW_RPG-asset-workbench-1.0.0-win-x64.zip`，平台勾 Windows
- **封面與橫幅**：`docs/user/images/itch-cover.png`、`itch-banner.png`

### 頁面描述（英文為主，下面附中日文短版）

> Replace images in RPG Maker MV/MZ games without losing the originals.
>
> Drop a new image on an asset, compare it with the old one, and apply it when it looks right. R-aW keeps a copy of every original, so you can always switch back.
>
> - Compare old and new side by side, with a slider, or by flipping between them
> - Drop a whole folder and files are matched by name
> - Importing never touches the game; only "Apply" writes to it
> - If another program changed a game file, R-aW stops instead of overwriting it
> - English, Traditional Chinese, Simplified Chinese and Japanese
>
> Good for fixing up your own game's art, or for translators who need to swap out images with text on them.
>
> **Requirements:** Windows x64 with Microsoft Edge WebView2 (Windows 11 has it). Back up your game first. The build is unsigned, so Windows may show an "unverified publisher" warning.
>
> **Free and open source** (GPL-3.0). You can sell games you make with it. Official builds are published only here and on GitHub.
>
> Source code and bug reports: https://github.com/ZekeGan/R-aW_RPG-asset-workbench
>
> ---
>
> **繁體中文**：替換 RPG Maker MV／MZ 遊戲圖片，原圖都幫你留著。拖進新圖、比對新舊、確定了再套用，隨時能換回來。介面有繁中、簡中、英文、日文。
>
> **简体中文**：替换 RPG Maker MV／MZ 游戏图片，原图都帮你留着。拖进新图、对比新旧、确定了再应用，随时能换回来。界面有简中、繁中、英文、日文。
>
> **日本語**：RPG Maker MV／MZ のゲーム画像を差し替えても、元画像はそのまま残ります。新しい画像をドロップして見比べ、問題なければ適用。いつでも元に戻せます。日本語 UI 対応。

### 上線當天的 devlog

> **R-aW 1.0 is out**
>
> R-aW is a small Windows tool for swapping images in RPG Maker MV/MZ games. It started as something I needed myself: replace a picture, see the difference, and be able to undo it without digging through backups.
>
> 1.0 adds a folder tree with indent lines and lets the asset list split a folder into sections you can collapse. It's free, and the source is on GitHub.
>
> If something doesn't work with your game, tell me on GitHub Issues or in the comments here.

（「started as something I needed myself」這句請照你的實際情況改，不是的話就刪掉。）

---

## 社群發文

每篇都附一張 GIF（拖進來 → 比對 → 套用 → 還原），30 秒內最好。

### Reddit r/RPGMaker（英文）

> **I made a free tool for replacing images in MV/MZ games without losing the originals**
>
> R-aW lets you drop a new image onto any asset in your game, compare it with the old one, and apply it. It keeps every original, so you can switch back anytime, and it won't write to the game until you press Apply.
>
> It also handles a whole folder at once (files matched by name), which helps if you're translating a game and have a pile of images with text to replace.
>
> Windows only, free, UI in EN/中文/日本語.
> itch.io: <itch 網址>
> GitHub: https://github.com/ZekeGan/R-aW_RPG-asset-workbench
>
> Feedback welcome, especially if it doesn't detect your game.

先看版規：有些版只允許在固定的分享串或標了 flair 的貼文裡發自己的作品。

### RPG Maker 官方論壇（英文）

發在工具或資源分享的版塊，內容用上面 Reddit 那篇，標題可以改成「[Tool] R-aW 1.0 – replace game images and keep the originals (MV/MZ, free)」。

### 巴哈姆特 RPG Maker 板（繁中）

> **【工具】免費的 RPG Maker MV／MZ 換圖工具，原圖會自動保留**
>
> 做了一個小工具 R-aW，專門用來換遊戲裡的圖片。把新圖拖到素材上，跟原圖並排或用滑桿比對，確定了再按套用，原圖一直都在，隨時能換回來。按套用之前不會動到遊戲檔案。
>
> 也可以整個資料夾拖進去，照檔名自動配對。做漢化時要換一堆有文字的圖，應該會省不少事。
>
> 只支援 Windows，免費，介面有繁中。
> 下載：<itch 網址>
> 原始碼：https://github.com/ZekeGan/R-aW_RPG-asset-workbench
>
> 有遊戲認不出來或用起來卡卡的，歡迎留言告訴我。

### 簡中社群（例如 66RPG 等 RPG Maker 論壇）

> **【工具】免费的 RPG Maker MV／MZ 换图工具，原图会自动保留**
>
> 做了一个小工具 R-aW，专门用来换游戏里的图片。把新图拖到素材上，跟原图并排或用滑块对比，确定了再点应用，原图一直都在，随时能换回来。点应用之前不会动游戏文件。
>
> 也可以整个文件夹拖进去，按文件名自动配对。做汉化要换一堆带字的图时，应该能省不少事。
>
> 只支持 Windows，免费，界面有简体中文。
> 下载：<itch 網址>
> 源码：https://github.com/ZekeGan/R-aW_RPG-asset-workbench
>
> 有游戏识别不出来或者用着不顺手，欢迎留言告诉我。

### X（日文）

> RPG Maker MV／MZ のゲーム画像を差し替える無料ツール「R-aW」を公開しました。
> 新しい画像をドロップ → 元画像と見比べ → 適用。元画像は残るので、いつでも戻せます。
> フォルダーごとの一括差し替えにも対応。Windows 版、日本語 UI あり。
> <itch 網址>
> #RPGツクールMZ #RPGツクールMV #ツクール

X 一篇最多 140 個全形字，貼之前算一下長度；放不下就拿掉第三行。

---

## 發布前還缺的素材

- [x] 用新介面重拍 `shot-workbench.png`、`shot-batch.png`（1.0.1，示範遊戲 Moonlit Archive，英文介面）。
- [x] 示範 GIF：沿用 README 原本的兩段 GIF（有滑鼠拖曳）。畫面中的第三方遊戲，使用者 2026-12-19 表示已取得作者授權，可以放在 itch 頁面與社群貼文。用示範遊戲錄的版本另存在 `docs/user/images/unused/`，目前不使用。
- [ ] itch 頁面網址出來後，回頭換掉本文的 `<itch 網址>`。
