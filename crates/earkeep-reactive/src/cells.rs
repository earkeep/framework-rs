use std::{
    cell::{Ref, RefCell},
    collections::BTreeMap,
    fmt,
    ops::Deref,
    rc::Rc,
};

use crate::runtime::Dep;

/// One value. Cloning gives another handle to the same cell.
pub struct Value<T>(Rc<Cell<T>>);

struct Cell<T> {
    value: RefCell<T>,
    dep: Rc<Dep>,
}

impl<T> Value<T> {
    pub fn new(value: T) -> Self {
        Self(Rc::new(Cell { value: RefCell::new(value), dep: Rc::default() }))
    }

    /// Reads without cloning. `f` must not write this same cell.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.0.dep.track();
        f(&self.0.value.borrow())
    }

    /// Whether both are handles to one cell.
    pub fn same_cell(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Writes and tells the readers without comparing, for types that cannot be compared.
    pub fn put(&self, value: T) {
        let old = self.0.value.replace(value);
        self.0.dep.trigger();
        drop(old);
    }
}

impl<T: Clone> Value<T> {
    pub fn get(&self) -> T {
        self.with(T::clone)
    }
}

impl<T: PartialEq> Value<T> {
    /// Writes, and tells the readers if the value differs.
    pub fn set(&self, value: T) {
        if *self.0.value.borrow() != value {
            self.put(value);
        }
    }

    /// Changes the value in place. Readers are told if it differs afterwards.
    pub fn update(&self, f: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        let mut value = self.0.value.borrow().clone();
        f(&mut value);
        self.set(value);
    }

    /// Takes the value and leaves the default.
    pub fn take(&self) -> T
    where
        T: Clone + Default,
    {
        let value = self.0.value.borrow().clone();
        self.set(T::default());
        value
    }
}

impl Value<bool> {
    pub fn toggle(&self) {
        self.update(|v| *v = !*v);
    }
}

impl<T> Clone for Value<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Default> Default for Value<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}
impl<T> From<T> for Value<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
impl<T: fmt::Debug> fmt::Debug for Value<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.value.borrow().fmt(f)
    }
}

/// The items of a [`List`] at one moment. Cheap to clone; a write while it is held copies the
/// list, so changing a list while going through it is fine.
pub struct Snapshot<T>(Rc<Vec<T>>);

impl<T> Clone for Snapshot<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for Snapshot<T> {
    fn default() -> Self {
        Self(Rc::default())
    }
}
impl<T> Deref for Snapshot<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
/// Two snapshots are equal when nothing was written between them.
impl<T> PartialEq for Snapshot<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || (self.is_empty() && other.is_empty())
    }
}
impl<T> FromIterator<T> for Snapshot<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Self(Rc::new(items.into_iter().collect()))
    }
}
impl<T> From<Vec<T>> for Snapshot<T> {
    fn from(items: Vec<T>) -> Self {
        Self(Rc::new(items))
    }
}
impl<T: Clone> IntoIterator for Snapshot<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        Rc::unwrap_or_clone(self.0).into_iter()
    }
}
impl<'a, T> IntoIterator for &'a Snapshot<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl<T: fmt::Debug> fmt::Debug for Snapshot<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// An ordered collection. Each operation tells the readers once.
pub struct List<T>(Rc<Cell<Rc<Vec<T>>>>);

impl<T> List<T> {
    pub fn new(items: impl IntoIterator<Item = T>) -> Self {
        Self(Rc::new(Cell { value: RefCell::new(Rc::new(items.into_iter().collect())), dep: Rc::default() }))
    }

    pub fn snapshot(&self) -> Snapshot<T> {
        self.0.dep.track();
        Snapshot(self.0.value.borrow().clone())
    }

    pub fn len(&self) -> usize {
        self.snapshot().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn replace(&self, items: impl IntoIterator<Item = T>) {
        let old = self.0.value.replace(Rc::new(items.into_iter().collect()));
        self.0.dep.trigger();
        drop(old);
    }

    pub fn clear(&self) {
        if !self.0.value.borrow().is_empty() {
            self.replace([]);
        }
    }
}

impl<T> From<Vec<T>> for List<T> {
    fn from(items: Vec<T>) -> Self {
        Self::new(items)
    }
}
impl<T, const N: usize> From<[T; N]> for List<T> {
    fn from(items: [T; N]) -> Self {
        Self::new(items)
    }
}

impl<T: Clone> List<T> {
    fn change<R>(&self, f: impl FnOnce(&mut Vec<T>) -> R) -> R {
        let result = f(Rc::make_mut(&mut self.0.value.borrow_mut()));
        self.0.dep.trigger();
        result
    }

    pub fn push(&self, item: T) {
        self.change(|v| v.push(item));
    }
    pub fn insert(&self, index: usize, item: T) {
        self.change(|v| v.insert(index, item));
    }
    pub fn remove(&self, index: usize) -> T {
        self.change(|v| v.remove(index))
    }
    pub fn set(&self, index: usize, item: T) {
        self.change(|v| v[index] = item);
    }
    pub fn extend(&self, items: impl IntoIterator<Item = T>) {
        self.change(|v| v.extend(items));
    }
    /// Moves one item to another place.
    pub fn move_item(&self, from: usize, to: usize) {
        self.change(|v| {
            let item = v.remove(from);
            v.insert(to, item);
        });
    }
    pub fn sort_by(&self, compare: impl FnMut(&T, &T) -> std::cmp::Ordering) {
        self.change(|v| v.sort_by(compare));
    }
    /// Keeps the items `keep` accepts. Tells nobody if that is all of them.
    pub fn retain(&self, mut keep: impl FnMut(&T) -> bool) {
        let kept: Vec<T> = self.0.value.borrow().iter().filter(|t| keep(t)).cloned().collect();
        if kept.len() != self.0.value.borrow().len() {
            self.replace(kept);
        }
    }
}

impl<T> Clone for List<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new([])
    }
}
impl<T: fmt::Debug> fmt::Debug for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.value.borrow().fmt(f)
    }
}

/// A map, ordered by key. Each operation tells the readers once.
pub struct Dict<K, V>(Rc<Cell<BTreeMap<K, V>>>);

impl<K: Ord, V> Dict<K, V> {
    pub fn new(entries: impl IntoIterator<Item = (K, V)>) -> Self {
        Self(Rc::new(Cell { value: RefCell::new(entries.into_iter().collect()), dep: Rc::default() }))
    }
    fn read(&self) -> Ref<'_, BTreeMap<K, V>> {
        self.0.dep.track();
        self.0.value.borrow()
    }
    pub fn get(&self, key: &K) -> Option<V>
    where
        V: Clone,
    {
        self.read().get(key).cloned()
    }
    pub fn contains(&self, key: &K) -> bool {
        self.read().contains_key(key)
    }
    pub fn len(&self) -> usize {
        self.read().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn entries(&self) -> Vec<(K, V)>
    where
        K: Clone,
        V: Clone,
    {
        self.read().iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }
    pub fn insert(&self, key: K, value: V) -> Option<V> {
        let old = self.0.value.borrow_mut().insert(key, value);
        self.0.dep.trigger();
        old
    }
    pub fn remove(&self, key: &K) -> Option<V> {
        let old = self.0.value.borrow_mut().remove(key);
        if old.is_some() {
            self.0.dep.trigger();
        }
        old
    }
}
impl<K, V> Clone for Dict<K, V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<K: Ord, V> Default for Dict<K, V> {
    fn default() -> Self {
        Self::new([])
    }
}
