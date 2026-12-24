//! Values that move: [`Animated`], and how they do: [`Motion`].

use std::{
    cell::{Cell, RefCell},
    fmt,
    rc::{Rc, Weak},
    time::Duration,
};

use earkeep_framework_lifecycle::{Done, clock};
use earkeep_framework_reactive::{Effect, Value, effect, untracked};
use earkeep_framework_scene::{Point, Rect};
use earkeep_framework_style::{Color, Timing};

thread_local! {
    static REDUCED: Cell<bool> = const { Cell::new(false) };
}

/// The system's setting, from the shell. An [`Animated`] is then where it goes at once.
pub fn set_reduced_motion(on: bool) {
    REDUCED.set(on);
}

/// A spring that pulls to where something goes. When that changes on the way, the speed stays, so
/// there is no jerk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// How hard it pulls: 200 is soft, 800 quick.
    pub stiffness: f32,
    /// From 1 it comes to rest without going past its end; the further below, the more it swings.
    pub damping: f32,
}

impl Spring {
    /// Does not go past its end. For what gets larger or moves aside.
    pub const SMOOTH: Spring = Spring { stiffness: 250.0, damping: 1.0 };
    /// Quick, with a hint of a swing. For what answers a click.
    pub const SNAPPY: Spring = Spring { stiffness: 500.0, damping: 0.85 };
    /// For what is meant to be noticed.
    pub const BOUNCY: Spring = Spring { stiffness: 350.0, damping: 0.55 };

    pub const fn new(stiffness: f32, damping: f32) -> Self {
        Self { stiffness, damping }
    }

    /// How far from the end it is after so many seconds, if it started at a distance of `x` with a
    /// speed of `v`; and how far it may still get from there.
    fn after(self, x: f32, v: f32, t: f32) -> (f32, f32) {
        let natural = self.stiffness.max(0.01).sqrt();
        let damping = self.damping.max(0.05);
        if damping < 0.999 {
            let damped = natural * (1.0 - damping * damping).sqrt();
            let b = (v + damping * natural * x) / damped;
            let left = (-damping * natural * t).exp();
            (left * (x * (damped * t).cos() + b * (damped * t).sin()), left * x.hypot(b))
        } else if damping <= 1.001 {
            let (b, left) = (v + natural * x, (-natural * t).exp());
            (left * (x + b * t), left * (x.abs() + b.abs() * t))
        } else {
            let root = natural * (damping * damping - 1.0).sqrt();
            let (slow, fast) = (root - damping * natural, -root - damping * natural);
            let b = (slow * x - v) / (slow - fast);
            let (a, b) = ((x - b) * (slow * t).exp(), b * (fast * t).exp());
            (a + b, a.abs() + b.abs())
        }
    }
}

/// How something gets from one value to another.
#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    how: How,
    delay: Duration,
}
#[derive(Clone, Debug, PartialEq)]
enum How {
    Timed(Duration, Timing),
    Spring(Spring),
}

impl Motion {
    /// Takes this long, with the curve that CSS calls `ease`.
    pub const fn ms(ms: u64) -> Self {
        Self { how: How::Timed(Duration::from_millis(ms), Timing::EASE), delay: Duration::ZERO }
    }
    pub const fn spring(spring: Spring) -> Self {
        Self { how: How::Spring(spring), delay: Duration::ZERO }
    }
    /// Another curve. A spring has its own.
    pub fn ease(mut self, timing: Timing) -> Self {
        if let How::Timed(_, own) = &mut self.how {
            *own = timing;
        }
        self
    }
    pub fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}
/// [`Spring::SMOOTH`]
impl Default for Motion {
    fn default() -> Self {
        Self::spring(Spring::SMOOTH)
    }
}
impl From<Spring> for Motion {
    fn from(spring: Spring) -> Self {
        Self::spring(spring)
    }
}
impl From<Duration> for Motion {
    fn from(time: Duration) -> Self {
        Self { how: How::Timed(time, Timing::EASE), delay: Duration::ZERO }
    }
}

