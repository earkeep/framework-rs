# The disk app

This shows what takes the space on this computer, as a list and as a map in which twice the area is twice the space. It scans your home folder at once, or the folder you name (`cargo run --release -p disks -- ~/Projects`). Click a folder to go into it; Backspace or Cmd+Up goes back.

- It only reads. Nothing in it can delete or change a file; the arrow beside a name shows it in the Finder.
- macOS may ask whether your terminal may read Documents, Photos and the like. What you refuse is counted as "could not be read".
- Sizes are what files take on the disk. Files with several names count once, and what is only in the cloud is neither counted nor downloaded. Copies that share their space (APFS clones) count each time, so a folder can seem larger than what deleting it would free.
- The scan runs on up to six threads while the views read it four times a second. `src/disk.rs` has the scan, `src/tree.rs` what it found, `src/treemap.rs` the layout. The map is drawn in a `<canvas>`.
