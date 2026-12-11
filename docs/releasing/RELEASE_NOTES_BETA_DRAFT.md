# GitHub Release 草稿：0.8.0-beta.1（尚未發布）

這是 Beta 測試版的 Release 說明草稿，發布時在 GitHub 勾選 **Set as a pre-release**，Tag 用 `v0.8.0-beta.1`。正式版（1.0.0）的流程模板在 [RELEASE_NOTES_DRAFT](RELEASE_NOTES_DRAFT.md)，這裡不取代它。

## 擬定說明

**這是 Beta 測試版**：給想試用並回報問題的人。尚未經過乾淨 Windows 與多款真實遊戲的完整驗收，不建議用在沒有備份的專案。

RPG Asset Workbench 是 Windows x64 的 RPG Maker MV／MZ 圖片素材工作臺：保存固定原圖、替換版本、群組、批量配對、明確確認後套用與還原，介面有繁中、簡中、英文、日文。

使用方式：下載 ZIP，完整解壓後執行 `RPG Asset Workbench.exe`，不需另外安裝 Node.js。詳細操作見 ZIP 內 `Documentation/README.md`。

請先知道：

- **使用前備份遊戲。** 套用會寫入遊戲圖片，永久刪除專案會失去備份與還原能力。
- 需要 Microsoft Edge WebView2。Windows 11 已內建，更新過的 Windows 10 通常也有；ZIP 不含 WebView2。
- 目前**沒有簽章**，Windows 可能顯示「未驗證的發行者」。不需要也不應該為此停用任何安全防護；可用附上的 `.sha256` 核對下載檔。
- 寫入遊戲一律是靜態 PNG（匯入的 JPG／WebP 會轉成 PNG），單檔 32 MiB；一般像素上限 16,777,216，經確認的替換與批量匯入硬上限 33,554,432。
- 自訂加密與非 Windows x64 不保證相容。

回報問題請到本倉庫的 Issues，附上 R-aW、Windows 與 RPG Maker 版本、重現步驟與截圖；請遮蔽個人路徑，不要上傳私人遊戲、加密金鑰或無權分享的素材。

## 發布前要補的事實

下列由使用者驗收後填入，沒有結果就不寫：

- 驗收過的 Windows 版本與遊戲引擎版本。
- ZIP 的 SHA-256（以最終打包為準）。
- 已知未解決的問題。

## 使用者手動操作

確認工作目錄乾淨、目前 commit 就是打包驗收的那一版：

```powershell
git status
git tag -a v0.8.0-beta.1 -m "RPG Asset Workbench 0.8.0-beta.1 (Beta)"
git push origin HEAD
git push origin v0.8.0-beta.1
```

```powershell
gh release create v0.8.0-beta.1 release/R-aW_RPG-asset-workbench-0.8.0-beta.1-win-x64.zip release/R-aW_RPG-asset-workbench-0.8.0-beta.1-win-x64.zip.sha256 --prerelease --title "RPG Asset Workbench 0.8.0-beta.1 (Beta)" --notes-file docs/releasing/RELEASE_NOTES_BETA.md
```

最終版是 [RELEASE_NOTES_BETA](RELEASE_NOTES_BETA.md)（0.8.0-beta.1 發布時使用，沒有填驗收過的 Windows 版本，因為沒有逐項紀錄）。發布後從 Release 頁重新下載 ZIP，核對 SHA-256 並確認能啟動。以上指令未執行。
