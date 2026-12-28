//! 목도리의 두 자락. 그림에 굽지 않고 목 뒤에 매달아 틱마다 움직인다.
//! 자세가 바뀌어도 천은 이어진다. 규칙은 읽지도 바꾸지도 않는다.
use super::super::{
    cel_map,
    map::{Cell, Map, TILE},
};
use super::mix;
use macroquad::prelude::*;

const KNOTS: usize = 9;
/// 자락마다 매듭 사이의 길이와 목에서의 반폭.
const TAILS: [(f32, f32); 2] = [(6.4, 3.), (5.5, 2.3)];
/// 그림 한 장의 한 변. 가장 긴 자락이 어느 쪽으로 뻗어도 들어온다.
const PAGE: usize = 120;
const INK: [u8; 4] = [10, 18, 36, 219];
const DARK: [u8; 4] = [106, 22, 48, 255];
const BODY: [u8; 4] = [168, 27, 47, 255];
const LIT: [u8; 4] = [233, 50, 46, 255];
const HEM: [u8; 4] = [196, 150, 146, 255];

pub(super) type Knots = [[Vec2; KNOTS]; 2];

pub(super) struct Cloth {
    tails: Tails,
    page: Texture2D,
}

#[derive(Default)]
struct Tails {
    was: Knots,
    now: Knots,
    /// 앞 틱의 자리. 빠르기를 따로 적지 않는다.
    last: Knots,
    time: f32,
    hung: bool,
    face: f32,
}

/// 천이 매달린 자리와 둘레의 사정.
pub(super) struct Pull<'a> {
    pub neck: Vec2,
    pub face: f32,
    pub map: &'a Map,
    /// 그림에 천이 함께 그려진 칸이면 그 자락들.
    pub painted: Option<Knots>,
    pub still: bool,
}

impl Cloth {
    pub(super) fn new() -> Self {
        let page = Texture2D::from_image(&Image::gen_image_color(PAGE as u16, PAGE as u16, BLANK));
        page.set_filter(FilterMode::Nearest);
        Self {
            tails: Tails::default(),
            page,
        }
    }
    pub(super) fn drop(&mut self) {
        self.tails.hung = false;
    }
    pub(super) fn tick(&mut self, p: &Pull) {
        self.tails.tick(p);
    }
    /// 점 격자를 몸의 점과 나란히 놓는다.
    pub(super) fn draw(&self, foot: Vec2, alpha: f32, tint: Color) {
        let t = &self.tails;
        let mut tails = t.now;
        for (k, tail) in tails.iter_mut().enumerate() {
            for (n, p) in tail.iter_mut().enumerate() {
                *p = mix(t.was[k][n], *p, alpha);
            }
        }
        let corner = foot + (tails[0][0] - foot).round() - Vec2::splat(PAGE as f32 * 0.5);
        let mut image = Image::gen_image_color(PAGE as u16, PAGE as u16, BLANK);
        for k in [1, 0] {
            let knots = tails[k].map(|p| p - corner);
            weave(&mut image, &knots, TAILS[k].1, t.face);
        }
        self.page.update(&image);
        draw_texture_ex(
            &self.page,
            corner.x,
            corner.y,
            tint,
            DrawTextureParams::default(),
        );
    }
}

