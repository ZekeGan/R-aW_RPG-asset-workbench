<img src="images/itch-banner.png" alt="R-aW：RPG Maker MV／MZ 图片替换工具" width="100%" />

# RPG Asset Workbench（R-aW）

[English](../../README.md) · [繁體中文](README.zh-TW.md) · 简体中文 · [日本語](README.ja.md)

**帮 RPG Maker 游戏换图片，不满意随时能换回原图。**

[![在 Ko-fi 支持开发](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E5%BC%80%E5%8F%91-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW 是给 RPG Maker MV／MZ 用的图片替换工具，在 Windows 上运行。把新图拖进来，和原图对比过、点击应用，游戏里的图就换好了。原图会自动备份，之后想换回来也可以。

## 能做什么

想换哪张图，就把新图拖到那张图的“拖入替换图”格子里。PNG、JPG、WebP 都可以用，R-aW 会自动转成游戏需要的 PNG。

换之前可以先对比新旧两张图：并排、用滑块拉，或来回切换。如果新图的尺寸或透明度和原图不同，R-aW 也会提醒你。

如果要换的图很多，可以把整个文件夹一起拖进来，R-aW 会按文件名自动配对。配不上或需要你决定的图，会另外列出来让你处理。

## 操作演示

演示用的是英文界面，你可以在首页切换成简体中文。

### 换一张图

把新图拖进格子，对比新旧之后，点“检视并应用”。

![把图片拖到替换格，确认差异、对比新旧，再检视并应用到游戏](images/replace-image.gif)

### 加入一款游戏

把游戏文件夹拖进首页。R-aW 认出游戏后，会扫描里面的图片，并把原图备份起来。

![把游戏文件夹拖进首页，识别游戏并扫描创建项目](images/create-project.gif)

## 画面一览

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作台：按文件夹浏览素材"><br><sub><b>工作台</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量导入：自动按文件名配对"><br><sub><b>批量导入</b></sub></td>
</tr>
</table>

## 开始使用

1. 到 **Releases** 下载 Windows x64 的 ZIP，全部解压后，打开 `RPG Asset Workbench.exe`。
2. 把游戏文件夹拖进窗口，或者点“建立项目”选择文件夹。确认之后，R-aW 会扫描游戏里的图片，并备份原图。
3. 找到想换的图，把新图拖进它的格子，确认导入后，再点底部的“检视并应用”。

想知道更详细的操作方法、数据存放的位置，或者怎么升级和删除项目，请看[使用说明](GUIDE.zh-CN.md)。

## 你的游戏文件是安全的

在你点击“应用”之前，游戏文件都不会有任何变动。R-aW 备份的原图也不会被覆盖，所以随时都能换回来。

如果 R-aW 发现游戏里的图片被其他程序改过，会先停下来，不会直接覆盖。

## 支持范围

- 支持 RPG Maker MV／MZ 游戏，图片没有加密或使用标准加密都可以。如果游戏用了自定义加密，或者改过引擎，就不一定能用。
- 只有 Windows x64 版本。
- 只能替换静态图片，不支持 GIF、APNG 和动态 WebP。

## 许可

[GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

你可以自由使用、修改和分享 R-aW。如果要分发修改过的版本，必须以相同的许可公开源代码。用 R-aW 做的游戏不受影响，可以拿去销售。

官方版本完全免费，只在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench) 发布。R-aW 的名称和 logo 不在许可范围内，所以修改过的版本请换上你自己的名称和 logo。

## 项目状态

目前的版本是 **1.0.6**，使用前请先备份游戏。因为程序没有签名，打开时 Windows 可能会显示“未知发布者”。

方向和验收由我决定，代码由 AI 写。

[版本更新](../updates/UPDATE_1.0.6.md) · [使用说明](GUIDE.zh-CN.md) · [开发与 AI 文档](../README.md)
