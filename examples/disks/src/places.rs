//! The drives of this computer, and the system's window to choose a folder.
use std::{
    path::{Path, PathBuf},
    process::Command,
};

use crate::disk::{Place, PlaceKind};

/// A folder that somebody named. If it is all of a drive, it is that drive.
pub fn at(path: PathBuf) -> Place {
    let path = path.canonicalize().unwrap_or(path);
    // On a Mac the root is only the system, and what else is on the drive is found elsewhere.
    let drive = |drive: &Place| drive.path == path || (path == Path::new("/") && is_startup(&drive.path));
    drives().into_iter().find(drive).unwrap_or_else(|| Place::folder(path))
}

/// A Mac keeps the system on a volume of its own that cannot be changed. All else is here.
#[cfg(target_os = "macos")]
const DATA: &str = "/System/Volumes/Data";

fn is_startup(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    if path == Path::new(DATA) {
        return true;
    }
    path == Path::new("/")
}

/// Those that the Finder shows too.
#[cfg(target_os = "macos")]
pub fn drives() -> Vec<Place> {
    use std::{ffi::CStr, mem, os::unix::ffi::OsStrExt, ptr};

    use crate::disk::Volume;

    // SAFETY: without room for an answer it only counts.
    let count = unsafe { libc::getfsstat(ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    // One may be added before the next call.
    let room = usize::try_from(count).unwrap_or(0) + 4;
    // SAFETY: plain numbers and letters, for which zero is a value.
    let mut all: Vec<libc::statfs> = vec![unsafe { mem::zeroed() }; room];
    let bytes = (room * size_of::<libc::statfs>()) as libc::c_int;
    // SAFETY: it writes at most the bytes it is told. It does not wait for drives that do not answer.
    let count = unsafe { libc::getfsstat(all.as_mut_ptr(), bytes, libc::MNT_NOWAIT) };
    all.truncate(usize::try_from(count).unwrap_or(0));
    let mut drives: Vec<_> = all
        .iter()
        .filter(|about| about.f_flags & libc::MNT_DONTBROWSE as u32 == 0)
        .map(|about| {
            // SAFETY: the system ends the path with a zero.
            let path = unsafe { CStr::from_ptr(about.f_mntonname.as_ptr()) };
            let path = Path::new(std::ffi::OsStr::from_bytes(path.to_bytes()));
            let block = u64::from(about.f_bsize);
            let volume = Some(Volume { total: about.f_blocks * block, available: about.f_bavail * block });
            if path == Path::new("/") {
                let data = Path::new(DATA);
                let path = if data.is_dir() { data } else { path };
                return Place { volume, ..Place::new(PlaceKind::Drive, startup_name(), path) };
            }
            Place { kind: PlaceKind::Drive, volume, ..Place::folder(path.to_owned()) }
        })
        .collect();
    sort(&mut drives);
    drives
}
/// The root has no name of its own, but there is a link to it that has.
#[cfg(target_os = "macos")]
fn startup_name() -> String {
    let entries = std::fs::read_dir("/Volumes").into_iter().flatten().flatten();
    let mut links = entries.filter(|e| std::fs::read_link(e.path()).is_ok_and(|to| to == Path::new("/")));
    links.next().map_or_else(|| "Whole disk".into(), |e| e.file_name().to_string_lossy().into_owned())
}

#[cfg(target_os = "linux")]
pub fn drives() -> Vec<Place> {
    let mounts = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    let drive = |path: PathBuf| {
        let volume = crate::disk::facts::volume(&path);
        let place = if is_startup(&path) {
            Place::new(PlaceKind::Drive, "Whole disk", path)
        } else {
            Place { kind: PlaceKind::Drive, ..Place::folder(path) }
        };
        Place { volume, ..place }
    };
    let mut drives: Vec<_> = mounted(&mounts).into_iter().map(drive).collect();
    sort(&mut drives);
    drives
}
/// Where the disks are, out of all that is mounted. The root is there in any case.
#[cfg(any(target_os = "linux", all(test, unix)))]
fn mounted(mounts: &str) -> Vec<PathBuf> {
    let (mut devices, mut paths) = (vec![], vec![PathBuf::from("/")]);
    for line in mounts.lines() {
        let mut words = line.split(' ');
        let (Some(device), Some(path)) = (words.next(), words.next()) else { continue };
        let is_disk = device.starts_with("/dev/") && !device.starts_with("/dev/loop");
        // One disk may be mounted at several places.
        if !is_disk || devices.contains(&device) {
            continue;
        }
        devices.push(device);
        if path != "/" && !Path::new(path).starts_with("/boot") {
            paths.push(unescaped(path));
        }
    }
    paths
}
/// `USB\040stick`: what would end the word is written as its number.
#[cfg(any(target_os = "linux", all(test, unix)))]
fn unescaped(path: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;

    let (mut out, mut rest) = (vec![], path.as_bytes());
    while let [first, after @ ..] = rest {
        let code = after.get(..3).filter(|_| *first == b'\\').and_then(|digits| std::str::from_utf8(digits).ok());
        let byte = code.and_then(|digits| u8::from_str_radix(digits, 8).ok());
        out.push(byte.unwrap_or(*first));
        rest = if byte.is_some() { &after[3..] } else { after };
    }
    std::ffi::OsString::from_vec(out).into()
}

#[cfg(windows)]
pub fn drives() -> Vec<Place> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLogicalDrives() -> u32;
    }
    // SAFETY: it takes nothing, and answers with one bit for each letter.
    let letters = unsafe { GetLogicalDrives() };
    let drive = |(_, letter)| Place::new(PlaceKind::Drive, format!("Drive {letter}:"), format!("{letter}:\\"));
    (0..26).zip('A'..='Z').filter(|(bit, _)| letters & (1 << bit) != 0).map(drive).collect()
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub fn drives() -> Vec<Place> {
    vec![Place::new(PlaceKind::Drive, "Whole disk", "/")]
}

/// The one with the system first.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn sort(drives: &mut [Place]) {
    drives.sort_by_cached_key(|drive| (!is_startup(&drive.path), drive.label.to_lowercase(), drive.path.clone()));
}