/// What can be between two values: up to four numbers that change on their own.
pub trait Animate: Clone + PartialEq + 'static {
    fn parts(&self) -> [f32; 4];
    fn from_parts(parts: [f32; 4]) -> Self;
}
impl Animate for f32 {
    fn parts(&self) -> [f32; 4] {
        [*self, 0.0, 0.0, 0.0]
    }
    fn from_parts([v, ..]: [f32; 4]) -> Self {
        v
    }
}
impl Animate for (f32, f32) {
    fn parts(&self) -> [f32; 4] {
        [self.0, self.1, 0.0, 0.0]
    }
    fn from_parts([a, b, ..]: [f32; 4]) -> Self {
        (a, b)
    }
}
impl Animate for Point {
    fn parts(&self) -> [f32; 4] {
        [self.x, self.y, 0.0, 0.0]
    }
    fn from_parts([x, y, ..]: [f32; 4]) -> Self {
        Point::new(x, y)
    }
}
impl Animate for Rect {
    fn parts(&self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }
    fn from_parts([x, y, w, h]: [f32; 4]) -> Self {
        Rect::new(x, y, w, h)
    }
}
/// By its light and not by its numbers, so that a transparent colour adds no grey.
impl Animate for Color {
    fn parts(&self) -> [f32; 4] {
        let a = self.a as f32 / 255.0;
        [self.r as f32 * a, self.g as f32 * a, self.b as f32 * a, self.a as f32]
    }
    fn from_parts([r, g, b, a]: [f32; 4]) -> Self {
        let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
        let of = |v: f32| if a <= 0.0 { 0 } else { byte(v * 255.0 / a) };
        Color { r: of(r), g: of(g), b: of(b), a: byte(a) }
    }
}

struct Run<T> {
    from: [f32; 4],
    speed: [f32; 4],
    to: T,
    start: Duration,
    motion: Motion,
    done: Done,
}

impl<T: Animate> Run<T> {
    /// Where it is, and whether it is there.
    fn at(&self, now: Duration) -> ([f32; 4], bool) {
        let to = self.to.parts();
        let Some(passed) = now.checked_sub(self.start + self.motion.delay) else { return (self.from, false) };
        match &self.motion.how {
            How::Timed(time, _) if passed >= *time => (to, true),
            How::Timed(time, timing) => {
                let t = timing.at(passed.as_secs_f32() / time.as_secs_f32());
                (std::array::from_fn(|i| self.from[i] + (to[i] - self.from[i]) * t), false)
            }
            How::Spring(spring) => {
                let way = (0..4).map(|i| (to[i] - self.from[i]).abs() + self.speed[i].abs() * 0.1).fold(0.0, f32::max);
                let each: [_; 4] =
                    std::array::from_fn(|i| spring.after(self.from[i] - to[i], self.speed[i], passed.as_secs_f32()));
                (std::array::from_fn(|i| to[i] + each[i].0), each.iter().all(|(_, most)| *most <= way * 0.001))
            }
        }
    }
    fn speed(&self, now: Duration) -> [f32; 4] {
        const MOMENT: Duration = Duration::from_millis(2);
        if now < self.start + self.motion.delay {
            return self.speed;
        }
        let ((a, _), (b, _)) = (self.at(now), self.at(now + MOMENT));
        std::array::from_fn(|i| (b[i] - a[i]) / MOMENT.as_secs_f32())
    }
}

/// A value that goes to another one bit by bit, and tells its readers on every frame.
///
/// ```
/// # use earkeep_framework_view::{Animated, Motion, Spring};
/// let width = Animated::new(48.0).by(Spring::SNAPPY);
/// width.to(320.0);                       // on its way
/// width.to(48.0);                        // turns round without a jerk
/// width.to_by(0.0, Motion::ms(120));     // in another way this time
/// width.set(48.0);                       // there at once
/// ```
///
/// In a view, `css! { width: {width.get()}px; }` follows it. In a task, `width.to(0.0).await` is
/// true when it has arrived, and false when it was sent elsewhere before.
pub struct Animated<T: Animate>(Rc<State<T>>);

struct State<T: Animate> {
    value: Value<T>,
    motion: RefCell<Motion>,
    run: RefCell<Option<Run<T>>>,
    follows: RefCell<Option<Effect>>,
}

