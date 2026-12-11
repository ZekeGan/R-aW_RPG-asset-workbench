# RPG Asset Workbench (R-aW)

<img src="resources/icon.png" alt="R-aW" width="96" height="96" />

English · [繁體中文](docs/user/README.zh-TW.md) · [简体中文](docs/user/README.zh-CN.md) · [日本語](docs/user/README.ja.md)

**Replace RPG Maker game images, and keep the originals.**

[![Support development on Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20development-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/zekegan)

A Windows tool for RPG Maker MV/MZ images. Drop in a new image, check it, and the game gets it; every original image is saved automatically.

## Features

- **Drag and drop replacement**: drop an image on an asset's replacement slot. PNG, JPG and WebP are accepted; the game always receives PNG.
- **Compare old and new**: side by side, slider or flip. You are warned when size or transparency differs.
- **Batch import**: drop a whole folder. Files are matched by name, and only the ones that need your decision are listed first.

## See it in action

The demos use the English interface; the language can be switched on the home screen.

### Drop in an image, import and apply

Drop on the slot → compare → review and apply.

![Drop an image on the replacement slot, check the differences, compare old and new, then review and apply to the game](docs/user/images/replace-image.gif)

### Drop in a game folder to create a project

Drop the game folder → game detected → scan and save the originals.

![Drop a game folder on the home screen; R-aW detects the game, then scans it and creates the project](docs/user/images/create-project.gif)

## Screens

<table>
<tr>
<td width="50%"><img src="docs/user/images/shot-workbench.png" alt="Workbench: browse assets by folder"><br><sub><b>Workbench</b></sub></td>
<td width="50%"><img src="docs/user/images/shot-batch.png" alt="Batch import: files matched by name"><br><sub><b>Batch import</b></sub></td>
</tr>
</table>

## Getting started

1. Download the Windows x64 ZIP from **Releases** (there is no download until the first release), extract the **entire ZIP**, and open `RPG Asset Workbench.exe`.
2. Drag your game folder into the window (or press "Create project"). R-aW scans every image and saves the originals.
3. Click an asset, drop in a new image, then press "Review and apply" at the bottom.

For details, data location, upgrading and deleting projects, see the [user guide](docs/user/GUIDE.en.md).

## Three promises

1. **Originals are never overwritten.** The originals saved when the project is created are the basis for restoring.
2. **Importing is not writing.** The game is only touched when you press Apply or Restore.
3. **Writes stop if another program changed the game files.** R-aW will not overwrite changes you do not know about.

## What is supported

- RPG Maker MV/MZ with unencrypted or standard encrypted images. Custom encryption or modified engines are not guaranteed.
- Windows x64.
- Static images only: GIF, APNG and animated WebP are not supported.

## License

[MIT License with the Commons Clause](LICENSE), Copyright © 2026 Zeke Gan.

- ✅ Free to use and modify.
- ✅ You may use R-aW to make and sell commercial games.
- ❌ You may not sell R-aW, or a paid product or service whose main value is R-aW; renaming it or changing the logo does not change that.

Versions through 0.5.11 remain under plain MIT. Third-party components and game assets keep their own licenses.

R-aW is free; sponsoring ([Ko-fi](https://ko-fi.com/zekegan)) unlocks nothing and does not change the license.

## Reporting problems

Please use this repository's [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues). Include the R-aW, Windows and RPG Maker versions, reproduction steps and screenshots. Redact personal paths, and do not upload private games, encryption keys or assets you are not authorized to share.

## Project status

The current source version is **0.8.0-beta.1**, a Beta test release: it is meant for trying out and reporting problems, and Version 1.0 has not been released. Back up your game before using it, the build is unsigned so Windows may show an unverified-publisher prompt, and it needs Microsoft Edge WebView2 (built into Windows 11). Humans lead the direction, requirements and acceptance; AI handles software development.

[Version notes](docs/updates/UPDATE_0.8.0-beta.1.md) · [User guide](docs/user/GUIDE.en.md) · [Developer and AI documentation](docs/README.md)
