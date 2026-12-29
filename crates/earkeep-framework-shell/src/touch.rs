//! What fingers do on a screen, as what a pointer and a wheel do.
//!
//! A finger that is put down on something that scrolls waits: if it moves it scrolls, and what is under it is never
//! pressed; if it is lifted it was a tap. Elsewhere it is the pointer from the start, so that sliders follow it.

use std::time::Duration;

use earkeep_framework_scene::Point;

/// A finger that has moved less is still where it was put down.
const SLOP: f32 = 8.0;
/// A finger that rests for so long asks for the menu.
const LONG: Duration = Duration::from_millis(500);
/// The speed when the finger is lifted is that of this last part of its way.
const RECENT: Duration = Duration::from_millis(100);
/// In logical pixels a second. A slower page stands still.
const SLOWEST: f32 = 30.0;
const FASTEST: f32 = 8000.0;
/// After this many seconds a page that goes on by itself has a third of its speed.
const FRICTION: f32 = 0.325;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Press(Point),
    Move(Point),
    Release(Point),
    /// Another finger came, or the system took the touch: what was pressed is let go without a click.
    Cancel,
    /// As the wheel scrolls.
    Scroll {
        at: Point,
        by: Point,
    },
    /// This many times larger, around a point.
    Zoom {
        at: Point,
        by: f32,
    },
    Menu(Point),
    /// The finger selects, or moves an end of the selection.
    Lead(Point),
    Drop(Point),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Nothing,
    /// It may become a tap, a scroll or a long press.
    Waiting,
    /// It is the pointer.
    Pointing,
    Scrolling,
    Pinching,
    Selecting,
    /// What there was to do is done, and the fingers are still there.
    Over,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    at: Point,
}

#[derive(Debug)]
pub struct Touch {
    fingers: Vec<Finger>,
    doing: Doing,
    from: Point,
    since: Duration,
    /// Where the finger was, for its speed.
    way: Vec<(Duration, Point)>,
    fling: Option<Fling>,
}

/// A page that goes on by itself.
#[derive(Clone, Copy, Debug)]
struct Fling {
    at: Point,
    speed: Point,
    last: Duration,
}

impl Default for Touch {
    fn default() -> Self {
        Self {
            fingers: Vec::new(),
            doing: Doing::Nothing,
            from: Point::default(),
            since: Duration::ZERO,
            way: Vec::new(),
            fling: None,
        }
    }
}

impl Touch {
    /// `scrolls` says whether a finger that moves from here scrolls something.
    pub fn down(&mut self, id: u64, at: Point, now: Duration, scrolls: impl FnOnce() -> bool) -> Vec<Act> {
        let was_moving = self.fling.take().is_some();
        self.fingers.retain(|f| f.id != id);
        self.fingers.push(Finger { id, at });
        match self.fingers.len() {
            1 => {
                (self.from, self.since, self.way) = (at, now, vec![(now, at)]);
                if was_moving {
                    // It stops the page, and presses nothing.
                    self.doing = Doing::Scrolling;
                    return vec![];
                }
                if scrolls() {
                    self.doing = Doing::Waiting;
                    return vec![];
                }
                self.doing = Doing::Pointing;
                vec![Act::Press(at)]
            }
            2 => {
                let was = std::mem::replace(&mut self.doing, Doing::Pinching);
                match was {
                    Doing::Pointing => vec![Act::Cancel],
                    Doing::Selecting => vec![Act::Drop(self.fingers[0].at)],
                    _ => vec![],
                }
            }
            _ => vec![],
        }
    }

    pub fn moved(&mut self, id: u64, at: Point, now: Duration) -> Vec<Act> {
        let before = self.pair();
        let Some(finger) = self.fingers.iter_mut().find(|f| f.id == id) else { return vec![] };
        let last = std::mem::replace(&mut finger.at, at);
        if last == at {
            return vec![];
        }
        self.way.retain(|(then, _)| now.saturating_sub(*then) < RECENT);
        self.way.push((now, at));
        match self.doing {
            Doing::Pointing => vec![Act::Move(at)],
            Doing::Selecting => vec![Act::Lead(at)],
            Doing::Waiting if at.distance(self.from) >= SLOP => {
                self.doing = Doing::Scrolling;
                vec![Act::Scroll { at: self.from, by: last - at }]
            }
            Doing::Scrolling => vec![Act::Scroll { at: self.from, by: last - at }],
            Doing::Pinching => {
                let (Some((middle, apart)), Some((new_middle, new_apart))) = (before, self.pair()) else {
                    return vec![];
                };
                let mut acts = vec![Act::Scroll { at: middle, by: middle - new_middle }];
                if apart > 1.0 && new_apart > 1.0 {
                    acts.push(Act::Zoom { at: new_middle, by: new_apart / apart });
                }
                acts
            }
            _ => vec![],
        }
    }

