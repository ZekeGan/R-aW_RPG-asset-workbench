## English

**This is a Beta test release** for people who want to try it and report problems. It has not been through a full acceptance on a clean Windows install or on many real games. Do not use it on a project you have not backed up.

RPG Asset Workbench (R-aW) is an image-asset workbench for RPG Maker MV / MZ on Windows x64: it keeps the original images, stores replacement versions, groups, batch matching, and applies or restores only after an explicit confirmation. The UI is available in Traditional Chinese, Simplified Chinese, English and Japanese.

How to use: download the ZIP, extract it completely, and run `RPG Asset Workbench.exe`. No Node.js needed. See `Documentation/README.md` in the ZIP.

- **Back up your game first.** Applying writes images into the game, and permanently deleting a project removes its backups and restore ability.
- Needs Microsoft Edge WebView2 (built into Windows 11, usually present on updated Windows 10; not bundled).
- **Not code-signed**, so Windows may show an "unverified publisher" prompt. You do not need to, and should not, turn off any security protection; check the download against the attached `.sha256`.
- Only static PNG is written to the game (imported JPG / WebP are converted); 32 MiB per file; 16,777,216 pixels normally, 33,554,432 hard limit for confirmed replacements and batch imports.
- Custom encryption and platforms other than Windows x64 are not guaranteed to work.

Report problems in [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues) with the R-aW, Windows and RPG Maker versions, steps and screenshots. Redact personal paths; do not upload private games, encryption keys or assets you may not share.

## 繁體中文

**這是 Beta 測試版**，給想試用並回報問題的人。尚未經過乾淨 Windows 與多款真實遊戲的完整驗收，不建議用在沒有備份的專案。

RPG Asset Workbench（R-aW）是 Windows x64 的 RPG Maker MV／MZ 圖片素材工作臺：保存固定原圖、替換版本、群組、批量配對，明確確認後才套用或還原。介面有繁中、簡中、英文、日文。

使用方式：下載 ZIP，完整解壓後執行 `RPG Asset Workbench.exe`，不需另外安裝 Node.js。詳細操作見 ZIP 內 `Documentation/README.md`。

- **使用前請先備份遊戲。** 套用會寫入遊戲圖片，永久刪除專案會失去備份與還原能力。
- 需要 Microsoft Edge WebView2（Windows 11 已內建，更新過的 Windows 10 通常也有；ZIP 不含）。
- **沒有簽章**，Windows 可能顯示「未驗證的發行者」。不需要也不應該停用任何安全防護；可用附上的 `.sha256` 核對下載檔。
- 寫入遊戲一律是靜態 PNG（匯入的 JPG／WebP 會轉成 PNG），單檔 32 MiB；一般像素上限 16,777,216，經確認的替換與批量匯入硬上限 33,554,432。
- 自訂加密與非 Windows x64 不保證相容。

回報問題請到 [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues)，附上 R-aW、Windows 與 RPG Maker 版本、重現步驟與截圖；請遮蔽個人路徑，不要上傳私人遊戲、加密金鑰或無權分享的素材。
