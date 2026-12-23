use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use earkeep_framework_lifecycle::*;
use earkeep_framework_reactive::Value;

const SECOND: Duration = Duration::from_secs(1);

fn pass(time: Duration) {
    let end = clock::now() + time;
    turn();
    while let Some(at) = clock::next_deadline().filter(|at| *at <= end) {
        clock::advance_to(at);
        turn();
    }
    clock::advance_to(end);
    turn();
}

#[test]
fn a_future_ends_with_its_life() {
    clock::make_virtual();
    let (life, steps) = (Life::new(), Rc::new(Cell::new(0)));
    let s = steps.clone();
    life.spawn(async move {
        loop {
            sleep(SECOND).await;
            s.set(s.get() + 1);
        }
    });
    pass(SECOND * 3);
    assert_eq!(steps.get(), 3);
    life.end();
    pass(SECOND * 3);
    assert_eq!((steps.get(), executor::running_tasks(), clock::next_deadline()), (3, 0, None));
}

#[test]
fn every_repeats_and_may_end_its_own_life() {
    clock::make_virtual();
    let (life, calls) = (Life::new(), Rc::new(Cell::new(0)));
    life.every(SECOND, {
        let (l, c) = (life.clone(), calls.clone());
        move || {
            c.set(c.get() + 1);
            if c.get() == 2 {
                l.end()
            }
        }
    });
    pass(SECOND * 10);
    assert_eq!((calls.get(), clock::next_deadline()), (2, None));
}

#[test]
fn lc6_children_end_newest_first() {
    let (life, order) = (Life::new(), Rc::new(RefCell::new(vec![])));
    for n in 1..=3 {
        let o = order.clone();
        life.child().on_end(move || o.borrow_mut().push(n));
    }
    life.end();
    assert_eq!(*order.borrow(), [3, 2, 1]);
}

#[test]
fn watch_gives_both_values() {
    let (life, n, seen) = (Life::new(), Value::new(1), Rc::new(RefCell::new(vec![])));
    life.watch(
        {
            let n = n.clone();
            move || n.get() / 10
        },
        {
            let s = seen.clone();
            move |a, b| s.borrow_mut().push((*a, *b))
        },
    );
    n.set(5);
    turn();
    n.set(25);
    turn();
    assert_eq!(*seen.borrow(), [(2, 0)]);
}

#[test]
fn background_work_comes_back() {
    let life = Life::new();
    let result = Value::new(0);
    life.spawn({
        let r = result.clone();
        let work = life.background(|| 6 * 7);
        async move { r.set(work.await) }
    });
    while result.get() == 0 {
        turn();
        std::thread::yield_now();
    }
    assert_eq!(result.get(), 42);
}
