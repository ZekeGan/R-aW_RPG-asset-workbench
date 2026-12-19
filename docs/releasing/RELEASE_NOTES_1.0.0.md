# GitHub Release 說明：1.0.0（草稿，發布時整段貼上）

發布前確認：打包成品已由使用者驗收、下方 SHA-256 已填入。標題用「RPG Asset Workbench 1.0.0」，不勾 pre-release。

---

## English

R-aW replaces images in RPG Maker MV/MZ games and keeps the originals. Drop in a new image, compare it with the old one, and apply it when you're happy. You can always switch back.

**Download** `R-aW_RPG-asset-workbench-1.0.0-win-x64.zip`, extract all of it, and open `RPG Asset Workbench.exe`. Windows x64 only; it needs Microsoft Edge WebView2, which Windows 11 already has.

What's new since the Beta:

- The folder list on the left shows indent lines, so you can see how the project is laid out.
- When a folder has subfolders, the asset list splits into a section per folder. Sections can be collapsed, and "Show only this folder" jumps straight to one.
- Plainer READMEs and user guide in all four languages.

Before you start:

- Back up your game first.
- The build is unsigned, so Windows may warn about an unverified publisher. You don't need to turn off any protection; check the download against the `.sha256` file instead.
- Only static PNG goes into the game (JPG and WebP are converted). GIF, APNG and animated WebP are not supported. Custom encryption may not work.

Found a problem? Open an [issue](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues) with your R-aW, Windows and RPG Maker versions and what you did.

SHA-256: `<填入>`

## 繁體中文

R-aW 用來替換 RPG Maker MV／MZ 遊戲裡的圖片，原圖會幫你留著。把新圖拖進來，跟舊圖比一比，確定了再套用，之後隨時能換回來。

**下載** `R-aW_RPG-asset-workbench-1.0.0-win-x64.zip`，整包解壓縮後開啟 `RPG Asset Workbench.exe`。只支援 Windows x64，需要 Microsoft Edge WebView2（Windows 11 已內建）。

跟 Beta 版比，這次多了：

- 左側資料夾列表加上縮排線，專案的資料夾結構一眼就看得出來。
- 有子資料夾的資料夾，清單會依資料夾分段。段落可以收合，也可以按「只看這個資料夾」直接切過去。
- 四種語言的 README 和使用說明都重寫得更白話。

開始前：

- 請先備份遊戲。
- 程式沒有簽章，Windows 可能會跳出「未驗證的發行者」。不需要關掉任何防護，用附上的 `.sha256` 核對下載檔就好。
- 寫進遊戲的只有靜態 PNG（JPG、WebP 會自動轉換），GIF、APNG、動態 WebP 不支援；自訂加密的遊戲不一定能用。

有問題請到 [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues) 回報，寫上 R-aW、Windows、RPG Maker 的版本和你做了什麼。

## 简体中文

R-aW 用来替换 RPG Maker MV／MZ 游戏里的图片，原图会帮你留着。把新图拖进来，跟旧图比一比，确定了再应用，之后随时能换回来。

**下载** `R-aW_RPG-asset-workbench-1.0.0-win-x64.zip`，全部解压后打开 `RPG Asset Workbench.exe`。只支持 Windows x64，需要 Microsoft Edge WebView2（Windows 11 已内置）。

跟 Beta 版比，这次多了：

- 左侧文件夹列表加上缩进线，项目的文件夹结构一眼就看得出来。
- 有子文件夹的文件夹，列表会按文件夹分段。段落可以折叠，也可以点“只看这个文件夹”直接切过去。
- 四种语言的 README 和使用说明都重写得更口语。

开始前：

- 请先备份游戏。
- 程序没有签名，Windows 可能会弹出“未知发布者”提示。不需要关掉任何防护，用附带的 `.sha256` 核对下载文件就行。
- 写进游戏的只有静态 PNG（JPG、WebP 会自动转换），不支持 GIF、APNG、动态 WebP；自定义加密的游戏不一定能用。

有问题请到 [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues) 反馈，写上 R-aW、Windows、RPG Maker 的版本和你做了什么。

## 日本語

R-aW は RPG Maker MV／MZ のゲーム画像を差し替えるツールです。元の画像は残るので、いつでも戻せます。新しい画像をドロップし、元の画像と見比べて、問題なければ適用します。

`R-aW_RPG-asset-workbench-1.0.0-win-x64.zip` を**ダウンロード**し、すべて展開してから `RPG Asset Workbench.exe` を開いてください。Windows x64 専用で、Microsoft Edge WebView2 が必要です（Windows 11 には最初から入っています）。

ベータ版からの変更点：

- 左側のフォルダー一覧にインデント線が付き、プロジェクトのフォルダー構成がひと目でわかるようになりました。
- サブフォルダーのあるフォルダーでは、一覧がフォルダーごとに区切られます。区切りは折りたためるほか、「このフォルダーだけを表示」ですぐに移動できます。
- 4 言語の README と使い方ガイドを、わかりやすく書き直しました。

始める前に：

- ゲームのバックアップを取ってください。
- 署名がないため、Windows で「不明な発行元」の警告が出ることがあります。保護機能を切る必要はありません。添付の `.sha256` でダウンロードしたファイルを確認してください。
- ゲームに書き込むのは静止画の PNG だけです（JPG・WebP は自動で変換）。GIF・APNG・アニメーション WebP には対応していません。独自の暗号化をしたゲームでは動かないことがあります。

問題があれば [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues) で、R-aW・Windows・RPG Maker のバージョンと操作内容を添えてお知らせください。
