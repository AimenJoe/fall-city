//! 몸이 딛고 부딪히는 땅. 한 화면 방은 네모 몇 개다.
//! 몸과 적과 탄은 땅에게만 묻는다. 방의 너비나 바닥의 높이를 숫자로 알지 않는다.
use crate::collision::{move_body, Aabb};
use macroquad::math::Vec2;

/// 막힌 것. 옆, 위아래, 그리고 바닥에 섰는가.
pub type Hit = (bool, bool, bool);

pub trait Ground {
    /// 적과 던진 몸을 옮긴다.
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit;
    /// 주인공을 옮긴다. `hung`은 줄에 매달렸는가.
    fn walk(&self, b: &mut Aabb, v: Vec2, hung: bool) -> Hit {
        let _ = hung;
        self.carry(b, v)
    }
    /// 바닥에 발이 닿아 있는가.
    fn stands(&self, b: &Aabb) -> bool;
    /// 돌에 묻히지 않았는가.
    fn clear(&self, b: &Aabb) -> bool;
    /// 줄에 끌려오거나 들린 적이 돌에 묻혔으면 주인공 `by` 곁의 빈자리로 꺼낸다.
    fn settle(&self, b: &mut Aabb, by: &Aabb);
    /// 왼쪽과 오른쪽 끝.
    fn span(&self) -> (f32, f32);
    /// 몸이 이보다 위로 가지 않는다.
    fn top(&self) -> f32 {
        f32::NEG_INFINITY
    }
    /// `dir` 쪽으로 한 걸음 더 가면 떨어지는가.
    fn brink(&self, _: &Aabb, _dir: f32) -> bool {
        false
    }
    /// 적이 사람을 알아보는가. 한 화면 방에서는 늘 서로 보인다.
    fn notices(&self, _foe: &Aabb, _hero: &Aabb) -> bool {
        true
    }
}
/// 한 화면 방.
impl<const N: usize> Ground for [Aabb; N] {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        move_body(b, v.x, v.y, self)
    }
    fn stands(&self, b: &Aabb) -> bool {
        self.iter()
            .any(|s| b.x < s.right() && b.right() > s.x && (b.bottom() - s.y).abs() < 0.01)
    }
    fn clear(&self, b: &Aabb) -> bool {
        !self.iter().any(|s| s.overlaps(*b))
    }
    fn settle(&self, b: &mut Aabb, _: &Aabb) {
        if let Some(s) = self.iter().find(|s| s.overlaps(*b)) {
            b.y = s.y - b.h;
        }
    }
    fn span(&self) -> (f32, f32) {
        (0., 960.)
    }
    fn top(&self) -> f32 {
        84.
    }
}
