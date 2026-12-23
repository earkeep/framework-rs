//! Rule numbers are those of the design document.
#![allow(dropping_copy_types)]
use std::{cell::Cell, rc::Rc};

use earkeep_framework_reactive::*;

struct Cart {
    prices: List<u32>,
    discount: Value<u32>,
    runs: Cell<u32>,
}
impl Cart {
    fn new() -> Rc<Self> {
        share(Self { prices: List::new([10, 20]), discount: 0.into(), runs: Cell::new(0) })
    }
    fn sum(&self) -> u32 {
        computed(self, |this| {
            this.runs.set(this.runs.get() + 1);
            this.prices.snapshot().iter().sum()
        })
    }
    fn total(&self) -> u32 {
        computed(self, |this| this.sum() - this.discount.get())
    }
    fn is_free(&self) -> bool {
        computed(self, |this| this.total() == 0)
    }
}

fn counted(f: impl Fn() + 'static) -> (Rc<Cell<u32>>, Effect) {
    let runs = Rc::new(Cell::new(0));
    let count = runs.clone();
    let e = effect(move || {
        f();
        count.set(count.get() + 1);
    });
    (runs, e)
}

#[test]
fn rx2_a_getter_runs_once_until_something_it_read_changes() {
    let cart = Cart::new();
    assert_eq!((cart.sum(), cart.sum(), cart.runs.get()), (30, 30, 1));
    cart.discount.set(5);
    assert_eq!((cart.sum(), cart.runs.get()), (30, 1));
    cart.prices.push(1);
    assert_eq!((cart.sum(), cart.runs.get()), (31, 2));
}

#[test]
fn rx7_readers_run_only_if_the_result_differs() {
    let cart = Cart::new();
    let (runs, _e) = counted({
        let c = cart.clone();
        move || drop(c.is_free())
    });
    cart.prices.push(3);
    flush();
    assert_eq!(runs.get(), 1);
    cart.discount.set(33);
    flush();
    assert_eq!(runs.get(), 2);
}

#[test]
fn rx7_a_getter_read_early_by_another_still_tells_its_own_readers() {
    let cart = Cart::new();
    // Subscribed first, so `is_free` settles first and reads `total` and `sum` before they do.
    let (_, _free) = counted({
        let c = cart.clone();
        move || drop(c.is_free())
    });
    let (sum_runs, _sum) = counted({
        let c = cart.clone();
        move || drop(c.sum())
    });
    cart.prices.push(3);
    flush();
    assert_eq!(sum_runs.get(), 2);
}

#[test]
fn rx6_an_effect_never_sees_half_a_change() {
    let cart = Cart::new();
    let seen = Rc::new(std::cell::RefCell::new(vec![]));
    let _e = effect({
        let (c, s) = (cart.clone(), seen.clone());
        move || s.borrow_mut().push((c.sum(), c.total()))
    });
    cart.prices.push(5);
    flush();
    assert_eq!(*seen.borrow(), [(30, 30), (35, 35)]);
}

#[test]
fn rx9_two_writes_in_one_turn_cause_one_update() {
    let (a, b) = (Value::new(1), Value::new(1));
    let (runs, _e) = counted({
        let (a, b) = (a.clone(), b.clone());
        move || drop(a.get() + b.get())
    });
    a.set(2);
    b.set(2);
    assert_eq!(runs.get(), 1);
    flush();
    assert_eq!(runs.get(), 2);
}

#[test]
fn equal_writes_are_silent_and_dropped_effects_stop() {
    let a = Value::new(1);
    let (runs, e) = counted({
        let a = a.clone();
        move || drop(a.get())
    });
    a.set(1);
    assert!(!is_pending());
    drop(e);
    a.set(2);
    flush();
    assert_eq!(runs.get(), 1);
}

#[test]
fn a_list_can_change_while_going_through_it() {
    let list = List::new([1, 2, 3]);
    for n in &list.snapshot() {
        list.push(n * 10);
    }
    assert_eq!(list.snapshot().to_vec(), [1, 2, 3, 10, 20, 30]);
}

#[test]
fn a_disposed_child_does_not_run_after_its_parent() {
    let on = Value::new(true);
    let child: Rc<std::cell::RefCell<Option<Effect>>> = Rc::default();
    let runs = Rc::new(Cell::new(0));
    let _parent = effect({
        let (on, child, runs) = (on.clone(), child.clone(), runs.clone());
        move || {
            let inner = on.get().then(|| {
                let (on, runs) = (on.clone(), runs.clone());
                effect(move || {
                    on.get();
                    runs.set(runs.get() + 1);
                })
            });
            *child.borrow_mut() = inner;
        }
    });
    on.set(false);
    flush();
    assert_eq!(runs.get(), 1);
}

#[test]
fn an_unshared_instance_is_right_but_uncached() {
    let cart = Cart { prices: List::new([1]), discount: 0.into(), runs: Cell::new(0) };
    assert_eq!((cart.sum(), cart.sum(), cart.runs.get()), (1, 1, 2));
}

#[test]
fn getters_go_with_their_instance() {
    let before = live_getters();
    let cart = Cart::new();
    cart.total();
    assert_eq!(live_getters(), before + 2);
    drop(cart);
    assert_eq!(live_getters(), before);
}

#[test]
fn a_selector_updates_two_rows() {
    let selected = Value::new(Some(0));
    let selector = Selector::new({
        let s = selected.clone();
        move || s.get()
    });
    let rows: Vec<_> = (0..100)
        .map(|n| {
            let s = selector.clone();
            counted(move || drop(s.is(&n)))
        })
        .collect();
    selected.set(Some(7));
    flush();
    let ran: Vec<_> = rows.iter().enumerate().filter(|(_, (r, _))| r.get() > 1).map(|(i, _)| i).collect();
    assert_eq!(ran, [0, 7]);
}

#[test]
#[should_panic(expected = "keeps triggering itself")]
fn a_loop_is_reported() {
    let a = Value::new(0);
    let _e = effect({
        let a = a.clone();
        move || a.set(a.get() + 1)
    });
    flush();
}
