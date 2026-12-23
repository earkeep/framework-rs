use std::{cell::RefCell, sync::Arc};

use earkeep_framework::{lifecycle::clock, prelude::*};

use crate::{
    disk::{Disk, Place, Scan, Volume},
    tree::{Id, Part, ROOT},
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
}

/// What the views share: the scan on show and where in it one is.
pub struct DiskModel {
    disk: Rc<dyn Disk>,
    pub places: Vec<Place>,
    pub place: Value<usize>,
    pub volume: Value<Option<Volume>>,
    pub state: Value<State>,
    /// The folder on show.
    pub here: Value<Id>,
    /// What the pointer is on, in the list or on the map.
    pub pointed: Value<Option<Id>>,
    scan: RefCell<Arc<Scan>>,
    started: std::cell::Cell<Duration>,
    /// Goes up when the scan has found more, since the scan itself tells nobody.
    seen: Value<u64>,
}
#[service]
impl DiskModel {
    pub fn new(disk: Rc<dyn Disk>) -> Self {
        let places = disk.places();
        let scan = RefCell::new(Arc::new(Scan::new(&places[0])));
        Self {
            disk,
            places,
            place: Value::default(),
            volume: Value::default(),
            state: Value::default(),
            here: Value::new(ROOT),
            pointed: Value::default(),
            scan,
            started: Default::default(),
            seen: Value::default(),
        }
    }
    fn start(self: Rc<Self>, life: Life) {
        self.rescan();
        let this = self.clone();
        life.every(FOLLOW_EVERY, move || this.follow());
        life.on_end(move || self.scan.borrow().stop());
    }
}
impl DiskModel {
    pub fn rescan(&self) {
        let place = &self.places[self.place.get()];
        self.scan.borrow().stop();
        self.here.set(ROOT);
        self.pointed.set(None);
        self.volume.set(self.disk.volume(&place.path));
        self.started.set(clock::now());
        self.state.set(State::Scanning);
        self.scan.replace(self.disk.scan(place));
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
    pub fn reveal(&self, id: Id) {
        let path = self.scan().path(id);
        self.disk.reveal(&path);
    }
}