/// Waits for an answer. `None` if it was cancelled, or if the system has no such window.
pub fn ask_for_folder() -> Option<PathBuf> {
    let mut command = if cfg!(target_os = "macos") {
        let mut command = Command::new("osascript");
        command.args(["-e", "activate", "-e", "POSIX path of (choose folder)"]);
        command
    } else if cfg!(windows) {
        let mut command = Command::new("powershell");
        let ask = "Add-Type -AssemblyName System.Windows.Forms; \
            [Console]::OutputEncoding = [Text.Encoding]::UTF8; \
            $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
            if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath } else { exit 1 }";
        command.args(["-NoProfile", "-STA", "-Command", ask]);
        command
    } else {
        let mut command = Command::new("zenity");
        command.args(["--file-selection", "--directory"]);
        command
    };
    let answer = match command.output() {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("no folder can be chosen: {e}");
            return None;
        }
    };
    let path = String::from_utf8(answer.stdout).ok()?;
    let path = path.trim_end_matches(['\r', '\n']);
    (answer.status.success() && !path.is_empty()).then(|| PathBuf::from(path))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn finds_the_disks_in_what_is_mounted() {
        let mounts = "proc /proc proc rw 0 0\n/dev/sda2 / ext4 rw 0 0\n/dev/sda1 /boot/efi vfat rw 0 0\n\
            /dev/loop3 /snap/core/1 squashfs ro 0 0\n/dev/sdb1 /media/sam/USB\\040stick exfat rw 0 0\n\
            /dev/sdb1 /mnt/again exfat rw 0 0\ntmpfs /tmp tmpfs rw 0 0\n";
        assert_eq!(mounted(mounts), [Path::new("/"), Path::new("/media/sam/USB stick")]);
        assert_eq!(mounted("overlay / overlay rw 0 0"), [Path::new("/")]);
    }

    #[test]
    fn the_root_is_the_drive_with_the_system() {
        let drives = drives();
        assert!(is_startup(&drives[0].path), "{drives:?}");
        assert_eq!(at("/".into()).path, drives[0].path);
        assert_eq!(at(std::env::temp_dir()).kind, PlaceKind::Folder);
    }
}
