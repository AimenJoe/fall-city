//! 화면이 주인공을 따라가고, 때린 쪽으로 밀렸다 돌아오는 셈. 그림에만 쓴다.
use super::mix;
use crate::hook::BODY;
use macroquad::prelude::*;

/// 뛰어오른 몸이 이만큼 솟을 때까지는 화면이 조금만 따라 올라간다.
const HOP: f32 = 165.;
const SHARE: f32 = 0.2;
/// 밀린 화면이 돌아오는 세기와 잦아드는 몫, 가장 멀리 밀리는 거리.
const PULL: f32 = 0.24;
const DAMP: f32 = 0.62;
const FAR: f32 = 11.;

/// 이번 틱의 주인공.
pub(super) struct Subject {
    pub at: Vec2,
    pub v: Vec2,
    pub ground: bool,
    /// 줄에 매달렸거나 바람을 타는 중이라 땅을 떠난 몸이다.
    pub loose: bool,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Lens {
    at: Vec2,
    was: Vec2,
    v: Vec2,
    lead: Vec2,
    pub zoom: f32,
    /// 뛰어오른 바닥의 높이.
    floor: Option<f32>,
    kick: Vec2,
    kicked: Vec2,
    kick_v: Vec2,
    /// 무너질 때처럼 방향이 없는 떨림.
    rumble: f32,
}
impl Lens {
    pub fn new(at: Vec2) -> Self {
        let at = at + BODY * 0.5;
        Self {
            at,
            was: at,
            zoom: 1.,
            ..Self::default()
        }
    }
    /// `dir` 쪽으로 `n`픽셀쯤 밀린다. 이어 맞혀도 `FAR`를 넘지 않는다.
    pub fn push(&mut self, dir: Vec2, n: f32) {
        self.kick_v = (self.kick_v + dir.normalize_or_zero() * n).clamp_length_max(FAR);
    }
    pub fn shake(&mut self, n: f32) {
        self.rumble = (self.rumble + n).min(1.);
    }
    /// `edges`는 화면 가운데가 갈 수 있는 왼쪽 위와 오른쪽 아래 끝이다.
    pub fn tick(&mut self, s: &Subject, edges: (Vec2, Vec2), rush: f32) {
        self.was = self.at;
        self.kicked = self.kick;
        self.kick_v = (self.kick_v - self.kick * PULL) * DAMP;
        self.kick = (self.kick + self.kick_v).clamp_length_max(FAR);
        self.rumble = (self.rumble - 0.035).max(0.);
        let speed = s.v.length();
        self.floor = match self.floor {
            _ if s.ground => Some(s.at.y),
            Some(y) if !s.loose && s.at.y < y + 8. && speed < rush + 4. => Some(y),
            _ => None,
        };
        let mid = s.at + BODY * 0.5;
        let rise = self.floor.map_or(0., |y| (y - s.at.y).max(0.));
        // 보통 점프에서는 뛰어오른 바닥을 보여 준다.
        let held = rise.min(HOP) * (1. - SHARE);
        let down = if s.v.y > 0. { 13. } else { 7. };
        let ahead = vec2(s.v.x * 13., s.v.y * down * f32::from(held == 0.))
            .clamp(vec2(-190., -90.), vec2(190., 210.));
        self.lead += (ahead - self.lead) * 0.35;
        // 끝에서 뚝 멈추지 않도록, 갈 곳을 미리 끝 안에 둔다.
        let goal = (mid + vec2(0., held) + self.lead).clamp(edges.0, edges.1);
        self.v = (self.v + (goal - self.at) * 0.085) * 0.58;
        self.at += self.v;
        let wide = 1. - 0.13 * ((speed - 8.) / 10.).clamp(0., 1.);
        self.zoom += (wide - self.zoom) * 0.035;
    }
    /// 화면 가운데가 놓일 자리. 벽 앞에서 멈추는 셈은 부른 쪽이 한다.
    pub fn at(&self, alpha: f32) -> Vec2 {
        mix(self.was, self.at, alpha)
    }
    pub fn jolt(&self, time: f32, alpha: f32) -> Vec2 {
        let t = time + alpha;
        let k = self.rumble * self.rumble * 9.;
        mix(self.kicked, self.kick, alpha) + vec2((t * 1.13).sin(), (t * 1.47).cos()) * k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_pushes_the_view_once_and_blows_do_not_add_up() {
        let still = Subject {
            at: Vec2::ZERO,
            v: Vec2::ZERO,
            ground: true,
            loose: false,
        };
        let mut l = Lens::new(Vec2::ZERO);
        let mut seen = vec![];
        for t in 0..90 {
            if t < 60 && t % 5 == 0 {
                l.push(Vec2::X, 7.);
            }
            l.tick(&still, (Vec2::splat(-9e3), Vec2::splat(9e3)), 9.);
            seen.push(l.jolt(t as f32, 1.));
        }
        assert!(seen[..4].iter().any(|p| p.x > 3.));
        assert!(seen.iter().all(|p| p.length() <= FAR + 0.01));
        assert!(seen[84].length() < 0.3, "{:?}", seen[84]);
    }
}
