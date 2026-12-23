//! What a scan has found so far. The size of each folder is right at any moment, so that it can be
//! shown while the scan goes on.
use std::{
    ffi::{OsStr, OsString},
    path::PathBuf,
};

pub type Id = u32;
pub const ROOT: Id = 0;

/// Files below this are only counted. There are millions of them, and nobody looks for one.
pub const LARGE: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    File,
    /// Everything that is too small to be named.
    Rest,
}

struct Item {
    name: Box<OsStr>,
    parent: Id,
    kind: Kind,
    /// With everything in it.
    size: u64,
    files: u64,
    children: Vec<Id>,
    /// Files right in it that have no item of their own.
    small: (u64, u64),
}

/// What is right in one folder.
#[derive(Debug, Default)]
pub struct Found {
    pub folders: Vec<OsString>,
    pub large: Vec<(OsString, u64)>,
    pub small_files: u64,
    pub small_size: u64,
    pub is_closed: bool,
}
impl Found {
    pub fn file(&mut self, name: OsString, size: u64) {
        if size >= LARGE {
            self.large.push((name, size));
        } else {
            self.small_files += 1;
            self.small_size += size;
        }
    }
}

/// One line of a folder, with everything a view shows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Nothing for the rest.
    pub id: Option<Id>,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    pub files: u64,
    /// Of its folder, from 0 to 1.
    pub share: f32,
    /// The largest sizes in it, largest first.
    pub inside: Vec<u64>,
}

pub struct Tree {
    items: Vec<Item>,
    /// Folders that could not be read.
    pub closed: u64,
}

impl Tree {
    pub fn new(name: impl Into<OsString>) -> Self {
        let mut tree = Self { items: vec![], closed: 0 };
        tree.add(ROOT, name.into(), Kind::Folder);
        tree
    }
    fn add(&mut self, parent: Id, name: OsString, kind: Kind) -> Id {
        let id = self.items.len() as Id;
        let name = name.into_boxed_os_str();
        self.items.push(Item { name, parent, kind, size: 0, files: 0, children: vec![], small: (0, 0) });
        if id != ROOT {
            self.items[parent as usize].children.push(id);
        }
        id
    }

    /// Puts what was found into a folder, and returns its folders, which are still empty.
    pub fn fill(&mut self, id: Id, found: Found) -> Vec<Id> {
        self.closed += found.is_closed as u64;
        self.items[id as usize].small = (found.small_size, found.small_files);
        let (mut size, files) = (found.small_size, found.small_files + found.large.len() as u64);
        for (name, large) in found.large {
            let file = self.add(id, name, Kind::File);
            (self.items[file as usize].size, self.items[file as usize].files) = (large, 1);
            size += large;
        }
        let mut at = id;
        loop {
            let item = &mut self.items[at as usize];
            item.size += size;
            item.files += files;
            if at == ROOT {
                break;
            }
            at = item.parent;
        }
        found.folders.into_iter().map(|name| self.add(id, name, Kind::Folder)).collect()
    }

    pub fn size(&self, id: Id) -> u64 {
        self.items[id as usize].size
    }
    pub fn files(&self, id: Id) -> u64 {
        self.items[id as usize].files
    }
    pub fn is_folder(&self, id: Id) -> bool {
        self.items[id as usize].kind == Kind::Folder
    }
    pub fn name(&self, id: Id) -> String {
        self.items[id as usize].name.to_string_lossy().into_owned()
    }
    /// From the root to it, both included.
    pub fn way(&self, mut id: Id) -> Vec<Id> {
        let mut way = vec![id];
        while id != ROOT {
            id = self.items[id as usize].parent;
            way.push(id);
        }
        way.reverse();
        way
    }
    /// Where it is, seen from the root.
    pub fn path(&self, id: Id) -> PathBuf {
        self.way(id)[1..].iter().map(|id| &*self.items[*id as usize].name).collect()
    }
    /// What was found last.
    pub fn last(&self) -> Id {
        self.items.len() as Id - 1
    }

