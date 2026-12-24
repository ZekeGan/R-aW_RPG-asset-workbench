# RPG Asset Workbench（R-aW）

<img src="../../resources/icon.png" alt="R-aW" width="96" height="96" />

[English](../../README.md) · [繁體中文](README.zh-TW.md) · 简体中文 · [日本語](README.ja.md)

**替换 RPG Maker 游戏图片，原图都帮你留着。**

[![在 Ko-fi 支持开发](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E5%BC%80%E5%8F%91-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW 是给 RPG Maker MV／MZ 用的图片替换工具，在 Windows 上运行。把新图拖进来，确认没问题，游戏里就换成新图了；原来的图会自动另存一份，随时能换回来。

## 能做什么

把图片拖到素材的替换格就能导入。PNG、JPG、WebP 都可以，写进游戏时会统一转成 PNG。

换之前可以先对比新旧两张图，并排看、用滑块拉，或者来回切换都行。尺寸或透明度跟原图不一样时，工具会提醒你。

图多的话，直接把整个文件夹拖进来，工具会按文件名自动配对，对不上或需要你判断的会排在最前面。

## 操作演示

演示画面是英文界面，首页可以切换成简体中文。

### 拖进图片，导入并应用

把图拖到替换格，对比一下新旧，再点“检视并应用”。

![把图片拖到替换格，确认差异、对比新旧，再检视并应用到游戏](images/replace-image.gif)

### 拖进文件夹，创建项目

把游戏文件夹拖进首页，工具识别出游戏后会扫描一遍，把原图存起来。

![把游戏文件夹拖进首页，识别游戏并扫描创建项目](images/create-project.gif)

## 画面一览

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作台：按文件夹浏览素材"><br><sub><b>工作台</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量导入：自动按文件名配对"><br><sub><b>批量导入</b></sub></td>
</tr>
</table>

## 开始使用

1. 到 **Releases** 下载 Windows x64 的 ZIP，全部解压后打开 `RPG Asset Workbench.exe`。
2. 把游戏文件夹拖进窗口，或者点“建立项目”自己选。确认之后，工具会扫描游戏里所有图片并存下原图。
3. 点一个素材，把新图拖进去，再点底部的“检视并应用”。

更细的操作、数据存在哪里、怎么升级和删除项目，都写在[使用说明](GUIDE.zh-CN.md)里。

## 你的游戏文件是安全的

原图不会被覆盖，随时能换回来。导入新图不会动到游戏，要点“应用”才会写进去。游戏文件如果被别的程序改过，工具会停下来，不会覆盖那些改动。

## 支持范围

- RPG Maker MV／MZ，图片未加密或使用标准加密。自定义加密或改过引擎的游戏不一定能用。
- Windows x64。
- 只处理静态图片，不支持 GIF、APNG 和动态 WebP。

## 许可

[GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

可以使用、修改和分享。分发修改版时，必须用相同的许可公开源代码。用 R-aW 做的游戏可以拿去卖。

官方版本免费，只在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench) 发布。R-aW 的名称和 logo 不包含在许可内，修改版请换成自己的名称和 logo。

## 项目状态

目前是 **1.0.5** 版，使用前请先备份游戏。程序没有签名，Windows 可能会弹出“未知发布者”的提示。项目方向和验收由人决定，代码由 AI 编写。

[版本更新](../updates/UPDATE_1.0.5.md) · [使用说明](GUIDE.zh-CN.md) · [开发与 AI 文档](../README.md)
