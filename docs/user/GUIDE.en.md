# R-aW user guide

[Back to README](../../README.md)

## Download and run

When a package is available, download the Windows x64 ZIP from this repository's **Releases** page. GitHub's "Source code" ZIP is not a runnable application. If no release asset is listed, a download package is not yet available.

Extract the **entire ZIP** into a writable folder and open `RPG Asset Workbench.exe`. Keep all accompanying files; do not move only the EXE or run it inside the ZIP. The packaged application does not require a separate Node.js installation.

## The replacement workflow

1. Back up the game independently and create the project from a trusted, unmodified copy: press "Create project" and choose the folder, or drag the game folder onto the home page. While you drag, a hint says what dropping will do; dropping `Game.exe` or any file inside the game also finds the game.
2. Let the first scan finish. That scan becomes the fixed original baseline; cancelling (or a failed scan) creates no project at all, so you can simply start again.
3. Browse or search the workbench. Click an asset to open it in the inspector on the right: compare (side by side, slider or flip), upload, switch versions and export. Click a preview to see it full size.
4. Drop one image onto an asset's replacement slot, or drop several (or use **Batch import**): files are paired automatically and only the ones that need a decision are listed first.
5. Switching versions only stages the change, and the notice that follows can undo it. The tray at the bottom counts pending changes; **Review and apply** lists them, lets you untick any, and writes only what you apply.
6. Choosing the original also stages a change. To put an asset already in the game back to its original, use **Restore this one to the original** in the inspector or **Restore game…** in the ⋯ menu.

The numbers next to each folder in the left column: yellow is pending, green is in the game, grey is the total.

The home-screen language control switches between English, Traditional Chinese, Simplified Chinese, and Japanese. Project settings provide naming, cover images, and location relinking. Custom groups can be renamed and their memberships changed without deleting image data.

## Data, upgrades, and deletion

- Tool data is stored in the Windows user's application data directory, not entirely beside the EXE. Moving or deleting the extracted application folder does not move or erase managed project data.
- Before upgrading, close R-aW and back up both the game and the complete tool data directory. Extract the new version into a separate folder. If existing projects are missing after an upgrade, stop and report the issue instead of recreating or deleting them.
- **Deleting a project moves it to "Recently deleted" below the project list, where it can be restored for 30 days; after that it is deleted permanently.** Permanently deleting a project removes its tool-managed original backups, replacement versions, and recovery history. Game files stay in their current state; deletion does not restore them. Restore and verify originals first if that is your intent.
- **Projects in "Recently deleted" still use disk space**; the total is shown next to the heading. To free it now, use "Delete permanently" or "Delete all permanently". The tool keeps its data in `%APPDATA%\R-aW RPG Asset Workbench`; do not rename that folder or delete files in it by hand.
- Removing a custom group or a member only removes classification links. Cancelling a pending change is different from deleting a version. Originals and deployed versions cannot be deleted individually.

## Image formats and limits

- The game only receives static PNG. JPG and WebP imports are converted to PNG (EXIF rotation applied; JPG has no transparency, shown as a difference to accept). GIF, APNG, animated WebP and files whose content does not match the extension are rejected. Maximum file size: 32 MiB.
- Normal image limit: 16,777,216 pixels. Replacement and batch imports may continue after confirmation up to 33,554,432 pixels; original scans and project covers keep the normal limit.
- Saved project data remains viewable when the game is offline, but writes are disabled until the location is valid again.
- Windows x64 is the current target. The minimum supported Windows version and ARM64 have not been validated.
- After a failed operation, follow the recovery prompt and retain backups and error details.
