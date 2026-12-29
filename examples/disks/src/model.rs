use std::{cell::RefCell, sync::Arc};

use earkeep_framework::{lifecycle::clock, prelude::*};

use crate::{
    disk::{Disk, Place, Scan, Volume},
    removal::{How, Removal},
    tree::{Id, Part, ROOT, Taken, Tree},
};

/// How often the views follow a scan.
const FOLLOW_EVERY: Duration = Duration::from_millis(250);
/// More lines than this help nobody; what is smaller goes into one.
const MOST_PARTS: usize = 100;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Scanning,
    Stopped,
    Done {
        seconds: f32,
    },
    Removing {
        done: usize,
        all: usize,
    },
}

/// How a removal went.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub how: How,
    pub removed: usize,
    pub taken: Taken,
    /// What is still there, and why.
    pub failed: Vec<(String, String)>,
}

pub fn partly(tree: &Tree, here: Id, selected: &[Id]) -> Vec<(Id, u64)> {
    let mut all: Vec<(Id, u64)> = vec![];
    for id in selected {
        let way = tree.way(*id);
        let Some(at) = way.iter().position(|above| *above == here) else { continue };
        // Right in the folder, it is selected itself.
        let [part, _, ..] = way[at + 1..] else { continue };
        match all.iter_mut().find(|(id, _)| *id == part) {
            Some((_, size)) => *size += tree.size(*id),
            None => all.push((part, tree.size(*id))),
        }
    }
    all
}

/// One that goes on.
struct Going {
    removal: Arc<Removal>,
    how: How,
    ids: Vec<Id>,
    /// What to go back to.
    before: State,
}

/// What the views share: the scan on show and where in it one is.
pub struct DiskModel {
    disk: Rc<dyn Disk>,
    /// What there is to choose from.
    pub places: Value<Vec<Place>>,
    /// What is scanned. Nothing until the person has chosen it.
    pub place: Value<Option<Place>>,
    pub volume: Value<Option<Volume>>,
    pub state: Value<State>,
    /// The folder on show.
    pub here: Value<Id>,
    /// What the pointer is on, in the list or on the map.
    pub pointed: Value<Option<Id>>,
    /// To be removed. None of them is in another one.
    pub selected: Value<Vec<Id>>,
    pub outcome: Value<Option<Outcome>>,
    going: RefCell<Option<Going>>,
    scan: RefCell<Arc<Scan>>,
    started: std::cell::Cell<Duration>,
    /// Goes up when the scan has found more, since the scan itself tells nobody.
    seen: Value<u64>,
}
#[service]
impl DiskModel {
    pub fn new(disk: Rc<dyn Disk>) -> Self {
        Self {
            places: Value::new(disk.places()),
            disk,
            place: Value::default(),
            volume: Value::default(),
            state: Value::new(State::Stopped),
            here: Value::new(ROOT),
            pointed: Value::default(),
            selected: Value::default(),
            outcome: Value::default(),
            going: RefCell::default(),
            scan: RefCell::new(Arc::new(Scan::nothing())),
            started: Default::default(),
            seen: Value::default(),
        }
    }
    fn start(self: Rc<Self>, life: Life) {
        if let Some(place) = self.disk.named() {
            self.choose(place);
        }
        let this = self.clone();
        life.every(FOLLOW_EVERY, move || {
            this.follow();
            this.follow_removal();
        });
        life.on_end(move || self.scan.borrow().stop());
    }
}
impl DiskModel {
    pub fn choose(&self, place: Place) {
        if !self.is_removing() {
            self.place.set(Some(place));
            self.rescan();
        }
    }
    /// Back to the choice of what to scan.
    pub fn leave(&self) {
        if self.is_removing() {
            return;
        }
        self.stop();
        self.places.set(self.disk.places());
        self.place.set(None);
        self.clear();
        self.scan.replace(Arc::new(Scan::nothing()));
        self.seen.update(|n| *n += 1);
    }
    /// Drives come and go while one chooses.
    pub fn look_for_places(&self) {
        if self.place.get().is_none() {
            self.places.set(self.disk.places());
        }
    }
    fn clear(&self) {
        self.here.set(ROOT);
        self.pointed.set(None);
        self.selected.set(vec![]);
        self.outcome.set(None);
    }
    pub fn rescan(&self) {
        // The numbers of what is being removed are those of this scan.
        if self.is_removing() {
            return;
        }
        let Some(place) = self.place.get() else { return };
        self.scan.borrow().stop();
        self.clear();
        self.volume.set(self.disk.volume(&place.path));
        self.started.set(clock::now());
        self.state.set(State::Scanning);
        self.scan.replace(self.disk.scan(&place));
        self.seen.update(|n| *n += 1);
        self.follow();
    }
    pub fn stop(&self) {
        if self.state.get() == State::Scanning {
            self.scan.borrow().stop();
            self.state.set(State::Stopped);
            self.seen.update(|n| *n += 1);
        }
    }
    fn follow(&self) {
        if self.state.get() != State::Scanning {
            return;
        }
        // Asked first: what is found between the two questions is then not missed.
        let is_done = self.scan.borrow().is_done();
        self.seen.update(|n| *n += 1);
        if is_done {
            let seconds = (clock::now() - self.started.get()).as_secs_f32();
            self.state.set(State::Done { seconds });
        }
    }

