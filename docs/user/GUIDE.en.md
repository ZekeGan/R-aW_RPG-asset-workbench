# R-aW user guide

[Back to README](../../README.md)

## Download

Get the Windows x64 ZIP from [Releases](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/releases).

## First-time setup

1. Back up the whole game yourself. R-aW only backs up images.
2. Drop the game folder on the home screen, or press "Create project" and pick it.
3. Check that it's the right game and start the scan. R-aW backs up every image it finds, and that backup is what you restore from later.

If you cancel halfway or something goes wrong, no harm done. Just create the project again.

## Swap one image

Find the image in the list, drop the new one on the "Drop replacement" slot to its right, and press "Confirm import". If you'd rather not drag, click the image and press "Upload replacement" in the panel on the right.

If the size or transparency doesn't match the original, R-aW asks whether that's OK first.

The image is now marked "Pending", and the game hasn't changed yet. Compare old and new in the right panel. Wrong file? Press "Undo".

When you're ready, press "Review and apply" at the bottom. You'll see every image that's about to change. Untick the ones you want to leave for later, then press "Apply N". That's when the images actually go into the game.

You can import several versions of an image, switch between them in the right panel, and export them from there too.

## Swap a lot of images

Drop the images in all together, or press "Batch import" and pick a folder. Files with the same name as a game image are matched for you. If there's no match, or several images share the name, pick the right one yourself.

You can import the matched ones now and deal with the rest afterwards. Either way, nothing goes into the game until you press "Review and apply".

## Go back to the original

Click the image and press "Restore this one to the original" in the right panel.

To restore a lot of images, open the ⋯ menu at the top, choose "Restore game…", and tick the ones you want back.

## Find images by folder

Click a folder on the left to list only what's inside it. If it has subfolders, the list is split into sections. Click a heading to fold that section, or the arrow next to it to see just that folder.

The numbers beside each folder are image counts: yellow is pending, green is already in the game, grey is everything.

## Delete a project

Deleting a project doesn't put the original images back in the game. If you want them back, restore first, then delete.

Deleted projects stay in "Recently deleted" at the bottom of the home screen for 30 days, and you can bring them back at any point. After that they're gone for good. If you need the disk space sooner, press "Delete permanently", but the backed-up originals go with it and can't be restored.

## Where your data lives, and how to update

Everything R-aW saves is in `%APPDATA%\R-aW RPG Asset Workbench`, not in the program folder. Please leave the files in there alone.

Before updating, close R-aW and back up both your game and that folder, then extract the new version somewhere else. If your projects are missing afterwards, don't recreate or delete anything yet. Let me know on [Issues](https://github.com/ZekeGan/R-aW_RPG-asset-workbench/issues).

## Image limits

- You can import PNG, JPG and WebP. They always go into the game as PNG. GIF, APNG and animated WebP aren't supported.
- Files can be up to 32 MiB, and images up to about 16.8 million pixels, or 4096 × 4096. Replacements can go up to about 33.5 million pixels if you confirm it.
- If R-aW can't find the game folder, say because an external drive is unplugged, you can still open the project. You just can't apply or restore until the folder is back.
