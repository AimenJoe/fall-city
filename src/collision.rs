//! Pure collision math, independent of rendering and device state.
#[derive(Clone, Copy, Debug, Default)]
pub struct Aabb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Aabb {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
    pub fn mid(self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn overlaps(self, o: Self) -> bool {
        self.x < o.right() && self.right() > o.x && self.y < o.bottom() && self.bottom() > o.y
    }
}
/// Axis-separated sweep: choose closest crossed solid; works at dash speed, independent of end overlap.
pub fn move_body(r: &mut Aabb, vx: f32, vy: f32, terrain: &[Aabb]) -> (bool, bool, bool) {
    let mut dx = vx;
    for &s in terrain {
        if r.y >= s.bottom() || r.bottom() <= s.y {
            continue;
        }
        if vx > 0.0 && r.right() <= s.x {
            dx = dx.min(s.x - r.right());
        }
        if vx < 0.0 && r.x >= s.right() {
            dx = dx.max(s.right() - r.x);
        }
    }
    r.x += dx;
    let mut dy = vy;
    for &s in terrain {
        if r.x >= s.right() || r.right() <= s.x {
            continue;
        }
        if vy > 0.0 && r.bottom() <= s.y {
            dy = dy.min(s.y - r.bottom());
        }
        if vy < 0.0 && r.y >= s.bottom() {
            dy = dy.max(s.bottom() - r.y);
        }
    }
    r.y += dy;
    (
        dx != vx,
        dy != vy,
        vy >= 0.0
            && terrain
                .iter()
                .any(|s| r.x < s.right() && r.right() > s.x && (r.bottom() - s.y).abs() < 0.01),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_body_cannot_tunnel() {
        let mut b = Aabb::new(0., 0., 10., 10.);
        let (s, _, _) = move_body(&mut b, 300., 0., &[Aabb::new(30., -10., 2., 50.)]);
        assert!(s);
        assert_eq!(b.x, 20.);
    }
    #[test]
    fn downward_sweep_lands() {
        let mut b = Aabb::new(0., 0., 10., 10.);
        let (_, _, ground) = move_body(&mut b, 0., 90., &[Aabb::new(-10., 40., 50., 4.)]);
        assert!(ground);
        assert_eq!(b.y, 30.);
    }
}