    pub fn up(&mut self, id: u64, at: Point, now: Duration) -> Vec<Act> {
        self.fingers.retain(|f| f.id != id);
        let doing = self.doing;
        // One of two is lifted a little before the other, and that one shall do nothing.
        self.doing = if self.fingers.is_empty() { Doing::Nothing } else { Doing::Over };
        match doing {
            Doing::Waiting => vec![Act::Press(at), Act::Release(at)],
            Doing::Pointing => vec![Act::Release(at)],
            Doing::Selecting => vec![Act::Drop(at)],
            Doing::Scrolling => {
                let speed = self.speed(at, now);
                let is_fast = speed.distance(Point::default()) > SLOWEST * 2.0;
                self.fling = is_fast.then_some(Fling { at: self.from, speed, last: now });
                vec![]
            }
            _ => vec![],
        }
    }

    /// The system took the touch, such as for its own gesture.
    pub fn cancelled(&mut self) -> Vec<Act> {
        let last = self.fingers.first().map_or(self.from, |finger| finger.at);
        self.fingers.clear();
        match std::mem::replace(&mut self.doing, Doing::Nothing) {
            Doing::Pointing => vec![Act::Cancel],
            Doing::Selecting => vec![Act::Drop(last)],
            _ => vec![],
        }
    }

    /// From now on the finger that is down selects.
    pub fn select(&mut self) {
        if self.fingers.len() == 1 {
            self.doing = Doing::Selecting;
        }
    }

    /// What time alone does: a long press, and a page that goes on by itself.
    pub fn pass(&mut self, now: Duration) -> Vec<Act> {
        if self.doing == Doing::Waiting && now.saturating_sub(self.since) >= LONG {
            self.doing = Doing::Over;
            return vec![Act::Menu(self.from)];
        }
        let Some(fling) = &mut self.fling else { return vec![] };
        let passed = now.saturating_sub(fling.last).as_secs_f32();
        fling.last = now;
        let slower = (-passed / FRICTION).exp();
        // The way under a speed that falls by itself.
        let way = FRICTION * (1.0 - slower);
        let by = Point::new(-fling.speed.x * way, -fling.speed.y * way);
        fling.speed = Point::new(fling.speed.x * slower, fling.speed.y * slower);
        let at = fling.at;
        if fling.speed.distance(Point::default()) < SLOWEST {
            self.fling = None;
        }
        vec![Act::Scroll { at, by }]
    }

    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub fn is_down(&self) -> bool {
        !self.fingers.is_empty()
    }
    pub fn is_flung(&self) -> bool {
        self.fling.is_some()
    }
    /// Nothing scrolls any more, so there is nowhere to go on to.
    pub fn stop(&mut self) {
        self.fling = None;
    }
    /// When [`Touch::pass`] has something to do without a frame.
    pub fn next(&self) -> Option<Duration> {
        (self.doing == Doing::Waiting).then(|| self.since + LONG)
    }