impl<T: Animate> Clone for Animated<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Animate + Default> Default for Animated<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}
impl<T: Animate + fmt::Debug> fmt::Debug for Animated<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.value.fmt(f)
    }
}
impl<T: Animate> Drop for State<T> {
    fn drop(&mut self) {
        if let Some(run) = self.run.take() {
            run.done.end(false);
        }
    }
}

impl<T: Animate> Animated<T> {
    /// Moves by [`Spring::SMOOTH`] unless [`by`](Self::by) says otherwise.
    pub fn new(value: T) -> Self {
        Self(Rc::new(State {
            value: Value::new(value),
            motion: RefCell::default(),
            run: RefCell::new(None),
            follows: RefCell::new(None),
        }))
    }

    /// Goes to what `f` says, whenever something that `f` reads changes:
    /// `Animated::follow(move || if open.get() { 320.0 } else { 48.0 })`.
    pub fn follow(f: impl Fn() -> T + 'static) -> Self {
        let it = Self::new(untracked(&f));
        let state = Rc::downgrade(&it.0);
        let follows = untracked(|| {
            effect(move || {
                let to = f();
                if let Some(state) = state.upgrade() {
                    untracked(|| Self(state).to(to));
                }
            })
        });
        *it.0.follows.borrow_mut() = Some(follows);
        it
    }

    /// How it moves from now on.
    pub fn by(self, motion: impl Into<Motion>) -> Self {
        *self.0.motion.borrow_mut() = motion.into();
        self
    }

    /// Where it is now.
    pub fn get(&self) -> T {
        self.0.value.get()
    }
    /// Where it goes, or is if it rests.
    pub fn target(&self) -> T {
        let to = self.0.run.borrow().as_ref().map(|run| run.to.clone());
        to.unwrap_or_else(|| untracked(|| self.get()))
    }
    pub fn is_moving(&self) -> bool {
        self.0.run.borrow().is_some()
    }

    /// Is there at once.
    pub fn set(&self, value: T) {
        self.stop();
        self.0.value.set(value);
    }
    /// Stays where it is.
    pub fn stop(&self) {
        let run = self.0.run.take();
        if let Some(run) = run {
            run.done.end(false);
        }
    }

    /// Starts to go somewhere. What this gives back can be waited for, and may be dropped.
    pub fn to(&self, to: T) -> Done {
        let motion = self.0.motion.borrow().clone();
        self.to_by(to, motion)
    }

    pub fn to_by(&self, to: T, motion: impl Into<Motion>) -> Done {
        let (now, done) = (clock::now(), Done::new());
        if let Some(run) = self.0.run.borrow().as_ref().filter(|run| run.to == to) {
            return run.done.clone();
        }
        let from = untracked(|| self.get());
        let last = self.0.run.take();
        if REDUCED.get() || (last.is_none() && from == to) {
            if let Some(last) = last {
                last.done.end(false);
            }
            self.0.value.set(to);
            done.end(true);
            return done;
        }
        let (from, speed) = match &last {
            Some(last) => (last.at(now).0, last.speed(now)),
            None => (from.parts(), [0.0; 4]),
        };
        // One call for each frame is enough, whoever comes after whom.
        if last.is_none() {
            let state = Rc::downgrade(&self.0);
            clock::each_frame(move || Self::step(&state));
        }
        *self.0.run.borrow_mut() = Some(Run { from, speed, to, start: now, motion: motion.into(), done: done.clone() });
        if let Some(last) = last {
            last.done.end(false);
        }
        done
    }

    fn step(state: &Weak<State<T>>) -> bool {
        let Some(state) = state.upgrade() else { return false };
        let Some((parts, arrived)) = state.run.borrow().as_ref().map(|run| run.at(clock::now())) else { return false };
        if !arrived {
            state.value.set(T::from_parts(parts));
            return true;
        }
        let run = state.run.take().expect("it was just there");
        state.value.set(run.to);
        run.done.end(true);
        // Who waits may send it on, but not before this has returned.
        false
    }
}
