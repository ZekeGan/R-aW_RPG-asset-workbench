# R-aW user guide

[Back to README](../../README.md)

## Download and run

Download the Windows x64 ZIP from this repository's **Releases** page (not the "Source code" one). Extract all of it and open `RPG Asset Workbench.exe`; don't take the EXE out on its own.

## Replacing images

1. Back up the game yourself first. Press "Create project" and choose the game folder, or drag the folder onto the home screen.
2. Wait for the first scan to finish; the images it finds become the originals. If you cancel or it fails, just create the project again.
3. Click an asset in the workbench. The inspector on the right lets you compare old and new, upload, switch versions and export.
4. Drop a single image on the asset's replacement slot. For several, drop them all at once or use "Batch import", and R-aW pairs them up.
5. A replaced image is pending at first, and "Undo" takes it back if you got it wrong. When you're ready, press "Review and apply" at the bottom and untick anything you don't want written.
6. To put an image that is already in the game back to its original, press "Restore this one to the original" in the inspector, or choose "Restore game…" in the ⋯ menu.

When you click a folder that has subfolders, the list is split into a section per folder. Click a section heading to collapse it and see only what you need; the arrow at the right of a heading shows just that folder.

The numbers next to folders in the left column: yellow is pending, green is in the game, grey is the total.

## Data, upgrades and deletion

- Tool data is kept in `%APPDATA%\R-aW RPG Asset Workbench`, not in the program folder. Please don't change files in there by hand.
- Before upgrading, close R-aW, back up the game and the tool data, and extract the new version into a separate folder. If your projects are missing after an upgrade, don't recreate or delete them; report the problem.
- Deleted projects go to "Recently deleted" below the project list and can be restored for 30 days. Deleting a project doesn't put the original images back in the game; if you want the originals, restore first, then delete.
- Projects in "Recently deleted" still take up disk space. To clear them now, press "Delete permanently".

## Image formats and limits

- The game only ever gets static PNG; JPG and WebP are converted to PNG automatically. GIF, APNG and animated WebP are not supported.
- Files can be up to 32 MiB, and images up to about 16.8 million pixels (about 33.5 million when replacing, after you confirm).
- If the game location can't be reached, you can still view your data, but nothing can be written until it's back.
