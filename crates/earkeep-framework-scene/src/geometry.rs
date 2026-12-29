#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn moved(self, x: f32, y: f32) -> Point {
        Point::new(self.x + x, self.y + y)
    }
    pub fn distance(self, other: Point) -> f32 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}
impl std::ops::Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.right() && p.y < self.bottom()
    }
    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
    pub fn intersect(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let (r, b) = (self.right().min(o.right()), self.bottom().min(o.bottom()));
        Rect::new(x, y, (r - x).max(0.0), (b - y).max(0.0))
    }
    /// Grown by `by` on every side.
    pub fn grow(&self, by: f32) -> Rect {
        Rect::new(self.x - by, self.y - by, (self.w + by * 2.0).max(0.0), (self.h + by * 2.0).max(0.0))
    }
    /// Without `sides`: top, right, bottom, left.
    pub fn inset(&self, [t, r, b, l]: [f32; 4]) -> Rect {
        Rect::new(self.x + l, self.y + t, (self.w - l - r).max(0.0), (self.h - t - b).max(0.0))
    }
    /// With its edges on whole physical pixels.
    pub fn snap(&self, scale: f32) -> Rect {
        let on = |v: f32| (v * scale).round() / scale;
        let (x, y) = (on(self.x), on(self.y));
        Rect::new(x, y, on(self.right()) - x, on(self.bottom()) - y)
    }
}

/// `x' = a x + c y + e`, `y' = b x + d y + f`, as in CSS's `matrix(a, b, c, d, e, f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine(pub [f32; 6]);
impl Affine {
    pub const IDENTITY: Affine = Affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub fn translate(x: f32, y: f32) -> Self {
        Affine([1.0, 0.0, 0.0, 1.0, x, y])
    }
    pub fn scale(x: f32, y: f32) -> Self {
        Affine([x, 0.0, 0.0, y, 0.0, 0.0])
    }
    pub fn rotate(radians: f32) -> Self {
        let (s, c) = radians.sin_cos();
        Affine([c, s, -s, c, 0.0, 0.0])
    }
    /// Applies `inner` first, then `self`.
    pub fn then_inner(&self, inner: &Affine) -> Affine {
        let ([a, b, c, d, e, f], [g, h, i, j, k, l]) = (self.0, inner.0);
        Affine([a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f])
    }
    pub fn apply(&self, p: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        Point::new(a * p.x + c * p.y + e, b * p.x + d * p.y + f)
    }
    /// How many times larger it makes things.
    pub fn zoom(&self) -> f32 {
        let [a, b, c, d, ..] = self.0;
        (a * d - b * c).abs().sqrt()
    }
    /// Whether it only moves and evenly scales, and turns and flips nothing.
    pub fn is_upright(&self) -> bool {
        let [a, b, c, d, ..] = self.0;
        b == 0.0 && c == 0.0 && a > 0.0 && (a - d).abs() < a * 1e-4
    }
    /// `None` when something is scaled to nothing.
    pub fn inverse(&self) -> Option<Affine> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        (det.abs() > 1e-9).then_some(Affine([
            d / det,
            -b / det,
            -c / det,
            a / det,
            (c * f - d * e) / det,
            (b * e - a * f) / det,
        ]))
    }
    /// The smallest upright rectangle around the transformed one.
    pub fn bounds(&self, r: Rect) -> Rect {
        if *self == Self::IDENTITY {
            return r;
        }
        let corners = [(r.x, r.y), (r.right(), r.y), (r.x, r.bottom()), (r.right(), r.bottom())]
            .map(|(x, y)| self.apply(Point::new(x, y)));
        let fold = |f: fn(f32, f32) -> f32, pick: fn(&Point) -> f32| corners.iter().map(pick).reduce(f).unwrap_or(0.0);
        let (x, y) = (fold(f32::min, |p| p.x), fold(f32::min, |p| p.y));
        Rect::new(x, y, fold(f32::max, |p| p.x) - x, fold(f32::max, |p| p.y) - y)
    }
}
