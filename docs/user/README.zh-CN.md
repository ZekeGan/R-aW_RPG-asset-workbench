# RPG Asset Workbench（R-aW）

<img src="../../resources/icon.png" alt="R-aW" width="96" height="96" />

[English](../../README.md) · [繁體中文](README.zh-TW.md) · 简体中文 · [日本語](README.ja.md)

**替换 RPG Maker 游戏图片，原图都帮你留着。**

[![在 Ko-fi 支持开发](https://img.shields.io/badge/Ko--fi-%E6%94%AF%E6%8C%81%E5%BC%80%E5%8F%91-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

适用于 Windows 的 RPG Maker MV／MZ 图片替换工具。把新图拖进来、确认，游戏就会换上新图；每张图的原图都会自动保存。

## 功能

- **拖拽替换**：把图片拖到素材的替换格就完成导入，支持 PNG、JPG、WebP（写入游戏时一律转成 PNG）。
- **新旧对比**：并排、滑杆、切换三种方式对比原图与新图，尺寸或透明度不同时会提醒。
- **批量导入**：一次拖进整个文件夹，自动按文件名配对，只把需要你决定的排在前面。

## 操作演示

演示画面为英文界面，可在首页切换成简体中文。

### 拖进图片，导入并应用

拖到替换格 → 对比新旧 → 检视并应用。

![把图片拖到替换格，确认差异、对比新旧，再检视并应用到游戏](images/replace-image.gif)

### 拖进文件夹，创建项目

拖进游戏文件夹 → 识别游戏 → 扫描并保存原图。

![把游戏文件夹拖进首页，识别游戏并扫描创建项目](images/create-project.gif)

## 画面一览

<table>
<tr>
<td width="50%"><img src="images/shot-workbench.png" alt="工作台：按文件夹浏览素材"><br><sub><b>工作台</b></sub></td>
<td width="50%"><img src="images/shot-batch.png" alt="批量导入：自动按文件名配对"><br><sub><b>批量导入</b></sub></td>
</tr>
</table>

## 开始使用

1. 到 **Releases** 下载 Windows x64 ZIP（正式发布前还没有下载文件），**整个解压**后打开 `RPG Asset Workbench.exe`。
2. 把游戏文件夹拖进窗口（或点“创建项目”选择文件夹），确认后工具会扫描所有图片并保存原图。
3. 点选素材、拖进新图，点底部的“检视并应用”。

详细操作、数据存放位置、升级与删除项目，请看[使用说明](GUIDE.zh-CN.md)。

## 三个安全承诺

1. **原图不会被覆盖。** 创建项目时保存的原图是还原的依据。
2. **导入不等于写入游戏。** 只有点“应用”或“还原”才会动到游戏文件。
3. **游戏文件被别的程序改过时，停止写入。** 不会盖掉你不知道的变更。

## 支持范围

- RPG Maker MV／MZ，未加密或标准加密的图片。自定义加密或修改过的引擎不保证支持。
- Windows x64。
- 只处理静态图片：GIF、APNG、动态 WebP 不支持。

## 许可

[MIT License with the Commons Clause](../../LICENSE)，Copyright © 2026 Zeke Gan。

- ✅ 可以免费使用、修改本工具。
- ✅ 可以用 R-aW 制作并销售商业游戏。
- ❌ 不可销售本工具，或销售以本工具为主要价值的产品、服务；更名或更换 LOGO 也一样。

0.5.11（含）以前的版本继续使用纯 MIT。第三方组件与游戏素材各自保留原本的许可。

R-aW 免费提供；赞助（[Ko-fi](https://ko-fi.com/zekegan)）不会解锁任何功能，也不影响许可。

## 反馈问题

请到仓库的 [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues)，附上 R-aW、Windows 与 RPG Maker 的版本、复现步骤和截图。请遮盖个人路径，不要上传私人游戏、加密密钥或未经授权的素材。

## 项目状态

当前源码版本为 **0.8.0-beta.1**，是 Beta 测试版：供试用与反馈问题，尚未发布 1.0。使用前请先备份游戏；此版本未签名，Windows 可能显示“未验证的发布者”，并需要 Microsoft Edge WebView2（Windows 11 已内置）。由人主导方向、需求与验收，AI 负责软件开发。

[版本更新](../updates/UPDATE_0.8.0-beta.1.md) · [使用说明](GUIDE.zh-CN.md) · [开发与 AI 文档](../README.md)
