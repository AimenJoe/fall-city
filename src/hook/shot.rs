//! 날아가는 갈고리. 처음 속도로 곧게 나가 점점 떨어지고, 처음 닿은 데에 걸린다.
//! 표시와 실제가 이 셈 하나를 쓴다. 표시는 `fly`로 끝까지 미리 날려 보고, 쏜 갈고리는 같은 걸음을 틱마다 하나씩 간다.
//! 까닭과 잰 값은 docs/decisions/0010, 수치는 tuning.rs의 `HOOK`.
use super::{Aim, Kind, Mark, Rope, Stage, Tile, T, TILE};
use macroquad::math::{vec2, Vec2};
/// 쏜 자리와 처음 속도, 틱마다 떨어지는 세기.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shot {
    pub from: Vec2,
    pub v: Vec2,
    pub drop: f32,
    /// 길의 위아래로 이만큼 가까운 적도 잡는다.
    pub grab: f32,
}
impl Shot {
    pub fn new(from: Vec2, dir: Vec2) -> Self {
        Self {
            from,
            v: dir * T.shot,
            drop: T.weight,
            grab: 0.,
        }
    }
    /// 앞으로 수평하게 쏘는 길.
    pub fn ahead(from: Vec2, dir: Vec2) -> Self {
        Self {
            grab: T.grab,
            ..Self::new(from, dir)
        }
    }
    /// 던지는 길. 던진 적은 제 셈으로 날아서 표시만 곧게 긋는다.
    pub fn straight(from: Vec2, to: Vec2) -> Self {
        Self {
            from,
            v: (to - from).normalize_or_zero() * T.shot,
            drop: 0.,
            grab: 0.,
        }
    }
    /// `t`틱 뒤의 자리.
    pub fn at(&self, t: f32) -> Vec2 {
        self.from + self.v * t + vec2(0., 0.5 * self.drop * t * t)
    }
    pub fn speed(&self, t: f32) -> Vec2 {
        self.v + vec2(0., self.drop * t)
    }
    /// `to`를 지나는 길. 곧은 쪽과 높이 던지는 쪽 가운데 곧은 쪽이다. 너무 높거나 멀면 없다.
    pub fn toward(from: Vec2, to: Vec2) -> Option<Self> {
        let d = to - from;
        let g = T.weight;
        let a = T.shot * T.shot + g * d.y;
        let b = a * a - g * g * d.length_squared();
        if b < 0. || a <= 0. {
            return None;
        }
        // 두 수의 차로 구하면 가까운 데서 어긋나므로 곱으로 바꿔 푼다.
        let t = (2. * d.length_squared() / (a + b.sqrt())).sqrt();
        (t > 0.).then(|| Self {
            from,
            v: d / t - vec2(0., 0.5 * g * t),
            drop: g,
            grab: 0.,
        })
    }
}
impl Stage {
    /// 한 걸음(`a`에서 `b`)에 처음 닿는 것과, 걸음의 얼마에서 닿는가. `from`에서 줄이 닿는 데까지만 본다.
    fn touch(&self, shot: Shot, a: Vec2, b: Vec2) -> Option<(f32, Vec2, Mark)> {
        let from = shot.from;
        let d = b - a;
        let long = d.length();
        if long < 1e-3 {
            return None;
        }
        let stone = self.map.ray(a, d / long, long).map(|(at, c)| {
            let k = (at - a).length() / long;
            if self.map.get(c) == Tile::Crack {
                return (k, at + d / long * 12., Mark::Crack);
            }
            // 하늘에서 내려온 것이 맨 윗줄의 위쪽 면에 닿으면 끝자리에서 0보다 작아진다.
            let at = vec2(at.x, at.y.max(0.));
            // 몸에 닿은 벽에는 걸려도 제자리라 튕겨 나온다.
            let hug =
                (at.x / TILE - (at.x / TILE).round()).abs() < 0.01 && (at.x - from.x).abs() < T.hug;
            let near = (at - from).length() < if hug { T.climb } else { 50. };
            (k, at, if near { Mark::Empty } else { Mark::Wall })
        });
        let foes = self.foes.iter().enumerate().filter_map(|(i, f)| {
            if !f.alive() || f.mood == super::Mood::Flung || self.hero.holding == Some(i) {
                return None;
            }
            let wide = vec2(0., shot.grab);
            let k = enters(a, d, f.at - wide, f.size() + wide * 2.)?;
            let mark = match f.kind {
                Kind::Crab => Mark::Crab(i),
                Kind::Guard => Mark::Guard(i),
            };
            Some((k, f.mid(), mark))
        });
        foes.chain(stone)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(k, ..)| (a + d * *k - from).length() <= T.range)
    }
    /// 끝까지 날려 본다. 아무 데도 안 닿으면 줄이 다 풀리거나 힘이 다한 자리다.
    pub(super) fn fly(&self, shot: Shot) -> Aim {
        let mut a = shot.from;
        for n in 0..T.flight {
            let b = shot.at(f32::from(n) + 1.);
            if let Some((k, at, mark)) = self.touch(shot, a, b) {
                let time = f32::from(n) + k;
                return Aim {
                    at,
                    mark,
                    shot,
                    time,
                };
            }
            if self.out(shot.from, b) {
                return Aim {
                    at: b,
                    mark: Mark::Empty,
                    shot,
                    time: f32::from(n) + 1.,
                };
            }
            a = b;
        }
        Aim {
            at: a,
            mark: Mark::Empty,
            shot,
            time: f32::from(T.flight),
        }
    }
    /// 줄이 다 풀렸거나 구간 밖으로 나갔는가.
    fn out(&self, from: Vec2, tip: Vec2) -> bool {
        (tip - from).length() > T.range
            || !(0. ..=self.map.w as f32 * TILE).contains(&tip.x)
            || tip.y > self.map.size().y
    }
    /// 쏜 갈고리의 한 틱. 겨눈 적이 움직이면 움직인 만큼 길의 끝도 함께 휜다.
    /// 표시가 적을 잡고 있었으면 그 적에 걸려야 하고, 적은 몇 틱에 몸 반쯤만 움직이기 때문이다.
    pub(super) fn soar(&mut self, tip: Vec2, aim: Aim, age: u8) {
        let t = f32::from(age) + 1.;
        let lead = match aim.mark {
            Mark::Crab(i) | Mark::Guard(i) if self.foes[i].alive() => {
                let k = (t / aim.time.max(1.)).min(1.);
                (self.foes[i].mid() - aim.at) * k * k
            }
            _ => Vec2::ZERO,
        };
        let next = aim.shot.at(t) + lead;
        if let Some((_, at, mark)) = self.touch(aim.shot, tip, next) {
            self.bite(at, mark);
        } else if age + 1 >= T.flight || self.out(aim.shot.from, next) {
            self.bite(next, Mark::Empty);
        } else {
            self.rope = Rope::Fly {
                tip: next,
                aim,
                age: age + 1,
            };
        }
    }
}
/// `a`에서 `d`만큼 가는 길이 네모(왼쪽 위, 크기)에 처음 드는 때. 이미 안이면 0이다.
fn enters(a: Vec2, d: Vec2, at: Vec2, size: Vec2) -> Option<f32> {
    let (mut first, mut last) = (0f32, 1f32);
    for (p, v, low, long) in [(a.x, d.x, at.x, size.x), (a.y, d.y, at.y, size.y)] {
        if v.abs() < 1e-4 {
            if p < low || p > low + long {
                return None;
            }
            continue;
        }
        let (x, y) = ((low - p) / v, (low + long - p) / v);
        first = first.max(x.min(y));
        last = last.min(x.max(y));
    }
    (first <= last).then_some(first)
}