impl Tails {
    /// 목 뒤에서 늘어진 처음 모습.
    fn hang(&mut self, neck: Vec2, face: f32) {
        for (k, (len, _)) in TAILS.iter().enumerate() {
            for (n, p) in self.now[k].iter_mut().enumerate() {
                *p = neck + vec2(-face * 0.92, 0.38) * *len * n as f32;
            }
        }
        (self.last, self.was, self.hung) = (self.now, self.now, true);
    }
    /// 규칙의 한 틱.
    fn tick(&mut self, p: &Pull) {
        self.was = self.now;
        if p.still && self.hung {
            return;
        }
        if !self.hung || (self.now[0][0] - p.neck).length() > 80. {
            self.hang(p.neck, p.face);
        }
        // 빠를수록 센 바람을 받아 더 잦게, 더 크게 펄럭인다.
        let rush = (p.neck - self.was[0][0]).length().min(14.);
        self.time += 1. + 0.15 * rush;
        self.face = p.face;
        if let Some(tails) = p.painted {
            // 함께 그려진 천을 따라가 두어, 그 칸이 끝나는 틱에 그대로 이어받는다.
            self.last = self.now;
            self.now = tails;
            for k in 0..2 {
                for n in 0..KNOTS {
                    let v = (self.now[k][n] - self.last[k][n]).clamp_length_max(5.);
                    self.last[k][n] = self.now[k][n] - v;
                }
            }
            return;
        }
        for (k, (len, _)) in TAILS.into_iter().enumerate() {
            let tail = &mut self.now[k];
            let before = *tail;
            for n in 1..KNOTS {
                let u = n as f32 / (KNOTS - 1) as f32;
                let v = (tail[n] - self.last[k][n]).clamp_length_max(26.) * 0.86;
                // 늘 등 뒤로 부는 바람에 물결이 목에서 끝으로 흘러간다.
                let wave = self.time * 0.17 - u * 5.4 - k as f32 * 0.9;
                let gust = 0.5 + 0.2 * (self.time * 0.031 + k as f32).sin();
                let wind = vec2(-p.face * gust, -0.10);
                let across = (before[n] - before[n - 1]).normalize_or_zero().perp();
                let flap = 0.36 + 0.1 * rush;
                let flap = across * -p.face * flap * wave.sin() * (0.3 + u);
                tail[n] += v + wind + flap + vec2(0., 0.26);
            }
            for _ in 0..8 {
                tail[0] = p.neck;
                for n in 1..KNOTS {
                    let d = tail[n] - tail[n - 1];
                    let gap = d.length().max(0.01) - len;
                    let pull = d / d.length().max(0.01) * gap;
                    if n == 1 {
                        tail[n] -= pull;
                    } else {
                        tail[n - 1] += pull * 0.5;
                        tail[n] -= pull * 0.5;
                    }
                }
                // 천은 꺾이지 않고 휜다.
                for n in 1..KNOTS - 1 {
                    let mid = (tail[n - 1] + tail[n + 1]) * 0.5;
                    let bow = (mid - tail[n]) * 0.12;
                    tail[n] += bow;
                }
            }
            tail[0] = p.neck;
            for n in 1..KNOTS {
                tail[n] = tail[n - 1] + (tail[n] - tail[n - 1]).clamp_length_max(TAILS[k].0 * 1.5);
                let hit = |at: Vec2| p.map.get(Cell::at(at)).blocks();
                if !hit(tail[n]) {
                    continue;
                }
                // 바닥에는 얹히고 벽은 따라 미끄러진다. 끼이면 앞 매듭에 접힌다.
                let top = Cell::at(tail[n]).1 as f32 * TILE - 0.5;
                let (new, old) = (tail[n], before[n]);
                let ways = [
                    vec2(new.x, top),
                    vec2(tail[n - 1].x, new.y),
                    vec2(new.x, tail[n - 1].y),
                ];
                let near = |q: &Vec2| (*q - tail[n - 1]).length() < TAILS[k].0 * 1.5 && !hit(*q);
                let on = old.y <= top + 6.;
                tail[n] = ways
                    .into_iter()
                    .skip(usize::from(!on))
                    .find(near)
                    .unwrap_or(tail[n - 1]);
            }
            self.last[k] = before;
        }
    }
}

