//! 줄을 탄 공격의 빛. 보통 베기는 휜 초승달이고, 이것은 곧은 창과 앞으로 밀려가는 겹 활이다.
//! 색을 빼고 봐도 갈리게 모두 어두운 테를 두르고 속은 희다. 멈춘 동안에도 자란다.
use super::{fade, Look, Show, HOT, INK, PALE, THREAD};
use crate::{
    combat::Weapon,
    hook::{Stage, BODY},
    tow::{Feat, Trick},
};
use macroquad::prelude::*;

/// 길이 또렷한 틱과 다 사라지는 틱.
const HOLD: u8 = 7;
const LAST: u8 = 22;
pub(super) struct Blaze {
    feat: Feat,
    weapon: Weapon,
    age: u8,
    /// 멈춤을 뺀 틱. 길은 다 지나간 뒤에야 사그라든다.
    ran: u8,
    /// 꿰뚫은 길의 처음과 끝.
    from: Vec2,
    to: Vec2,
}
/// 무기마다 다른 굵기와 길이.
struct Heft {
    wide: f32,
    long: f32,
}
fn heft(w: Weapon) -> Heft {
    let (wide, long) = match w {
        Weapon::Sword => (1., 1.),
        Weapon::Spear => (0.62, 1.5),
        Weapon::Hammer => (1.7, 0.8),
    };
    Heft { wide, long }
}
/// 양 끝이 뾰족한 곧은 빛.
fn lens(a: Vec2, b: Vec2, wide: f32, c: Color) {
    let n = (b - a).normalize_or(Vec2::X).perp() * wide;
    let m = a.lerp(b, 0.68);
    draw_triangle(a, m + n, m - n, c);
    draw_triangle(b, m + n, m - n, c);
}
/// `dir` 쪽으로 배가 나온 활. 끝으로 갈수록 가늘다.
fn bow(at: Vec2, dir: Vec2, r: f32, wide: f32, c: Color) {
    const N: usize = 14;
    let side = dir.perp();
    let point = |i: usize| {
        let a = (i as f32 / N as f32 * 2. - 1.) * 1.05;
        let out = dir * a.cos() * 0.62 + side * a.sin();
        let thick = wide * (1. - (a / 1.05).powi(2)).max(0.);
        let p = at + out * r;
        (p - dir * thick, p + dir * thick * 0.25)
    };
    let mut last = point(0);
    for i in 1..=N {
        let next = point(i);
        draw_triangle(last.0, last.1, next.0, c);
        draw_triangle(last.1, next.0, next.1, c);
        last = next;
    }
}
/// 힘이 간 쪽으로만 부채처럼 터지는 조각. 흰 네 갈래 별은 쳐낼 때를 알리는 신호라, 닿은 자리에는 쓰지 않는다.
fn shards(at: Vec2, dir: Vec2, r: f32, grow: f32, c: Color) {
    for (deg, k) in [
        (-64f32, 0.6),
        (-37., 0.95),
        (-12., 1.15),
        (15., 1.25),
        (40., 0.85),
        (67., 0.55),
    ] {
        let d = dir.rotate(Vec2::from_angle(deg.to_radians()));
        let (near, far) = (at + d * (r * 0.3 - grow), at + d * (r * k + grow * 1.6));
        let n = d.perp() * (r * 0.1 + grow);
        let mid = near.lerp(far, 0.35);
        draw_triangle(near, mid + n, mid - n, c);
        draw_triangle(far, mid + n, mid - n, c);
    }
}
impl Blaze {
    pub fn step(now: &mut Option<Self>, s: &Stage) {
        let mid = s.hero.at + BODY * 0.5;
        if let Some(b) = now {
            b.age += 1;
            b.ran += u8::from(s.freeze == 0);
            let same = s.hero.feat.is_some_and(|f| f.id == b.feat.id);
            if same && (mid - b.to).dot(b.feat.dir) > 0. && b.feat.trick == Trick::Pierce {
                b.to = mid;
            }
            if b.ran >= LAST {
                *now = None;
            }
        }
        if let Some(f) = s.hero.feat.filter(|f| f.age == 0) {
            if now.as_ref().is_none_or(|b| b.feat.id != f.id) {
                *now = Some(Self {
                    feat: f,
                    weapon: s.weapon,
                    age: 0,
                    ran: 0,
                    from: mid,
                    to: mid,
                });
            }
        }
    }
    fn left(&self) -> f32 {
        let t = f32::from(self.ran.saturating_sub(HOLD)) / f32::from(LAST - HOLD);
        (1. - t).max(0.)
    }
    /// 몸 뒤의 빛. 꿰뚫고 온 길이다.
    pub fn under(&self) {
        if self.feat.trick != Trick::Pierce {
            return;
        }
        let (h, d, left) = (heft(self.weapon), self.feat.dir, self.left());
        let big = if self.feat.clean { 1.45 } else { 1. };
        let a = self.from - d * (70. * h.long * big);
        let b = self.to + d * (54. * h.long);
        // 옅어지지 않고 가늘어지며 사라진다. 어두운 데서도 밝은 데서도 끝까지 읽힌다.
        let wide = 11. * h.wide * big * left;
        // 지나간 자리가 두 줄로 벌어지며 사라진다.
        let part = d.perp() * (1. - left) * 15. * h.wide.max(1.);
        for side in [-1., 1.] {
            let o = part * side;
            lens(
                a + o - d * 5.,
                b + o + d * 5.,
                wide + 1. + 2.5 * left,
                fade(INK, 0.9),
            );
        }
        for side in [-1., 1.] {
            let o = part * side;
            lens(a + o, b + o, wide, HOT);
            lens(a + o, b + o, wide * 0.55, WHITE);
        }
    }
    /// 몸 앞의 빛. 닿은 자리에서 터진다.
    pub fn over(&self) {
        let (h, d) = (heft(self.weapon), self.feat.dir);
        let (at, age) = (self.feat.at, f32::from(self.age));
        let big = if self.feat.clean { 1.5 } else { 1. };
        let push = if self.feat.trick == Trick::Bounce {
            -d
        } else {
            d
        };
        let burst = (1. - age / 11.).max(0.);
        if burst > 0. {
            let r = (46. + 26. * (1. - burst)) * big * h.long.sqrt();
            let r = r * (0.6 + 0.4 * burst);
            shards(at, push, r, 3.5, fade(INK, 0.95));
            shards(at, push, r, 0., HOT);
            shards(at, push, r * 0.86, -r * 0.05, PALE);
        }
        // 힘이 간 쪽으로 활이 밀려간다. 딱 맞으면 겹이 는다.
        let bows = if self.feat.clean { 3 } else { 1 };
        for i in 0..bows {
            let t = age - i as f32 * 3.;
            let k = 1. - t / 18.;
            if t < 0. || k <= 0. {
                continue;
            }
            let go = 1. - k * k;
            let far = (30. + 120. * go) * h.long;
            let r = (30. + 22. * go) * big / h.long.sqrt();
            let wide = 13. * h.wide * k * big;
            bow(
                at + push * far,
                push,
                r + 3.,
                wide + 1. + 4. * k,
                fade(INK, 0.9),
            );
            bow(at + push * far, push, r, wide, PALE);
            bow(at + push * far, push, r, wide * 0.4, THREAD);
        }
    }
}
impl Show {
    pub(super) fn trick(&mut self, p: Vec2, trick: Trick, clean: bool) {
        let d = p - self.mid;
        let n = if clean { 16 } else { 8 };
        self.spray(p, n, 11., 11., HOT, Look::Spark, 18.);
        if trick == Trick::Bounce {
            self.spray(p, 8, 8., 9., PALE, Look::Spark, 14.);
        }
        self.jolt(if clean { 9. } else { 5. });
        self.lens
            .push(d.normalize_or(Vec2::X), if clean { 12. } else { 7. });
    }
}
