//! 조준점 둘레의 집중 고리. 규칙은 focus.rs에 있고, 여기서는 남은 만큼만 그린다.
//! 색이 아니라 호의 길이와 굵기로 읽힌다. 다 닳으면 눈금만 남는다.
use super::{fade, BRASS, INK, PALE, TAU};
use macroquad::prelude::*;

/// 고리를 이루는 토막. 네 토막마다 눈금이 하나씩 선다.
const PARTS: usize = 40;

/// `share`는 남은 집중(1이 가득), `open`은 고리가 펼쳐진 정도.
pub(super) fn draw(at: Vec2, radius: f32, share: f32, open: f32) {
    let r = radius + 10. * (1. - open);
    let dir = |k: f32| Vec2::from_angle(k * TAU - TAU * 0.25);
    let arc = |from: f32, to: f32, w: f32, c: Color| {
        let n = ((to - from) * PARTS as f32).ceil().max(1.) as usize;
        for i in 0..n {
            let k = |i: usize| from + (to - from) * i as f32 / n as f32;
            let (a, b) = (at + dir(k(i)) * r, at + dir(k(i + 1)) * r);
            draw_line(a.x, a.y, b.x, b.y, w, c);
            // 토막이 만나는 자리의 틈을 메운다.
            draw_circle(b.x, b.y, w * 0.5, c);
        }
    };
    arc(0., 1., 9., fade(INK, 0.72 * open));
    for i in 0..4 {
        let u = dir(i as f32 * 0.25);
        let (a, b) = (at + u * (r - 4.), at + u * (r + 4.));
        draw_line(a.x, a.y, b.x, b.y, 2., fade(PALE, 0.75 * open));
    }
    if share > 0.004 {
        // 얼마 안 남으면 호가 굵어지며 밝아진다.
        let low = (1. - share / 0.3).clamp(0., 1.);
        let c = if low > 0. { WHITE } else { BRASS };
        arc(0., share, 5. + 2.5 * low, fade(c, open));
        let tip = at + dir(share) * r;
        draw_circle(tip.x, tip.y, 5.5, INK);
        draw_circle(tip.x, tip.y, 3.8, fade(WHITE, open));
    }
}

/// 차오르는 틱과, 다 찬 뒤 옅어지는 틱.
const FILL: f32 = 12.;
const EBB: f32 = 9.;
/// 이만큼은 더 차야 알린다. 가득 찬 채 건 것은 알릴 것이 없다.
const NOTE: f32 = 0.08;
/// 이어 걸어 더 찬 집중. 다음에 겨눌 때 고리가 넉넉한 까닭을 거는 순간에 보인다.
#[derive(Default)]
pub(super) struct Refill {
    /// 앞 틱의 이어 건 수와 남은 집중. 막 켠 화면에서는 모른다.
    was: Option<(u8, f32)>,
    /// 차기 앞뒤의 집중과 지난 틱.
    rise: Option<(f32, f32, f32)>,
}
impl Refill {
    /// `run`은 땅에 내려서지 않고 이어 건 수, `left`는 남은 집중.
    pub(super) fn tick(&mut self, run: u8, left: f32) {
        self.rise = self
            .rise
            .map(|(a, b, age)| (a, b, age + 1.))
            .filter(|r| r.2 < FILL + EBB);
        if let Some((ago, had)) = self.was.replace((run, left)) {
            if run > ago && run > 1 && left - had > NOTE {
                self.rise = Some((had, left, 0.));
            }
        }
    }
    /// 보일 집중과 고리의 짙기.
    pub(super) fn now(&self, alpha: f32) -> Option<(f32, f32)> {
        let (from, to, age) = self.rise?;
        let age = age + alpha;
        let k = 1. - (1. - (age / FILL).min(1.)).powi(3);
        let open = 1. - ((age - FILL) / EBB).clamp(0., 1.);
        Some((from + (to - from) * k, open))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 땅에서 건 첫 줄과 이미 가득 찬 채 건 줄은 알리지 않고, 이어 걸어 더 찬 때만 한 번 차오르고 사라진다.
    #[test]
    fn only_a_run_of_hooks_that_fills_focus_shows() {
        let mut r = Refill::default();
        r.tick(0, 0.2);
        r.tick(1, 0.7);
        assert!(r.now(0.).is_none());
        r.tick(1, 1.);
        r.tick(2, 1.);
        assert!(r.now(0.).is_none());
        r.tick(2, 0.1);
        r.tick(3, 0.85);
        let (mut last, mut n) = (0., 0);
        while let Some((share, _)) = r.now(0.) {
            assert!((0.1..=0.85).contains(&share) && share >= last);
            (last, n) = (share, n + 1);
            r.tick(3, 0.85);
        }
        assert!(n as f32 == FILL + EBB && last > 0.849, "{n} {last}");
    }
}