/// 자락 하나를 점마다 칠한다. 가운데 줄에서 떨어진 만큼이 폭, 기운 쪽이 밝기다.
fn weave(image: &mut Image, knots: &[Vec2; KNOTS], half: f32, face: f32) {
    const FINE: usize = 4;
    let last = (KNOTS - 1) * FINE;
    let line: Vec<Vec2> = (0..=last)
        .map(|i| {
            let (n, t) = ((i / FINE).min(KNOTS - 2), i as f32 / FINE as f32);
            let t = t - n as f32;
            let at = |j: i32| knots[(n as i32 + j).clamp(0, KNOTS as i32 - 1) as usize];
            let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
            0.5 * (2. * b
                + (c - a) * t
                + (2. * a - 5. * b + 4. * c - d) * t * t
                + (3. * b - a - 3. * c + d) * t * t * t)
        })
        .collect();
    // 점마다 가장 가까운 자리: 거리에서 폭을 뺀 값, 자락의 어디, 어느 쪽.
    let mut near = vec![(f32::MAX, 0f32, 0f32); PAGE * PAGE];
    for i in 0..last {
        let (a, b) = (line[i], line[i + 1]);
        let (lo, hi) = (a.min(b) - half - 3., a.max(b) + half + 3.);
        let span = |v: f32| (v.max(0.) as usize).min(PAGE - 1);
        let d = b - a;
        for y in span(lo.y)..=span(hi.y) {
            for x in span(lo.x)..=span(hi.x) {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(d) / d.length_squared().max(0.01)).clamp(0., 1.);
                let u = (i as f32 + t) / last as f32;
                let off = p - (a + d * t);
                let wide = half * (1. - 0.52 * u.powi(3));
                let gap = off.length() - wide;
                let slot = &mut near[y * PAGE + x];
                if gap < slot.0 {
                    let side = d.perp_dot(off).signum() * off.length() / wide;
                    *slot = (gap, u, side);
                }
            }
        }
    }
    for (i, (gap, u, side)) in near.into_iter().enumerate() {
        if gap > 1.5 {
            continue;
        }
        let j = ((u * last as f32) as usize).min(last - 1);
        let d = (line[j + 1] - line[j]).normalize_or_zero();
        let color = if gap > 0. {
            let [r, g, b, a] = INK;
            [r, g, b, if gap > 0.9 { a / 3 } else { a }]
        } else {
            // 물결의 앞면은 밝고 뒷면은 어둡다. 밝은 띠는 위쪽 가장자리를 따라간다.
            let fold = side * face.signum();
            let slope = d.y + 0.16;
            if u > 0.9 && fold < 0.1 {
                HEM
            } else if fold > 0.62 || slope < -0.3 && fold > -0.1 {
                DARK
            } else if fold < 0.1 && slope > 0.12 && u > 0.12 {
                LIT
            } else {
                BODY
            }
        };
        let to = &mut image.bytes[i * 4..i * 4 + 4];
        if color[3] == 255 || to[3] < color[3] {
            to.copy_from_slice(&color);
        }
    }
}

/// 3연격 그림에 함께 그려진 자락을 매듭으로. `foot`은 발 가운데다.
pub(super) fn painted(cell: usize, foot: Vec2, face: f32) -> Knots {
    let mut out = [[Vec2::ZERO; KNOTS]; 2];
    for (tail, drawn) in out.iter_mut().zip(&cel_map::TAILS[cell]) {
        for (n, p) in tail.iter_mut().enumerate() {
            let at = |i: usize| Vec2::from(drawn[i]);
            let q = if n < 8 { at(n) } else { at(7) * 2. - at(6) };
            *p = foot + vec2(q.x * face, q.y);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{Input, Stage, BODY};
    /// 실제 구간을 마구 누비며, 천이 늘어나거나 벽을 뚫는지 본다.
    #[test]
    fn the_cloth_neither_stretches_nor_enters_a_wall() {
        let (mut s, mut cloth) = (Stage::new(), Tails::default());
        let mut seed = 7u32;
        let mut roll = move |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) % n
        };
        let (mut stick, mut held) = (Vec2::ZERO, 0);
        let mut reach = 0f32;
        for t in 0..6000 {
            let mut a = Input::default();
            if t % 24 == 0 {
                stick = vec2(roll(3) as f32 - 1., roll(3) as f32 - 1.);
                held = roll(3);
            }
            (a.stick, a.jump, a.hook) = (stick, t % 24 == 0 && held == 1, t % 24 == 0 && held == 2);
            (a.jump_held, a.hook_held, a.attack) = (held == 1, held == 2, roll(20) == 0);
            s.step(a);
            s.events.clear();
            let neck = s.hero.at + vec2(BODY.x * 0.5 - 6. * s.hero.face, 8.);
            cloth.tick(&Pull {
                neck,
                face: s.hero.face,
                map: &s.map,
                painted: None,
                still: s.freeze > 0,
            });
            if s.freeze > 0 {
                continue;
            }
            for (tail, (len, _)) in cloth.now.iter().zip(TAILS) {
                assert_eq!(tail[0], neck);
                for w in tail.windows(2) {
                    reach = reach.max((w[1] - w[0]).length() / len);
                    assert!(!s.map.get(Cell::at(w[1])).blocks(), "{t} {}", w[1]);
                }
            }
        }
        assert!(reach < 1.51, "{reach}");
    }
}