    /// The scan as it is now. Who reads it runs again when there is more.
    pub fn scan(&self) -> Arc<Scan> {
        self.seen.get();
        self.scan.borrow().clone()
    }
    pub fn parts(&self) -> Vec<Part> {
        self.scan().tree().parts(self.here.get(), MOST_PARTS)
    }

    pub fn open(&self, id: Id) {
        if self.scan().tree().is_folder(id) {
            self.pointed.set(None);
            self.here.set(id);
        }
    }
    pub fn up(&self) {
        let way = self.scan().tree().way(self.here.get());
        if let [.., above, _] = way[..] {
            self.open(above);
        }
    }

    fn is_removing(&self) -> bool {
        matches!(self.state.get(), State::Removing { .. })
    }
    /// Whether it goes with a folder it is in.
    pub fn is_covered(&self, id: Id) -> bool {
        let selected = self.selected.get();
        self.scan().tree().way(id).iter().any(|above| *above != id && selected.contains(above))
    }
    /// What is in the folder on show and has something in it that is selected, with how much that is.
    pub fn partly(&self) -> Vec<(Id, u64)> {
        partly(&self.scan().tree(), self.here.get(), &self.selected.get())
    }
    /// Selects it, or not any more. With a folder goes everything in it.
    pub fn select(&self, id: Id) {
        if id == ROOT || self.is_removing() || self.is_covered(id) {
            return;
        }
        let mut selected = self.selected.get();
        if selected.contains(&id) {
            selected.retain(|other| *other != id);
        } else {
            let scan = self.scan();
            let tree = scan.tree();
            selected.retain(|other| !tree.way(*other).contains(&id));
            selected.push(id);
        }
        self.selected.set(selected);
    }
    /// All that is selected. A scan has to end first, as it would still look into what goes.
    pub fn remove(&self, how: How) {
        let (before, ids) = (self.state.get(), self.selected.get());
        if ids.is_empty() || self.is_removing() || before == State::Scanning {
            return;
        }
        let scan = self.scan();
        let paths = ids.iter().map(|id| scan.path(*id)).collect();
        self.outcome.set(None);
        self.state.set(State::Removing { done: 0, all: ids.len() });
        self.going.replace(Some(Going { removal: self.disk.remove(paths, how), how, ids, before }));
        self.follow_removal();
    }
    fn follow_removal(&self) {
        let Some(going) = self.going.take() else { return };
        let (results, all) = (going.removal.results(), going.ids.len());
        if results.len() < all {
            self.state.set(State::Removing { done: results.len(), all });
            self.going.replace(Some(going));
            return;
        }
        let mut outcome = Outcome { how: going.how, removed: 0, taken: Taken::default(), failed: vec![] };
        let (mut here, mut still) = (self.here.get(), vec![]);
        {
            let scan = self.scan.borrow();
            let mut tree = scan.tree();
            for (id, result) in going.ids.into_iter().zip(results) {
                let Err(why) = result else {
                    // Out of what is gone, to the folder it was in.
                    if let Some(at) = tree.way(here).iter().position(|above| *above == id) {
                        here = tree.way(here)[at - 1];
                    }
                    outcome.removed += 1;
                    outcome.taken += tree.taken(id);
                    tree.remove(id);
                    continue;
                };
                outcome.failed.push((tree.path(id).to_string_lossy().into_owned(), why));
                still.push(id);
            }
        }
        self.pointed.set(None);
        self.here.set(here);
        self.selected.set(still);
        self.volume.set(self.place.get().and_then(|place| self.disk.volume(&place.path)));
        self.outcome.set(Some(outcome));
        self.state.set(going.before);
        self.seen.update(|n| *n += 1);
    }

    pub fn reveal(&self, id: Id) {
        let path = self.scan().path(id);
        self.disk.reveal(&path);
    }
}
