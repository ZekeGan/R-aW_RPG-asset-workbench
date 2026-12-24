# RPG Asset Workbench (R-aW)

<img src="resources/icon.png" alt="R-aW" width="96" height="96" />

English · [繁體中文](docs/user/README.zh-TW.md) · [简体中文](docs/user/README.zh-CN.md) · [日本語](docs/user/README.ja.md)

**Replace RPG Maker game images, and keep the originals.**

[![Support development on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20development-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW is an image replacement tool for RPG Maker MV/MZ games, running on Windows. Drop in a new image, check that it looks right, and the game uses it. The original is saved automatically, so you can always switch back.

## What it does

Drop an image on an asset's replacement slot to import it. PNG, JPG and WebP all work; the game always gets PNG.

Before you replace anything, you can compare old and new side by side, with a slider, or by flipping between them. If the size or transparency differs from the original, R-aW tells you.

Got a lot of images? Drop the whole folder. Files are matched by name, and anything that needs your decision is listed first.

## See it in action

The demos use the English interface; you can switch languages on the home screen.

### Drop in an image, import and apply

Drop the image on the slot, compare old and new, then press "Review and apply".

![Drop an image on the replacement slot, check the differences, compare old and new, then review and apply to the game](docs/user/images/replace-image.gif)

### Drop in a game folder to create a project

Drop the game folder on the home screen. Once R-aW recognizes the game, it scans it and saves the originals.

![Drop a game folder on the home screen; R-aW detects the game, then scans it and creates the project](docs/user/images/create-project.gif)

## Screens

<table>
<tr>
<td width="50%"><img src="docs/user/images/shot-workbench.png" alt="Workbench: browse assets by folder"><br><sub><b>Workbench</b></sub></td>
<td width="50%"><img src="docs/user/images/shot-batch.png" alt="Batch import: files matched by name"><br><sub><b>Batch import</b></sub></td>
</tr>
</table>

## Getting started

1. Download the Windows x64 ZIP from **Releases**, extract all of it, and open `RPG Asset Workbench.exe`.
2. Drag your game folder into the window, or press "Create project" and pick it. Once you confirm, R-aW scans every image in the game and saves the originals.
3. Click an asset, drop in the new image, and press "Review and apply" at the bottom.

More on using it, where data is kept, upgrading and deleting projects: see the [user guide](docs/user/GUIDE.en.md).

## Your game files are safe

Originals are never overwritten, so you can always switch back. Importing doesn't touch the game; nothing is written until you press "Apply". If another program has changed the game files, R-aW stops instead of overwriting those changes.

## What is supported

- RPG Maker MV/MZ, with unencrypted or standard encrypted images. Custom encryption or modified engines may not work.
- Windows x64.
- Static images only; GIF, APNG and animated WebP are not supported.

## License

[GNU GPL v3 or later](LICENSE), Copyright © 2026 Zeke Gan.

You can use, modify and share R-aW. If you distribute a modified version, you must publish its source code under the same license. Games you make with R-aW are yours to sell.

Official builds are free and published only on [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) and [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench). The R-aW name and logo are not covered by the license, so give a modified version its own name and logo.

## Project status

This is **1.0.5**. Back up your game before using it. The build is unsigned, so Windows may warn about an unverified publisher. Humans set the direction and do the acceptance testing; AI writes the code.

[Version notes](docs/updates/UPDATE_1.0.5.md) · [User guide](docs/user/GUIDE.en.md) · [Developer and AI documentation](docs/README.md)
