# R-aW user guide

[Back to README](../../README.md)

## Download

Download the Windows x64 ZIP from this repository's **Releases** page.

## First-time setup

1. Make your own backup of the game.
2. Drag the game folder onto the home screen, or press "Create project" and choose the folder.
3. Once you confirm, R-aW scans the game and backs up every image in it. This backup is what you go back to when you want an original again. If you cancel or the scan fails, just create the project again.

## Replace one image

1. Find the image in the list and drop the new one on its "Drop replacement" slot. You can also click the image and press "Upload replacement" in the inspector on the right to choose a file. When you confirm the import, R-aW asks you to accept any differences in size or format first.
2. The image is now marked "Pending", and the game hasn't changed yet. Click the image to compare old and new in the inspector. If you picked the wrong file, press "Undo".
3. When everything is ready, press "Review and apply" at the bottom. Untick anything you don't want to change yet, then press "Apply N" to write the new images to the game.

You can import several versions of the same image and switch between them in the inspector. You can also export images from there.

## Replace many images at once

Drop all the new images in together, or press "Batch import" and choose the image folder. Files with the same name as an image in the game are matched automatically. If there is no match, or several images in the game share that name and R-aW can't tell which one you mean, you choose the image yourself.

You can import the matched images first; the rest stay in the list for you to finish. As with a single image, nothing is written to the game until you press "Review and apply".

## Go back to the originals

Click the image and press "Restore this one to the original" in the inspector. To restore many images at once, choose "Restore game…" in the ⋯ menu.

## Browse folders

Click a folder on the left to see the images in it. If it has subfolders, the list is split into sections: click a heading to collapse that section, or the arrow to its right to show only that folder.

The numbers next to a folder count its images: yellow is pending, green is already in the game, and grey is the total.

## Delete a project

Deleting a project leaves the game's images as they are now. If you want the originals back, restore them first, then delete the project.

Deleted projects move to "Recently deleted" at the bottom of the home screen. You can restore them for 30 days; after that they are permanently deleted. Until then they still take up disk space, so press "Delete permanently" if you want to clear them right away. That also removes the originals R-aW backed up, and they can't be recovered.

## Data and upgrades

R-aW keeps its data in `%APPDATA%\R-aW RPG Asset Workbench`, separate from the program folder. Please don't change the files in there yourself.

Before upgrading, close R-aW and back up both the game and that data folder, then extract the new version into a different folder. If your projects are missing after an upgrade, don't recreate or delete anything; report the problem.

## Image formats and limits

- You can import PNG, JPG and WebP. Images are always written to the game as PNG. GIF, APNG and animated WebP are not supported.
- Files can be up to 32 MiB, and images up to about 16.8 million pixels. A replacement image can go up to about 33.5 million pixels if you confirm it.
- If the game folder can't be found (for example, an external drive is unplugged), you can still view the project, but you can't apply or restore until the folder is back.
