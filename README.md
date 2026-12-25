<img src="docs/user/images/itch-banner.png" alt="R-aW, RPG Asset Workbench for RPG Maker MV and MZ" width="100%" />

# RPG Asset Workbench (R-aW)

English · [繁體中文](docs/user/README.zh-TW.md) · [简体中文](docs/user/README.zh-CN.md) · [日本語](docs/user/README.ja.md)

**Replace images in RPG Maker games, and switch back to the originals anytime.**

[![Support development on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20development-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

I wanted to try new art in a game without risking the old, so I made R-aW.

It backs up every original image first. Then you drop in a new one, compare the two, and apply it when you like what you see. It works with RPG Maker MV and MZ games and runs on Windows.

## What it does

- Swap an image by dropping a new one on it. PNG, JPG and WebP all work; R-aW converts them to the PNG the game expects.
- Compare old and new side by side, with a slider, or by flipping between them. You'll get a heads-up if the size or transparency doesn't match.
- Got a big batch? Drop in the whole folder. Files are matched by name, and you sort out the ones that don't match.
- Changed your mind? Restore a single image or the whole game.

## See it in action

### Swap an image

Drop the new image in, check that it looks right, and press "Review and apply".

![Drop a new image on the slot, compare it with the original, and apply it to the game](docs/user/images/replace-image.gif)

### Add a game

Drop the game folder on the home screen. R-aW scans it and backs up the originals along the way.

![Drop a game folder on the home screen; R-aW scans it and creates the project](docs/user/images/create-project.gif)

## Screens

<table>
<tr>
<td width="50%"><img src="docs/user/images/shot-workbench.png" alt="Workbench: browse images by folder"><br><sub><b>Workbench</b></sub></td>
<td width="50%"><img src="docs/user/images/shot-batch.png" alt="Batch import: files matched by name"><br><sub><b>Batch import</b></sub></td>
</tr>
</table>

## Getting started

1. Get the Windows x64 ZIP from [Releases](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases), extract it, and open `RPG Asset Workbench.exe`.
2. Drag your game folder into the window, check that it's the right one, and let the scan finish.
3. Find the image you want to change, drop the new one on the slot next to it, and import it. Then press "Review and apply" at the bottom.

Everything else is in the [user guide](docs/user/GUIDE.en.md).

## Will it break my game?

R-aW doesn't touch a single game file until you press "Apply". It never overwrites the backed-up originals either, so you can still go back after applying.

If another program has changed an image in the game, R-aW stops and tells you instead of writing over it.

It only backs up images, though, not the whole game. Make your own copy before you use it for the first time.

## What it supports

- RPG Maker MV and MZ, with plain images or RPG Maker's built-in encryption. Games with other encryption or a modified engine may not work.
- Windows x64 only for now.
- Still images only. No GIF, APNG or animated WebP.

## License

R-aW is released under the [GNU GPL v3 or later](LICENSE). Copyright © 2026 Zeke Gan.

Use it, change it, share it. If you give a modified version to other people, you have to publish its source under the same license. That doesn't apply to the games you use it on; those are yours to sell.

Official builds are free, and the only places to get them are [GitHub](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases) and [itch.io](https://zeke-gan.itch.io/r-aw-rpg-asset-workbench). The license doesn't cover the R-aW name and logo, so if you release your own version, give it a different name and logo.

## Project status

The current version is **1.0.6**. It isn't signed, so Windows may warn you about an unknown publisher when you open it.

I set the direction and do the acceptance testing; AI writes the code.

[Version notes](docs/updates/UPDATE_1.0.6.md) · [User guide](docs/user/GUIDE.en.md) · [Developer and AI documentation](docs/README.md)
