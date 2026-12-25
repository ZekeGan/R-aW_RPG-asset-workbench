<img src="docs/user/images/itch-banner.png" alt="R-aW, RPG Asset Workbench for RPG Maker MV and MZ" width="100%" />

# RPG Asset Workbench (R-aW)

English · [繁體中文](docs/user/README.zh-TW.md) · [简体中文](docs/user/README.zh-CN.md) · [日本語](docs/user/README.ja.md)

**Replace images in RPG Maker games, and switch back to the originals anytime.**

[![Support development on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20development-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

R-aW is an image replacement tool for RPG Maker MV/MZ games, running on Windows. Drop in a new image, compare it with the original, and press Apply to put it in the game. The original is backed up automatically, so you can switch back later.

## What it does

To replace an image, drop the new one on its "Drop replacement" slot. PNG, JPG and WebP all work, and R-aW converts them to the PNG the game needs.

Before you replace anything, you can compare old and new side by side, with a slider, or by flipping between them. R-aW also tells you if the size or transparency differs from the original.

If you have a lot of images, drop in the whole folder and R-aW matches the files by name. Anything it can't match, or that needs your decision, is listed separately.

## See it in action

The demos use the English interface. You can switch languages on the home screen.

### Replace an image

Drop the new image on the slot, compare old and new, then press "Review and apply".

![Drop an image on the replacement slot, check the differences, compare old and new, then review and apply to the game](docs/user/images/replace-image.gif)

### Add a game

Drop the game folder on the home screen. Once R-aW recognizes the game, it scans the images and backs up the originals.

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
2. Drag your game folder into the window, or press "Create project" and choose the folder. Once you confirm, R-aW scans the images in the game and backs up the originals.
3. Find the image you want to replace, drop the new one on its slot, and confirm the import. Then press "Review and apply" at the bottom.

For more detailed steps, where your data is kept, and how to upgrade or delete projects, see the [user guide](docs/user/GUIDE.en.md).

## Your game files are safe

Nothing in the game changes until you press "Apply". The originals R-aW backs up are never overwritten, so you can always switch back.

If R-aW finds that another program has changed the game's images, it stops instead of overwriting them.

## What is supported

- RPG Maker MV/MZ games, with unencrypted images or standard encryption. Games with custom encryption or a modified engine may not work.
- Windows x64 only.
- Static images only. GIF, APNG and animated WebP are not supported.

## License

[GNU GPL v3 or later](LICENSE), Copyright © 2026 Zeke Gan.

You are free to use, modify and share R-aW. If you distribute a modified version, you must publish its source code under the same license. This doesn't affect games you make with R-aW; you can sell them.

Official builds are completely free and published only on [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) and [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench). The R-aW name and logo are not covered by the license, so please give a modified version your own name and logo.

## Project status

The current version is **1.0.6**. Back up your game before using it. The program is unsigned, so Windows may warn about an unverified publisher when you open it.

I set the direction and do the acceptance testing; AI writes the code.

[Version notes](docs/updates/UPDATE_1.0.6.md) · [User guide](docs/user/GUIDE.en.md) · [Developer and AI documentation](docs/README.md)
