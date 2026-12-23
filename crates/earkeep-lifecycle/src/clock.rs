//! Time since the thread's clock started, real or virtual.

use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::Rc,
    time::{Duration, Instant},
};

struct Clock {
    start: Instant,
    virtual_now: Option<Duration>,
    timers: BTreeMap<(Duration, u64), Rc<dyn Fn()>>,
    next_id: u64,
}

thread_local! {
    static CLOCK: RefCell<Clock> = RefCell::new(Clock {
        start: Instant::now(),
        virtual_now: None,
        timers: BTreeMap::new(),
        next_id: 0,
    });
}

pub fn now() -> Duration {
    CLOCK.with(|c| {
        let c = c.borrow();
        c.virtual_now.unwrap_or_else(|| c.start.elapsed())
    })
}

/// Stops real time on this thread. It then moves only by [`advance_to`].
pub fn make_virtual() {
    CLOCK.with(|c| c.borrow_mut().virtual_now = Some(Duration::ZERO));
}

/// Moves virtual time. Does not fire timers; [`fire_due`] does.
pub fn advance_to(time: Duration) {
    CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        let now = c.virtual_now.expect("only virtual time can be moved");
        c.virtual_now = Some(now.max(time));
    });
}

/// A pending call. Dropping it does nothing; use [`cancel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerId(Duration, u64);

pub fn after(delay: Duration, f: impl Fn() + 'static) -> TimerId {
    let at = now() + delay;
    CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        c.next_id += 1;
        let id = c.next_id;
        c.timers.insert((at, id), Rc::new(f));
        TimerId(at, id)
    })
}

pub fn cancel(id: TimerId) {
    let timer = CLOCK.with(|c| c.borrow_mut().timers.remove(&(id.0, id.1)));
    drop(timer);
}

/// When the next timer is due.
pub fn next_deadline() -> Option<Duration> {
    CLOCK.with(|c| c.borrow().timers.first_key_value().map(|((at, _), _)| *at))
}

/// Calls every timer that is due. Returns whether any was.
pub fn fire_due() -> bool {
    let now = now();
    let mut fired = false;
    while let Some(f) = CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        let key = *c.timers.first_key_value()?.0;
        (key.0 <= now).then(|| c.timers.remove(&key)).flatten()
    }) {
        f();
        fired = true;
    }
    fired
}
