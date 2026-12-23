//! Rectangles with areas in proportion to sizes, each as close to a square as it goes: the
//! squarified treemap of Bruls, Huizing and van Wijk.
use earkeep_framework::scene::Rect;

/// One for each size, in the same order. They fill `room` without gaps. Largest first looks best.
pub fn layout(sizes: &[u64], room: Rect) -> Vec<Rect> {
    let total: f64 = sizes.iter().map(|s| *s as f64).sum();
    if total <= 0.0 || room.w <= 0.0 || room.h <= 0.0 {
        return vec![Rect::new(room.x, room.y, 0.0, 0.0); sizes.len()];
    }
    let scale = room.w as f64 * room.h as f64 / total;
    let areas: Vec<f64> = sizes.iter().map(|s| *s as f64 * scale).collect();
    let (mut out, mut left) = (Vec::with_capacity(sizes.len()), room);
    let mut at = 0;
    while at < areas.len() {
        // A row along the shorter side takes more as long as that makes it squarer.
        let side = left.w.min(left.h).max(0.001) as f64;
        let (mut end, mut sum) = (at + 1, areas[at]);
        while end < areas.len() && worst(&areas[at..=end], sum + areas[end], side) <= worst(&areas[at..end], sum, side)
        {
            sum += areas[end];
            end += 1;
        }
        let across = left.w >= left.h;
        let thick = ((sum / side) as f32).min(if across { left.w } else { left.h });
        let mut along = 0.0;
        for area in &areas[at..end] {
            let long = if sum > 0.0 { (side * area / sum) as f32 } else { 0.0 };
            out.push(if across {
                Rect::new(left.x, left.y + along, thick, long)
            } else {
                Rect::new(left.x + along, left.y, long, thick)
            });
            along += long;
        }
        left = if across {
            Rect::new(left.x + thick, left.y, left.w - thick, left.h)
        } else {
            Rect::new(left.x, left.y + thick, left.w, left.h - thick)
        };
        at = end;
    }
    out
}

/// How far from a square the worst one in a row is.
fn worst(row: &[f64], sum: f64, side: f64) -> f64 {
    let ratio = |area: f64| {
        let (thick, long) = (sum / side, side * area / sum.max(f64::MIN_POSITIVE));
        if thick <= 0.0 || long <= 0.0 { f64::MAX } else { (thick / long).max(long / thick) }
    };
    row.iter().map(|a| ratio(*a)).fold(1.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_are_in_proportion_and_fill_the_room() {
        let (sizes, room) = ([600, 600, 400, 300, 200, 200, 100], Rect::new(10.0, 20.0, 600.0, 400.0));
        let rects = layout(&sizes, room);
        for (size, r) in sizes.iter().zip(&rects) {
            assert!((r.w * r.h - *size as f32 * 100.0).abs() < 5.0, "{size}: {r:?}");
            assert!((r.w / r.h).max(r.h / r.w) < 3.0, "{r:?}");
            assert!(r.x >= 9.99 && r.y >= 19.99 && r.right() <= 610.01 && r.bottom() <= 420.01, "{r:?}");
        }
        for (i, a) in rects.iter().enumerate() {
            assert!(rects[i + 1..].iter().all(|b| {
                let both = a.intersect(*b);
                both.w * both.h < 0.1
            }));
        }
    }

    #[test]
    fn nothing_and_nowhere_are_fine() {
        assert_eq!(layout(&[], Rect::new(0.0, 0.0, 10.0, 10.0)), []);
        assert!(layout(&[0, 0], Rect::new(0.0, 0.0, 10.0, 10.0)).iter().all(|r| r.w == 0.0));
        assert!(layout(&[5, 0, 1], Rect::default()).iter().all(|r| r.w == 0.0));
        let rects = layout(&[u64::MAX / 4, 1, 0], Rect::new(0.0, 0.0, 100.0, 100.0));
        assert!(rects.iter().all(|r| r.w.is_finite() && r.h.is_finite() && r.w >= 0.0 && r.h >= 0.0), "{rects:?}");
    }
}
