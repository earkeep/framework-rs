use earkeep_framework::scene::{Point, Rect};
use serde::{Deserialize, Serialize};

pub const LEAST: f32 = 0.05;
pub const MOST: f32 = 4.0;
/// Around what is brought into view.
const PADDING: f32 = 64.0;

/// Where the world is on the screen: a point `p` of it is drawn at `p * scale + (x, y)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, scale: 1.0 }
    }
}

/// The part of the window that the canvas is seen in: its size, and how much the bar covers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sight {
    pub width: f32,
    pub height: f32,
    pub top: f32,
}

impl Camera {
    pub fn is_sound(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && (LEAST..=MOST).contains(&self.scale)
    }

    /// `part` of the way to another one, slower towards the end. A time before the start is the
    /// start: past it, a zoom in would have a negative scale.
    pub fn towards(&self, to: Camera, part: f32) -> Camera {
        let by = 1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3);
        let mix = |a: f32, b: f32| if by >= 1.0 { b } else { a + (b - a) * by };
        Camera { x: mix(self.x, to.x), y: mix(self.y, to.y), scale: mix(self.scale, to.scale) }
    }

    /// Zoomed `factor` times, with what is under `at` staying there.
    pub fn zoomed(&self, at: Point, factor: f32) -> Camera {
        let scale = (self.scale * factor).clamp(LEAST, MOST);
        let ratio = scale / self.scale;
        Camera { x: at.x - (at.x - self.x) * ratio, y: at.y - (at.y - self.y) * ratio, scale }
    }

    /// Shows all of `rect` below the bar, not larger than it is.
    pub fn fitting(rect: Rect, sight: Sight) -> Camera {
        let room = (sight.width - 2.0 * PADDING, sight.height - sight.top - 2.0 * PADDING);
        let scale = (room.0 / rect.w).min(room.1 / rect.h).clamp(LEAST, 1.0);
        let center = rect.center();
        Camera {
            x: sight.width / 2.0 - center.x * scale,
            y: sight.top + (sight.height - sight.top) / 2.0 - center.y * scale,
            scale,
        }
    }

    /// Shows a story: all of it if it fits, or else its top, large enough to read.
    pub fn on_story(rect: Rect, sight: Sight) -> Camera {
        let fit = Self::fitting(rect, sight);
        if fit.scale >= 1.0 {
            return fit;
        }
        Camera { x: sight.width / 2.0 - rect.center().x, y: sight.top + PADDING - rect.y, scale: 1.0 }
    }

    /// The place in the world that is drawn at a point of the screen.
    pub fn world(&self, p: Point) -> Point {
        Point::new((p.x - self.x) / self.scale, (p.y - self.y) / self.scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: Camera = Camera { x: 0.0, y: 0.0, scale: 0.04 };
    const TO: Camera = Camera { x: -64.0, y: -398.0, scale: 1.0 };
    const SIGHT: Sight = Sight { width: 1000.0, height: 800.0, top: 60.0 };

    #[test]
    fn eases_from_its_start_to_its_end_and_no_further() {
        assert_eq!((FROM.towards(TO, 0.0), FROM.towards(TO, 1.0)), (FROM, TO));
        assert_eq!((FROM.towards(TO, -0.05), FROM.towards(TO, 1.5)), (FROM, TO));
    }

    #[test]
    fn zooms_at_the_pointer() {
        let camera = Camera { x: 30.0, y: -20.0, scale: 0.5 };
        let at = Point::new(400.0, 300.0);
        let near = camera.zoomed(at, 1.7);
        assert!(near.world(at).distance(camera.world(at)) < 0.01);
        assert_eq!((camera.zoomed(at, 100.0).scale, camera.zoomed(at, 0.001).scale), (MOST, LEAST));
    }

    #[test]
    fn a_story_that_does_not_fit_is_shown_from_its_top() {
        let small = Camera::on_story(Rect::new(100.0, 100.0, 200.0, 100.0), SIGHT);
        assert_eq!((small.scale, small.world(Point::new(500.0, 430.0))), (1.0, Point::new(200.0, 150.0)));
        let tall = Camera::on_story(Rect::new(100.0, 100.0, 200.0, 5000.0), SIGHT);
        assert_eq!((tall.scale, tall.world(Point::new(500.0, 124.0))), (1.0, Point::new(200.0, 100.0)));
        assert!(Camera::fitting(Rect::new(0.0, 0.0, 200.0, 5000.0), SIGHT).scale < 0.2);
    }
}
