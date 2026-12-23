//! The shapes of the loading indicator, as distances from the middle at even angles.
//!
//! The vertices and roundings are those of `MaterialShapes.kt` in androidx Compose Material 3, and
//! the rounding of a corner follows `RoundedPolygon.kt` in androidx graphics-shapes, without
//! smoothing. Both are Copyright The Android Open Source Project, Apache-2.0.

use std::f32::consts::{PI, TAU};

/// How many distances say one outline.
pub const AROUND: usize = 120;

/// `x`, `y` and how round the corner is.
type Vertex = (f32, f32, f32);

/// Vertices of one section, turned `reps` times about the middle of the unit square, or mirrored
/// into `2 * reps` of them.
fn repeated(section: &[Vertex], reps: usize, mirrored: bool) -> Vec<Vertex> {
    let turn = |(x, y, _): Vertex| ((y - 0.5).atan2(x - 0.5), (x - 0.5).hypot(y - 0.5));
    let at = |angle: f32, far: f32, round| (0.5 + far * angle.cos(), 0.5 + far * angle.sin(), round);
    let mut all = Vec::new();
    if mirrored {
        let part = PI / reps as f32;
        let first = turn(section[0]).0;
        for k in 0..reps * 2 {
            for index in 0..section.len() {
                let i = if k % 2 == 0 { index } else { section.len() - 1 - index };
                if i > 0 || k % 2 == 0 {
                    let (angle, far) = turn(section[i]);
                    let own = if k % 2 == 0 { angle } else { part - angle + 2.0 * first };
                    all.push(at(part * k as f32 + own, far, section[i].2));
                }
            }
        }
    } else {
        for k in 0..reps {
            for &vertex in section {
                let (angle, far) = turn(vertex);
                all.push(at(angle + TAU * k as f32 / reps as f32, far, vertex.2));
            }
        }
    }
    all
}

/// A star about zero: `tips` at radius 1 and as many corners between them at `inner`.
fn star(tips: usize, inner: f32, round: f32, turned: f32) -> Vec<Vertex> {
    (0..tips * 2)
        .map(|i| {
            let (angle, far) = (PI * i as f32 / tips as f32 + turned, if i % 2 == 0 { 1.0 } else { inner });
            (far * angle.cos(), far * angle.sin(), round)
        })
        .collect()
}

fn oval() -> Vec<(f32, f32)> {
    let (sin, cos) = (-PI / 4.0).sin_cos();
    (0..AROUND)
        .map(|i| {
            let angle = TAU * i as f32 / AROUND as f32;
            let (x, y) = (angle.cos(), 0.64 * angle.sin());
            (x * cos - y * sin, x * sin + y * cos)
        })
        .collect()
}

/// The outline with each corner as an arc. Where two corners want more of an edge than there is,
/// they share it.
fn rounded(corners: &[Vertex]) -> Vec<(f32, f32)> {
    let n = corners.len();
    let unit = |from: Vertex, to: Vertex| {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let long = x.hypot(y);
        (x / long, y / long, long)
    };
    // How much of each edge the rounding of a corner takes, and how much it would like to.
    let wants: Vec<f32> = (0..n)
        .map(|i| {
            let (a, v, b) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let (p, q) = (unit(v, a), unit(v, b));
            let cos = p.0 * q.0 + p.1 * q.1;
            let sin = (1.0 - cos * cos).max(0.0).sqrt();
            if sin > 1e-3 { v.2 * (cos + 1.0) / sin } else { 0.0 }
        })
        .collect();
    let share = |i: usize, j: usize| {
        let long = unit(corners[i], corners[j]).2;
        (long / (wants[i] + wants[j]).max(1e-6)).min(1.0)
    };
    let mut outline = Vec::new();
    for i in 0..n {
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        let v = corners[i];
        let (p, q) = (unit(v, corners[before]), unit(v, corners[after]));
        let cut = wants[i] * share(before, i).min(share(i, after));
        if cut <= 1e-5 {
            outline.push((v.0, v.1));
            continue;
        }
        let (from, to) = ((v.0 + p.0 * cut, v.1 + p.1 * cut), (v.0 + q.0 * cut, v.1 + q.1 * cut));
        let half = (p.0 * q.0 + p.1 * q.1).clamp(-1.0, 1.0).acos() / 2.0;
        let (radius, out) = (cut * half.tan(), cut / half.cos());
        let (bx, by) = (p.0 + q.0, p.1 + q.1);
        let middle = (v.0 + bx / bx.hypot(by) * out, v.1 + by / bx.hypot(by) * out);
        let start = (from.1 - middle.1).atan2(from.0 - middle.0);
        let mut sweep = (to.1 - middle.1).atan2(to.0 - middle.0) - start;
        sweep -= TAU * (sweep / TAU).round();
        outline.extend((0..=12).map(|k| {
            let angle = start + sweep * k as f32 / 12.0;
            (middle.0 + radius * angle.cos(), middle.1 + radius * angle.sin())
        }));
    }
    outline
}

/// How far the outline is from the middle of its bounds at each angle, with the larger side of the
/// bounds as 1.
fn distances(outline: &[(f32, f32)]) -> [f32; AROUND] {
    let bounds = outline.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
    });
    let middle = ((bounds[0] + bounds[2]) / 2.0, (bounds[1] + bounds[3]) / 2.0);
    let size = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]);
    std::array::from_fn(|i| {
        let (sin, cos) = (TAU * i as f32 / AROUND as f32).sin_cos();
        let mut far = 0.0_f32;
        for (k, a) in outline.iter().enumerate() {
            let b = outline[(k + 1) % outline.len()];
            let (a, b) = ((a.0 - middle.0, a.1 - middle.1), (b.0 - middle.0, b.1 - middle.1));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let across = cos * dy - sin * dx;
            if across.abs() < 1e-9 {
                continue;
            }
            let (along, on_edge) = ((a.0 * dy - a.1 * dx) / across, (a.0 * sin - a.1 * cos) / across);
            if (-1e-4..=1.0001).contains(&on_edge) {
                far = far.max(along);
            }
        }
        far / size
    })
}

/// In the order the indicator goes through them: soft burst, nine-sided cookie, pentagon, pill,
/// sunny, four-sided cookie and oval.
pub fn loading_shapes() -> [[f32; AROUND]; 7] {
    let soft_burst = repeated(&[(0.193, 0.277, 0.053), (0.176, 0.055, 0.053)], 10, false);
    let pentagon = repeated(&[(0.5, -0.009, 0.172), (1.03, 0.365, 0.164), (0.828, 0.97, 0.169)], 1, true);
    let pill = repeated(&[(0.961, 0.039, 0.426), (1.001, 0.428, 0.0), (1.0, 0.609, 1.0)], 2, true);
    let cookie_4 = repeated(&[(1.237, 1.236, 0.258), (0.5, 0.918, 0.233)], 4, false);
    [
        distances(&rounded(&soft_burst)),
        distances(&rounded(&star(9, 0.8, 0.5, -PI / 2.0))),
        distances(&rounded(&pentagon)),
        distances(&rounded(&pill)),
        distances(&rounded(&star(8, 0.8, 0.15, 0.0))),
        distances(&rounded(&cookie_4)),
        distances(&oval()),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_shape_is_closed_around_its_middle() {
        for (shape, all) in super::loading_shapes().iter().enumerate() {
            assert!(all.iter().all(|far| (0.2..0.75).contains(far)), "{shape}: {all:?}");
        }
    }
}
