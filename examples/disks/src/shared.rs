//! Which space of a file others use too. A copy on APFS takes no space until one of the two changes, and then only
//! for what is different: so of all copies, each block of the disk is counted once.
use std::{
    collections::{BTreeMap, HashSet},
    fs::Metadata,
    path::Path,
};

use crate::tree::Taken;

/// What a scan has counted already, of what can be found twice.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Default)]
pub struct Seen {
    /// Files with several names.
    links: HashSet<(u64, u64)>,
    /// Copies that nobody has changed have the same number as what they are a copy of.
    copies: HashSet<u64>,
    blocks: Blocks,
}
impl Seen {
    /// Whether this name of a file is the first one.
    pub fn is_new_link(&mut self, link: (u64, u64)) -> bool {
        self.links.insert(link)
    }
}

/// Parts of the disk, as where each starts and ends. None touches another.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Default)]
struct Blocks(BTreeMap<u64, u64>);
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
impl Blocks {
    /// How much of it is new.
    fn add(&mut self, mut start: u64, mut end: u64) -> u64 {
        let mut new = end.saturating_sub(start);
        if new == 0 {
            return 0;
        }
        let (from, to) = (start, end);
        while let Some((&s, &e)) = self.0.range(..=end).next_back().filter(|(_, e)| **e >= start) {
            new -= e.min(to).saturating_sub(s.max(from));
            (start, end) = (start.min(s), end.max(e));
            self.0.remove(&s);
        }
        self.0.insert(start, end);
        new
    }
}

/// What a file adds to those before it, and how much of it no other file has. `size` is what it takes by itself.
#[cfg(target_os = "macos")]
pub fn taken(path: &Path, about: &Metadata, size: u64, seen: &std::sync::Mutex<Seen>) -> Taken {
    let whole = Taken { size, own: size, files: 1 };
    if size == 0 || !about.is_file() {
        return whole;
    }
    let Some(copy) = apfs::copy(path).filter(|copy| copy.own < size) else { return whole };
    let lock = || seen.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if !lock().copies.insert(copy.id) {
        return Taken { size: 0, own: 0, files: 1 };
    }
    // Read before the lock is taken: this asks the disk.
    let size = match apfs::blocks(path, about.len()) {
        Some(blocks) => {
            let mut seen = lock();
            blocks.into_iter().map(|(start, end)| seen.blocks.add(start, end)).sum::<u64>().clamp(copy.own, size)
        }
        // It may not be opened. Then only copies without a change are counted once.
        None => size,
    };
    Taken { size, own: copy.own, files: 1 }
}
#[cfg(not(target_os = "macos"))]
pub fn taken(_: &Path, _: &Metadata, size: u64, _: &std::sync::Mutex<Seen>) -> Taken {
    Taken { size, own: size, files: 1 }
}

#[cfg(target_os = "macos")]
mod apfs {
    use std::{
        ffi::CString, fs::OpenOptions, mem, os::fd::AsRawFd, os::unix::ffi::OsStrExt, os::unix::fs::OpenOptionsExt,
        path::Path,
    };

    /// Something that may share its space.
    pub struct Copy {
        pub id: u64,
        /// What would be free at once without it.
        pub own: u64,
    }

    const MAY_SHARE_BLOCKS: u64 = 1;

    /// Nothing for a file that shares nothing, and on disks that know no such copies.
    pub fn copy(path: &Path) -> Option<Copy> {
        /// In the order of the bits that ask for them.
        #[repr(C, packed(4))]
        struct Answer {
            length: u32,
            returned: libc::attribute_set_t,
            own: i64,
            id: u64,
            flags: u64,
        }
        const ASKED: u32 = libc::ATTR_CMNEXT_PRIVATESIZE | libc::ATTR_CMNEXT_CLONEID | libc::ATTR_CMNEXT_EXT_FLAGS;
        let path = CString::new(path.as_os_str().as_bytes()).ok()?;
        // SAFETY: both are plain numbers, for which zero is a value. The system writes at most the size it is told.
        let answer = unsafe {
            let mut asked: libc::attrlist = mem::zeroed();
            asked.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
            asked.commonattr = libc::ATTR_CMN_RETURNED_ATTRS;
            asked.forkattr = ASKED;
            let mut answer: Answer = mem::zeroed();
            let options = libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_NOFOLLOW | libc::FSOPT_PACK_INVAL_ATTRS;
            let (to, room) = ((&raw mut answer).cast(), size_of::<Answer>());
            if libc::getattrlist(path.as_ptr(), (&raw mut asked).cast(), to, room, options) != 0 {
                return None;
            }
            answer
        };
        let (returned, own, id, flags) = (answer.returned.forkattr, answer.own, answer.id, answer.flags);
        (returned & ASKED == ASKED && flags & MAY_SHARE_BLOCKS != 0).then_some(Copy { id, own: own.max(0) as u64 })
    }

    /// Where the file is on the disk. Nothing if the system does not tell.
    pub fn blocks(path: &Path, length: u64) -> Option<Vec<(u64, u64)>> {
        /// A file in more pieces than this is not worth the time.
        const MOST: usize = 200_000;
        const BLOCK: u64 = 4096;
        let flags = libc::O_NOFOLLOW | libc::O_NONBLOCK;
        let file = OpenOptions::new().read(true).custom_flags(flags).open(path).ok()?;
        let (mut at, mut found) = (0, vec![]);
        while at < length {
            // SAFETY: plain numbers. The call reads and writes this one value, and the file is open until the end.
            let piece = unsafe {
                let mut piece: libc::log2phys = mem::zeroed();
                piece.l2p_contigbytes = (length - at) as i64;
                piece.l2p_devoffset = at as i64;
                if libc::fcntl(file.as_raw_fd(), libc::F_LOG2PHYS_EXT, &raw mut piece) != 0 {
                    return None;
                }
                piece
            };
            let (start, long) = (piece.l2p_devoffset, piece.l2p_contigbytes);
            if long <= 0 || found.len() == MOST {
                return None;
            }
            // A hole has no place.
            if start >= 0 {
                let (start, end) = (start as u64, start as u64 + long as u64);
                found.push((start / BLOCK * BLOCK, end.next_multiple_of(BLOCK)));
            }
            at += long as u64;
        }
        Some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_block_once() {
        let mut blocks = Blocks::default();
        assert_eq!(blocks.add(10, 20), 10);
        assert_eq!(blocks.add(10, 20), 0);
        assert_eq!(blocks.add(12, 15), 0);
        assert_eq!(blocks.add(30, 40), 10);
        assert_eq!(blocks.add(15, 35), 10, "between the two");
        assert_eq!(blocks.0, BTreeMap::from([(10, 40)]));
        assert_eq!(blocks.add(40, 50), 10, "right after");
        assert_eq!(blocks.add(0, 100), 60);
        assert_eq!(blocks.add(7, 7), 0);
        assert_eq!(blocks.0, BTreeMap::from([(0, 100)]));
    }
}