    fn pair(&self) -> Option<(Point, f32)> {
        let [a, b, ..] = self.fingers[..] else { return None };
        Some((Point::new((a.at.x + b.at.x) / 2.0, (a.at.y + b.at.y) / 2.0), a.at.distance(b.at)))
    }
    fn speed(&self, at: Point, now: Duration) -> Point {
        let first = self.way.iter().find(|(then, _)| now.saturating_sub(*then) < RECENT);
        let Some((then, from)) = first else { return Point::default() };
        let passed = now.saturating_sub(*then).as_secs_f32();
        if passed < 0.005 {
            return Point::default();
        }
        let speed = |way: f32| (way / passed).clamp(-FASTEST, FASTEST);
        Point::new(speed(at.x - from.x), speed(at.y - from.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point {
        Point::new(x, y)
    }
    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn a_tap_on_a_list_is_a_click_and_a_drag_scrolls_it() {
        let mut touch = Touch::default();
        assert_eq!(touch.down(1, at(50.0, 50.0), ms(0), || true), [], "not yet");
        assert_eq!(touch.moved(1, at(52.0, 53.0), ms(10)), [], "a finger is never quite still");
        let end = at(52.0, 53.0);
        assert_eq!(touch.up(1, end, ms(60)), [Act::Press(end), Act::Release(end)]);

        touch.down(1, at(50.0, 50.0), ms(100), || true);
        assert_eq!(touch.moved(1, at(50.0, 30.0), ms(110)), [Act::Scroll { at: at(50.0, 50.0), by: at(0.0, 20.0) }]);
        assert_eq!(touch.moved(1, at(50.0, 29.0), ms(120)), [Act::Scroll { at: at(50.0, 50.0), by: at(0.0, 1.0) }]);
        assert_eq!(touch.up(1, at(50.0, 29.0), ms(400)), [], "nothing was pressed");
        assert!(!touch.is_flung(), "the finger had stopped");
    }

    #[test]
    fn where_nothing_scrolls_the_finger_is_the_pointer() {
        let mut touch = Touch::default();
        assert_eq!(touch.down(1, at(0.0, 0.0), ms(0), || false), [Act::Press(at(0.0, 0.0))]);
        assert_eq!(touch.moved(1, at(1.0, 0.0), ms(5)), [Act::Move(at(1.0, 0.0))]);
        assert_eq!(touch.next(), None, "it is no long press");
        assert_eq!(touch.up(1, at(1.0, 0.0), ms(9)), [Act::Release(at(1.0, 0.0))]);
        touch.down(1, at(0.0, 0.0), ms(20), || false);
        assert_eq!(touch.cancelled(), [Act::Cancel]);
    }

    #[test]
    fn a_page_goes_on_after_a_swipe_until_it_is_touched() {
        let mut touch = Touch::default();
        touch.down(1, at(0.0, 300.0), ms(0), || true);
        for i in 1..=5 {
            touch.moved(1, at(0.0, 300.0 - 20.0 * i as f32), ms(16 * i));
        }
        touch.up(1, at(0.0, 200.0), ms(80));
        assert!(touch.is_flung());
        let (mut way, mut last, mut now) = (0.0, f32::MAX, 80);
        while touch.is_flung() {
            now += 16;
            let [Act::Scroll { by, .. }] = touch.pass(ms(now))[..] else { panic!("it scrolls") };
            assert!(by.y > 0.0 && by.y <= last, "ever slower, and the same way");
            (way, last) = (way + by.y, by.y);
        }
        // 1250 pixels a second.
        assert!((350.0..450.0).contains(&way), "{way}");
        assert!(now < 2000, "it comes to rest");

        touch.fling = Some(Fling { at: at(0.0, 0.0), speed: at(0.0, 900.0), last: ms(now) });
        assert_eq!(touch.down(1, at(0.0, 9.0), ms(now), || true), []);
        assert_eq!(touch.up(1, at(0.0, 9.0), ms(now + 50)), [], "it only stops the page");
        assert!(!touch.is_flung());
    }

    #[test]
    fn a_finger_that_rests_asks_for_the_menu_once() {
        let mut touch = Touch::default();
        touch.down(1, at(5.0, 5.0), ms(0), || true);
        assert_eq!(touch.next(), Some(LONG));
        assert_eq!(touch.pass(ms(499)), []);
        assert_eq!(touch.pass(ms(500)), [Act::Menu(at(5.0, 5.0))]);
        assert_eq!(touch.pass(ms(600)), []);
        assert_eq!(touch.up(1, at(5.0, 5.0), ms(700)), [], "no click after it");
    }

    #[test]
    fn a_finger_that_rests_on_text_goes_on_selecting() {
        let mut touch = Touch::default();
        touch.down(1, at(5.0, 5.0), ms(0), || true);
        assert_eq!(touch.pass(ms(500)), [Act::Menu(at(5.0, 5.0))]);
        touch.select();
        assert_eq!(touch.moved(1, at(9.0, 5.0), ms(520)), [Act::Lead(at(9.0, 5.0))]);
        assert_eq!(touch.up(1, at(9.0, 5.0), ms(700)), [Act::Drop(at(9.0, 5.0))]);
        touch.down(1, at(5.0, 5.0), ms(800), || true);
        touch.select();
        assert_eq!(touch.down(2, at(50.0, 5.0), ms(810), || true), [Act::Drop(at(5.0, 5.0))]);
    }

    #[test]
    fn two_fingers_zoom_and_pan() {
        let mut touch = Touch::default();
        touch.down(1, at(0.0, 0.0), ms(0), || false);
        assert_eq!(touch.down(2, at(100.0, 0.0), ms(10), || false), [Act::Cancel]);
        let acts = touch.moved(2, at(200.0, 0.0), ms(20));
        let zoom = Act::Zoom { at: at(100.0, 0.0), by: 2.0 };
        assert_eq!(acts, [Act::Scroll { at: at(50.0, 0.0), by: at(-50.0, 0.0) }, zoom]);
        assert_eq!(touch.up(2, at(200.0, 0.0), ms(30)), []);
        assert_eq!(touch.moved(1, at(9.0, 90.0), ms(40)), [], "the other one does nothing");
        assert_eq!(touch.up(1, at(9.0, 90.0), ms(50)), []);
        assert_eq!(touch.down(3, at(0.0, 0.0), ms(60), || false), [Act::Press(at(0.0, 0.0))]);
    }
}