    fn sorted(&self, id: Id) -> Vec<Id> {
        let mut all = self.items[id as usize].children.clone();
        // Those of the same size stay where they are when others grow.
        all.sort_by(|a, b| {
            let (a, b) = (&self.items[*a as usize], &self.items[*b as usize]);
            b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name))
        });
        all
    }

    /// The largest things in a folder, and the rest in one last part.
    pub fn parts(&self, id: Id, most: usize) -> Vec<Part> {
        let folder = &self.items[id as usize];
        let share = |size: u64| if folder.size == 0 { 0.0 } else { (size as f64 / folder.size as f64) as f32 };
        let all = self.sorted(id);
        let (named, others) = all.split_at(all.len().min(most));
        let part = |id: &Id| {
            let item = &self.items[*id as usize];
            let mut inside: Vec<_> = item.children.iter().map(|c| self.items[*c as usize].size).collect();
            inside.push(item.small.0);
            inside.retain(|size| *size > 0);
            inside.sort_unstable_by(|a, b| b.cmp(a));
            inside.truncate(if item.kind == Kind::Folder { 40 } else { 0 });
            Part {
                id: Some(*id),
                name: item.name.to_string_lossy().into_owned(),
                kind: item.kind,
                size: item.size,
                files: item.files,
                share: share(item.size),
                inside,
            }
        };
        let mut parts: Vec<_> = named.iter().map(part).collect();
        let (mut size, mut files) = folder.small;
        for item in others.iter().map(|id| &self.items[*id as usize]) {
            (size, files) = (size + item.size, files + item.files);
        }
        if files > 0 {
            let name = if others.is_empty() { "Smaller files" } else { "Everything smaller" };
            let (id, kind, inside) = (None, Kind::Rest, vec![]);
            parts.push(Part { id, name: name.into(), kind, size, files, share: share(size), inside });
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(folders: &[&str], files: &[(&str, u64)]) -> Found {
        let mut found = Found { folders: folders.iter().map(Into::into).collect(), ..Default::default() };
        files.iter().for_each(|(name, size)| found.file(name.into(), *size));
        found
    }

    #[test]
    fn every_folder_knows_its_size_at_any_time() {
        let mut tree = Tree::new("home");
        let top = tree.fill(ROOT, found(&["a", "b"], &[("note", 500), ("film", 4 * LARGE)]));
        assert_eq!((tree.size(ROOT), tree.files(ROOT)), (4 * LARGE + 500, 2));
        let deep = tree.fill(top[0], found(&["c"], &[("x", 100)]));
        tree.fill(deep[0], found(&[], &[("disk image", 9 * LARGE)]));
        tree.fill(top[1], Found { is_closed: true, ..Default::default() });
        assert_eq!((tree.size(ROOT), tree.files(ROOT), tree.closed), (13 * LARGE + 600, 4, 1));
        assert_eq!((tree.size(top[0]), tree.path(deep[0])), (9 * LARGE + 100, PathBuf::from("a/c")));
        let parts = tree.parts(ROOT, 10);
        let shown: Vec<_> = parts.iter().map(|p| (&*p.name, p.kind, p.size)).collect();
        assert_eq!(
            shown,
            [
                ("a", Kind::Folder, 9 * LARGE + 100),
                ("film", Kind::File, 4 * LARGE),
                ("b", Kind::Folder, 0),
                ("Smaller files", Kind::Rest, 500),
            ]
        );
        assert_eq!(parts[0].inside, [9 * LARGE, 100]);
        assert!((parts.iter().map(|p| p.share).sum::<f32>() - 1.0).abs() < 0.001);
        // Folded, nothing gets lost.
        let folded = tree.parts(ROOT, 1);
        assert_eq!((&*folded[1].name, folded[1].size, folded[1].files), ("Everything smaller", 4 * LARGE + 500, 2));
    }
}
