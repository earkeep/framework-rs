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
    frames: BTreeMap<u64, Rc<dyn Fn() -> bool>>,
    last_frame: Duration,
}

/// How long calls for each frame wait when no frame comes, as in a window that nobody sees.
const WITHOUT_FRAMES: Duration = Duration::from_millis(33);

thread_local! {
    static CLOCK: RefCell<Clock> = RefCell::new(Clock {
        start: Instant::now(),
        virtual_now: None,
        timers: BTreeMap::new(),
        next_id: 0,
        frames: BTreeMap::new(),
        last_frame: Duration::ZERO,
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
    CLOCK.with(|c| {
        let c = c.borrow();
        let timer = c.timers.first_key_value().map(|((at, _), _)| *at);
        let frame = (!c.frames.is_empty()).then(|| c.last_frame + WITHOUT_FRAMES);
        timer.into_iter().chain(frame).min()
    })
}

/// A call before each frame. Dropping it does nothing; use [`cancel_frames`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameId(u64);

/// Calls `f` right before each frame is drawn, until it returns false. For what moves by code.
pub fn each_frame(f: impl Fn() -> bool + 'static) -> FrameId {
    let now = now();
    CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        if c.frames.is_empty() {
            c.last_frame = now;
        }
        c.next_id += 1;
        let id = c.next_id;
        c.frames.insert(id, Rc::new(f));
        FrameId(id)
    })
}

pub fn cancel_frames(id: FrameId) {
    let call = CLOCK.with(|c| c.borrow_mut().frames.remove(&id.0));
    drop(call);
}

/// Whether someone waits for the next frame, so that there has to be one.
pub fn wants_frames() -> bool {
    CLOCK.with(|c| !c.borrow().frames.is_empty())
}

/// For who draws, before each frame.
pub fn run_frame() {
    let now = now();
    let calls: Vec<_> = CLOCK.with(|c| {
        let mut c = c.borrow_mut();
        c.last_frame = now;
        c.frames.iter().map(|(id, f)| (*id, f.clone())).collect()
    });
    for (id, call) in calls {
        // An earlier call may have cancelled it.
        if CLOCK.with(|c| c.borrow().frames.contains_key(&id)) && !call() {
            cancel_frames(FrameId(id));
        }
    }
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
    let overdue = CLOCK.with(|c| {
        let c = c.borrow();
        !c.frames.is_empty() && c.last_frame + WITHOUT_FRAMES <= now
    });
    if overdue {
        run_frame();
    }
    fired | overdue
}
