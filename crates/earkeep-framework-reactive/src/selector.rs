use std::{cell::RefCell, collections::HashMap, hash::Hash, rc::Rc};

use crate::{Effect, effect, runtime::Dep};

/// Answers "is this the selected one?" for long lists. When the selection moves, only the rows
/// that lost or gained it update, and not every row that asked.
pub struct Selector<K> {
    state: Rc<State<K>>,
    _source: Rc<Effect>,
}

struct State<K> {
    current: RefCell<Option<K>>,
    readers: RefCell<HashMap<K, Rc<Dep>>>,
}

impl<K: Hash + Eq + Clone + 'static> Selector<K> {
    pub fn new(source: impl Fn() -> Option<K> + 'static) -> Self {
        let state = Rc::new(State { current: RefCell::new(None), readers: RefCell::default() });
        let watched = state.clone();
        let source = effect(move || {
            let new = source();
            let old = watched.current.replace(new.clone());
            if old == new {
                return;
            }
            let deps: Vec<_> = {
                let mut readers = watched.readers.borrow_mut();
                readers.retain(|_, dep| dep.has_readers());
                [old, new].into_iter().flatten().filter_map(|k| readers.get(&k).cloned()).collect()
            };
            deps.iter().for_each(|dep| dep.trigger());
        });
        Self { state, _source: Rc::new(source) }
    }

    pub fn is(&self, key: &K) -> bool {
        let dep = self.state.readers.borrow_mut().entry(key.clone()).or_default().clone();
        dep.track();
        self.state.current.borrow().as_ref() == Some(key)
    }
}

impl<K> Clone for Selector<K> {
    fn clone(&self) -> Self {
        Self { state: self.state.clone(), _source: self._source.clone() }
    }
}
