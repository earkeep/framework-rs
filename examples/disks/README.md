# The disk app

This shows what takes the space on this computer, as a list and as a map in which twice the area is twice the space. It scans your home folder at once, or the folder you name (`cargo run --release -p disks -- ~/Projects`). Click a folder to go into it; the first line of the list, Backspace or Cmd+Up goes back. The whole path is above the list. If it has no room, folders in its middle become "…".

- Tick folders and files, in as many places as you like, and remove them together. A folder with something selected in it is marked too, with how much that is. The app lists what goes, lets you look into each folder, and asks first: move them to the Trash, or delete them now, which cannot be undone. The arrow beside a name shows it in the Finder.
- It refuses to remove what your home folder is in, and folders that have another disk, something that is only in the cloud, or something it cannot read in them. On Windows it can only delete, as it does not know the Recycle Bin.
- macOS may ask whether your terminal may read Documents, Photos and the like. What you refuse is counted as "could not be read".
- Sizes are what files take on the disk. Files with several names count once, and what is only in the cloud is neither counted nor downloaded.
- Copies on APFS share their space until one of them changes. Each block of the disk counts once, in the folder where the scan met it first, so a copy may show as nothing and that may differ from scan to scan. Before you remove something, the app says how much of it no other file has. Copies on Linux (Btrfs, XFS) still count each time.
- The scan runs on up to six threads while the views read it four times a second. `src/disk.rs` has the scan, `src/shared.rs` what copies share, `src/removal.rs` the removal, `src/tree.rs` what was found, `src/treemap.rs` the layout. The map is drawn in a `<canvas>`.
