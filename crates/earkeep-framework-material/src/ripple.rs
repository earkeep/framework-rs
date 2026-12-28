//! The ripple of a press: a circle of the content's colour that grows from where the pointer is.

use std::rc::Rc;

use earkeep_framework::{
    lifecycle::clock,
    prelude::*,
    scene::{Point, Rect},
    tree::{Draw, Painter},
};
use earkeep_framework_kit::Touch;

const GROWS: f64 = 0.45;
const AT_LEAST: f64 = 0.225;
const FADES: f64 = 0.15;
/// The pressed state layer's opacity.
const PART: f32 = 0.1;

#[derive(Clone, Copy, PartialEq)]
struct Press {
    at: Point,
    from: f64,
    released: Option<f64>,
}

/// The ripple of one element. The element hands it its presses, and has `overflow: hidden` and
/// [`Ripple::layer`] inside.
#[derive(Clone)]
pub(crate) struct Ripple(Value<Option<Press>>);

impl Ripple {
    pub fn new() -> Self {
        Self(Value::new(None))
    }
    pub fn press(&self, event: &Event) {
        self.press_at(event.local());
    }
    /// From a point of the layer, for a press on something around it.
    pub fn press_at(&self, at: Point) {
        self.0.set(Some(Press { at, from: clock::now().as_secs_f64(), released: None }));
    }
    pub fn release(&self) {
        if let Some(press @ Press { released: None, .. }) = self.0.get() {
            self.0.set(Some(Press { released: Some(clock::now().as_secs_f64()), ..press }));
        }
    }
    /// What draws it, over all of the element, in this `color`.
    pub fn layer(&self, color: Style) -> Template {
        let press = self.0.clone();
        template! {
            <canvas style={[LAYER, color.clone()]} draw={{ let now = press.get(); Draw::new(move |p| draw(p, now)) }} />
        }
    }
}

fn touch(color: Style) -> Touch {
    let ripple = Ripple::new();
    let (down, up) = (ripple.clone(), ripple.clone());
    let layer = Children::new(move || ripple.layer(color.clone()));
    Touch { press: Rc::new(move |e: &Event| down.press(e)), release: Rc::new(move || up.release()), layer }
}

/// For the lines of menus and the rows of lists, which the shared parts build.
pub(crate) fn on_line() -> Touch {
    touch(css! { color: $ink; })
}

/// For the days of a calendar, the chosen one included: a grey shows on both.
pub(crate) fn on_day() -> Touch {
    touch(css! { color: $text-3; })
}

const LAYER: Style = css! { position: absolute; left: 0; top: 0; width: 100%; height: 100%; pointer-events: none; };

fn draw(p: &mut Painter, press: Option<Press>) {
    let Some(press) = press else { return };
    let now = clock::now().as_secs_f64();
    let ends = press.released.map(|at| at.max(press.from + AT_LEAST) + FADES);
    if ends.is_some_and(|end| now >= end) {
        return;
    }
    let grown = ((now - press.from) / GROWS).clamp(0.0, 1.0) as f32;
    let fade = ends.map_or(1.0, |end| ((end - now) / FADES).clamp(0.0, 1.0)) as f32;
    let (w, h) = p.size();
    let far = press.at.x.max(w - press.at.x).hypot(press.at.y.max(h - press.at.y));
    let radius = far * (0.2 + 0.8 * (1.0 - (1.0 - grown).powi(3)));
    let color = p.foreground().fade(PART * fade);
    p.rect(Rect::new(press.at.x - radius, press.at.y - radius, radius * 2.0, radius * 2.0), color, radius);
    // Only while something changes: a press that is held stands still once it has grown.
    if grown < 1.0 || press.released.is_some() {
        p.animate();
    }
}
