<img src="images/itch-banner.png" alt="R-aW：RPG Maker MV／MZ 图片替换工具" width="100%" />

# RPG Asset Workbench（R-aW）

[English](../../README.md) · [繁體中文](README.zh-TW.md) · 简体中文 · [日本語](README.ja.md)

**帮 RPG Maker 游戏换图片，不满意随时能换回原图。**

[![在 Ko-fi 支持开发](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E5%BC%80%E5%8F%91-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

想在游戏里试试新图，又怕把旧图弄丢，所以我做了 R-aW。

它会先把游戏的原图全部备份好。你把新图拖进来，跟旧图对比一下，满意了再应用。支持 RPG Maker MV 和 MZ，在 Windows 上使用。

## 能做什么

- 换图直接拖就行，PNG、JPG、WebP 都可以，会自动转成游戏要用的 PNG。
- 新旧两张图可以并排看、拉滑块看，也可以来回切换。尺寸或透明度跟原图对不上时会提醒你。
- 要换一大批图，就把整个文件夹拖进来，按文件名自动配对，配不上的再自己选。
- 换完后悔了，可以只还原一张，也可以把整个游戏一起还原。

## 操作演示

演示用的是英文界面，在首页可以切换成简体中文。

### 换图

把新图拖进格子，看着没问题，就点“查看并应用”。

![把新图拖进格子，对比新旧，再应用到游戏](images/replace-image.gif)

### 添加游戏

把游戏文件夹拖进首页，R-aW 会扫描一遍，顺便把原图备份好。

![把游戏文件夹拖进首页，扫描后创建项目](images/create-project.gif)

## 界面

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作台：按文件夹浏览图片"><br><sub><b>工作台</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量导入：按文件名自动配对"><br><sub><b>批量导入</b></sub></td>
</tr>
</table>

## 开始使用

1. 到 [Releases](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 下载 Windows x64 的 ZIP，解压后打开 `RPG Asset Workbench.exe`。
2. 把游戏文件夹拖进窗口，确认没选错，等它扫描完。
3. 找到要换的图，把新图拖进旁边的格子，导入后点底部的“查看并应用”。

其他功能怎么用，都写在[使用说明](GUIDE.zh-CN.md)里。

## 会不会把游戏弄坏？

点“应用”之前，游戏里的文件一个都不会动。备份的原图也不会被覆盖，应用之后想反悔，照样换得回来。

要是游戏里的图被别的程序改过，R-aW 会停下来告诉你，不会直接覆盖。

不过它只备份图片，不会备份整个游戏。第一次用之前，最好还是自己先备份一份。

## 支持范围

- RPG Maker MV、MZ。图片没加密，或者用的是 RPG Maker 自带的加密，都没问题。用了其他加密方式，或者改过引擎的游戏，就不一定能用了。
- 目前只有 Windows x64 版。
- 只能换静态图片，GIF、APNG 和动态 WebP 都不行。

## 许可证

R-aW 采用 [GNU GPL v3 或更新版本](../../LICENSE)，Copyright © 2026 Zeke Gan。

你可以随意使用、修改、分享。要是把改过的版本发给别人用，源代码也得用同样的许可证公开。用 R-aW 换过图的游戏不受影响，拿去卖也没问题。

官方版本免费，只发布在 [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) 和 [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench)。R-aW 这个名字和 logo 不在许可范围内，改过的版本请另外起名、换掉 logo。

## 项目状态

当前版本是 **1.0.6**。程序没有签名，打开时 Windows 可能会提示“未知发布者”。

方向和验收由我决定，代码由 AI 写。

[版本更新](../updates/UPDATE_1.0.6.md) · [使用说明](GUIDE.zh-CN.md) · [开发与 AI 文档](../README.md)
