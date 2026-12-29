//! 집게의 몸짓. 그림 한 장(`clamp.png`)의 숨쉬기 여덟 칸과 입 벌리기 여덟 칸을 쓰고,
//! 다리는 여기서 그린다. 디딘 발이 바닥의 한 자리에 붙어 있어야 해서다.
//! 규칙은 읽기만 한다. 언제 물고 어디가 아픈지는 `foe.rs`가 정한다.
use super::super::foe::{Foe, Mood, Way};
use super::{ease::Flinch, mix};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// 다리 한 바퀴에 나아가는 거리의 8분의 1. 이만큼 움직일 때마다 한 칸 넘긴다.
const PACE: f32 = 3.;
/// 몸 가운데에서 디딘 발끝까지.
const TALL: f32 = 22.;
/// 다리마다 쉬는 자리(왼쪽을 볼 때), 먼 쪽인지, 걸음의 어디쯤인지.
const LEGS: [(f32, bool, f32); 4] = [
    (-7., true, 0.5),
    (22., true, 0.),
    (-19., false, 0.),
    (9., false, 0.5),
];
/// 한 바퀴에서 발이 땅에 붙어 있는 몫.
const PLANT: f32 = 0.6;
/// 그림 가운데에서 등의 고리까지. 왼쪽을 볼 때의 자리다.
const LOOP: Vec2 = vec2(14., -23.);

/// 한 틱의 모습. 두 틱 사이는 섞어 그린다.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    at: Vec2,
    /// 보는 쪽. 돌아설 때 -1과 1 사이를 지난다.
    side: f32,
    turn: f32,
    grow: Vec2,
    /// 입을 벌린 정도(0~1).
    jaw: f32,
    pace: f32,
    /// 걷느라 발을 드는 정도와, 떠서 다리를 접은 정도.
    gait: f32,
    tuck: f32,
    /// 걸으며 몸이 들린 높이. 발은 따라 들리지 않는다.
    rise: f32,
    /// 메뚜기처럼 긴 뒷다리로 뛰는가. 색이 아니라 윤곽으로 갈린다.
    springs: bool,
    /// 뛰려고 웅크린 정도. 몸이 낮아져도 무릎은 높이 남는다.
    coil: f32,
    /// 딛거나 막 뛰어오른 바닥. 기운 몸의 발도 이 밑으로 내려가지 않는다. 높이 뜨면 없다.
    floor: Option<f32>,
}
#[derive(Clone, Debug, Default)]
pub struct Crab {
    was: Look,
    now: Look,
    pace: f32,
    /// 바닥에 떨어지거나 맞은 뒤의 눌림. 1이면 가장 납작하다.
    flat: f32,
    bounce: f32,
    hop: f32,
    seen: Option<(Mood, u16)>,
    pub flinch: Flinch,
    /// 이 틱에 돌진을 마치고 내려앉았다. 먼지를 일으킨다.
    pub thud: bool,
    /// 덮치러 뛰어올라 아직 바닥에 닿지 않았다.
    falls: bool,
}
fn toward(a: &mut f32, b: f32, step: f32) {
    *a += (b - *a).clamp(-step, step);
}
impl Crab {
    /// `hand`는 줄을 당기는 주인공의 자리다.
    pub fn tick(&mut self, f: &Foe, hand: Vec2) {
        if self.seen.is_none_or(|(mood, _)| mood != Mood::Stunned) {
            // 여러 바퀴 돈 각도를 한 바퀴 안으로 줄인다. 보이는 모습은 같다.
            self.now.turn -= (self.now.turn / (PI * 2.)).round() * PI * 2.;
        }
        self.was = self.now;
        self.thud = false;
        let size = f.size();
        let foot = f.at + vec2(size.x * 0.5, size.y);
        let last = self.seen.map(|(mood, _)| mood);
        if self.seen == Some((f.mood, f.age)) {
            return;
        }
        self.seen = Some((f.mood, f.age));
        let age = f.age as f32;
        let fresh = last.is_none();
        if fresh {
            self.now.side = f.face;
            self.now.grow = Vec2::ONE;
        }
        // 맞은 틱에는 눌렸다가 튕겨 돌아온다.
        if f.flash == 6 {
            self.bounce += 0.24;
        }
        // 규칙이 공중에서 쉬기 시작해도 바닥에 닿은 틱에 내려앉는다.
        self.falls |= f.mood == Mood::Strike && !f.ground;
        if self.falls && f.ground && matches!(f.mood, Mood::Strike | Mood::Rest) {
            self.bounce += 0.34;
            self.thud = true;
            self.falls = false;
        }
        if (f.mood == Mood::Stunned) != (last == Some(Mood::Stunned)) && !fresh {
            self.hop = 1.;
        }
        self.bounce -= self.flat * 0.3;
        self.bounce *= 0.72;
        self.flat += self.bounce;
        self.hop = (self.hop - 0.11).max(0.);

        let n = &mut self.now;
        toward(&mut n.side, f.face, 0.4);
        let s = if n.side < 0. { -1. } else { 1. };
        // 앞으로 걸을 때만 다리를 놀린다. 밀려날 때는 미끄러진다.
        let ahead = f.v.x * f.face;
        if f.ground && ahead > 0.2 {
            self.pace += ahead / PACE;
        }
        let bob = (self.pace * PI / 4.).sin().abs() * ahead.clamp(0., 1.) * 2.2;
        let busy = f.mood == Mood::Stunned || f.ground && ahead > 0.2;
        toward(&mut n.gait, f32::from(u8::from(busy)), 0.14);
        let bites = f.way == Way::Bite;
        let air = matches!(f.mood, Mood::Strike | Mood::Pulled | Mood::Flung) && !bites;
        toward(&mut n.tuck, f32::from(u8::from(air)), 0.22);
        let mut lift = vec2(0., 0.);
        let mut spin = None;
        let (turn, grow, jaw, rate) = match f.mood {
            Mood::Tell => {
                // 뒤로 물러나 납작 웅크리며 입을 벌린다. 색이 아니라 꼴로 읽힌다.
                let k = (age / f.tell() as f32).min(1.);
                let low = (k * 1.5).min(1.);
                lift.x = -s * 8. * low * low + (age * 2.4).sin() * 1.8 * k;
                // 뛰는 집게는 고개를 들지 않고 배를 바닥에 붙인다. 무릎만 높이 남는다.
                let (tip, press) = if f.springs { (0.2, 2.) } else { (0.3, 0.) };
                lift.y = press * low;
                (
                    -s * tip * low,
                    vec2(1.08 + 0.12 * low, 1.1 - 0.2 * low),
                    low,
                    0.2,
                )
            }
            Mood::Strike if bites => {
                // 선 자리에서 몸을 던져 물고 돌아온다.
                let k = ((age + 1.) / 8.).min(1.);
                lift.x = s * 20. * (PI * k.sqrt()).sin();
                (s * 0.12, vec2(1.2, 0.96), 1. - k, 0.4)
            }
            Mood::Strike => {
                // 날아가는 쪽으로 몸을 늘이고, 떨어지며 입부터 내리꽂는다.
                let nose = f.v.y.atan2(f.v.x.abs().max(5.)).clamp(-0.7, 0.7);
                (s * nose, vec2(1.26, 1.06), 1., 0.34)
            }
            Mood::Rest => {
                // 딱 물고, 숨을 고른다.
                let pant = (age * 0.42).sin() * 0.045 * (1. - age / 40.).max(0.);
                (0., vec2(1. - pant, 1. + pant), 0., 0.3)
            }
            Mood::Stunned => {
                // 뒤집혀 버둥대다가, 일어나기 전에 크게 흔든다.
                self.pace += 0.45;
                let rock = 0.09 + 0.2 * ((age - 48.) / 18.).clamp(0., 1.);
                (PI * s + (age * 0.32).sin() * rock, Vec2::ONE, 0.12, 0.42)
            }
            Mood::Pulled => {
                // 등의 고리가 줄에 걸려 앞장선다.
                let d = hand - f.mid();
                let ring = vec2(-LOOP.x * s, LOOP.y);
                let aim = d.y.atan2(d.x) - ring.y.atan2(ring.x);
                spin = Some((aim + PI).rem_euclid(PI * 2.) - PI);
                (0., vec2(0.96, 1.04), 0.35 + 0.25 * (age * 0.9).sin(), 0.5)
            }
            Mood::Flung => {
                spin = Some(n.turn + 0.5 * s);
                (0., vec2(1.05, 1.05), 0.7, 0.5)
            }
            _ => {
                lift.y = -bob;
                (0., Vec2::ONE, 0., 0.4)
            }
        };
        match spin {
            // 끌릴 때는 가까운 쪽으로 돈다.
            Some(aim) if f.mood == Mood::Pulled => {
                let gap = (aim - n.turn + PI).rem_euclid(PI * 2.) - PI;
                n.turn += gap.clamp(-rate, rate);
            }
            Some(turn) => n.turn = turn,
            None => {
                // 던져져 여러 바퀴 돈 뒤에도 가까운 쪽으로 돌아온다.
                let gap = if f.mood == Mood::Stunned {
                    turn - n.turn
                } else {
                    (turn - n.turn + PI).rem_euclid(PI * 2.) - PI
                };
                n.turn += gap.clamp(-rate, rate);
            }
        }
        n.grow += (grow - n.grow) * 0.45;
        toward(
            &mut n.jaw,
            jaw,
            if f.mood == Mood::Rest { 0.4 } else { 0.16 },
        );
        n.pace = self.pace;
        n.springs = f.springs;
        // 막 뛰어오른 몸이 고개를 들어도 뒷발이 떠난 바닥 밑으로 들어가지 않는다.
        n.floor = match f.mood {
            _ if f.ground => Some(foot.y),
            Mood::Strike => n.floor.filter(|y| (0. ..60.).contains(&(y - foot.y))),
            _ => None,
        };
        toward(&mut n.coil, f32::from(u8::from(f.mood == Mood::Tell)), 0.12);
        n.rise = -lift.y;
        let flat = self.flat.clamp(-0.3, 0.3);
        // 옆으로 돌아선 만큼 바닥에서 띄운다. 모서리가 땅을 파고들지 않는다.
        let tall = TALL * n.grow.y * (1. - flat) + 13. * n.turn.sin().abs();
        let hop = (self.hop * PI).sin() * 13.;
        n.at = match f.mood {
            Mood::Pulled => {
                let ring = Vec2::from_angle(n.turn).rotate(vec2(-LOOP.x * s, LOOP.y));
                let at = f.mid() - ring * (age / 5.).min(1.) * 0.7;
                // 바닥에서 끌려 올 때 몸이 땅을 파고들지 않게 한다.
                vec2(at.x, at.y.min(foot.y - 27.))
            }
            Mood::Flung => f.mid(),
            _ => foot - vec2(0., tall + hop) + lift,
        };
        if fresh {
            self.was = self.now;
        }
    }
    /// 머리 위로 들린 동안. 끌려오던 각도에서 바로 선 각도로 몇 틱에 걸쳐 돈다.
    pub fn hold(&mut self, f: &Foe, at: Vec2, turned: bool) {
        self.was = self.now;
        let fresh = self.seen.is_none();
        let n = &mut self.now;
        if fresh {
            n.side = f.face;
            n.grow = Vec2::ONE;
        }
        n.side = if (n.side < 0.) != turned { -1. } else { 1. };
        n.turn = (n.turn + PI).rem_euclid(PI * 2.) - PI;
        toward(&mut n.turn, 0., 0.62);
        // 들린 몸은 조금 작게 그린다.
        n.grow += (Vec2::splat(0.75) - n.grow) * 0.4;
        n.at = at;
        self.seen = Some((f.mood, f.age));
        if fresh {
            self.was = self.now;
        }
    }
    /// 들린 몸의 각도, 보는 쪽, 크기.
    pub fn held(&self) -> (f32, bool, Vec2) {
        (self.now.turn, self.now.side > 0., self.now.grow)
    }
    /// 맞은 쪽의 반대로 밀려 그려지는 만큼.
    pub fn shoved(&self, alpha: f32) -> Vec2 {
        let (press, shove) = (self.flinch.press(alpha), self.flinch.shove(alpha));
        vec2(11. * shove + self.flinch.buzz(), 5. * press)
    }
    pub fn draw(&self, art: &Texture2D, alpha: f32, tint: Color) {
        let (a, b) = (&self.was, &self.now);
        let f = |a: f32, b: f32| a + (b - a) * alpha;
        let side = f(a.side, b.side);
        let (press, shove) = (self.flinch.press(alpha), self.flinch.shove(alpha));
        let flat = (self.flat + 0.3 * press).clamp(-0.3, 0.36);
        let grow =
            mix(a.grow, b.grow, alpha) * vec2((1. + flat * 0.45) * side.abs().max(0.6), 1. - flat);
        let jaw = f(a.jaw, b.jaw);
        let (frame, row) = if jaw > 0.07 {
            ((jaw * 7.).round().clamp(0., 7.), 1.)
        } else {
            (self.pace.rem_euclid(8.).floor(), 0.)
        };
        let dims = vec2(80., 64.) * grow;
        // 맞은 쪽의 반대로 밀리며 기운다.
        let at = mix(a.at, b.at, alpha) + self.shoved(alpha);
        let turn = f(a.turn, b.turn) + 0.12 * shove;
        let l = Look {
            pace: f(a.pace, b.pace),
            gait: f(a.gait, b.gait),
            tuck: f(a.tuck, b.tuck),
            rise: f(a.rise, b.rise),
            coil: f(a.coil, b.coil),
            ..*b
        };
        let flip = if side > 0. { -1. } else { 1. };
        let spin = Vec2::from_angle(turn);
        let place = |p: Vec2| {
            let p = at + spin.rotate(vec2(p.x * flip, p.y) * grow);
            vec2(p.x, l.floor.map_or(p.y, |y| p.y.min(y)))
        };
        if l.springs {
            spring(&l, true, tint, place);
        }
        legs(&l, tint, place);
        draw_texture_ex(
            art,
            at.x - dims.x / 2.,
            at.y - dims.y / 2.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(frame * 160., row * 128., 160., 128.)),
                dest_size: Some(dims),
                rotation: turn,
                flip_x: side > 0.,
                ..Default::default()
            },
        );
        if l.springs {
            spring(&l, false, tint, place);
        }
    }
}

/// 걸음의 한 때에 발이 쉬는 자리에서 벗어난 만큼. 디딘 동안에는 몸이 나아간 만큼
/// 정확히 뒤로 간다. 두 번째 값은 땅에서 든 높이다.
fn stride(k: f32) -> (f32, f32) {
    let reach = PACE * 8. * PLANT * 0.5;
    let k = k.rem_euclid(1.);
    if k < PLANT {
        (reach * (2. * k / PLANT - 1.), 0.)
    } else {
        let u = (k - PLANT) / (1. - PLANT);
        (reach * (PI * u).cos(), 8.5 * (PI * u).sin())
    }
}
/// 뛰는 집게의 뒷다리 하나에서 엉덩이, 무릎, 발끝. 등의 고리를 가리지 않게 그 뒤에 선다.
/// 뛰면 뒤로 곧게 편다.
fn hind(l: &Look, far: bool) -> [Vec2; 3] {
    let aside = if far { 7. } else { 0. };
    let (x, up) = stride(l.pace / 8. + if far { 0. } else { 0.5 });
    let hip = vec2(21. + aside * 0.5, 3.);
    let bent = vec2(33. + aside - l.coil * 3., -27. - l.coil * 12.);
    let sole = vec2(
        44. + aside + x * 0.6 - l.coil * 4.,
        TALL + l.rise - up * l.gait,
    );
    [
        hip,
        bent.lerp(vec2(32., 8.), l.tuck),
        sole.lerp(vec2(56. + aside, 19.), l.tuck),
    ]
}
fn spring(l: &Look, far: bool, tint: Color, place: impl Fn(Vec2) -> Vec2) {
    let shade = |c: Color| Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a);
    let ink = shade(color_u8!(16, 24, 44, 255));
    let brass = shade(color_u8!(245, 163, 46, 255));
    let fill = shade(if far {
        color_u8!(41, 81, 106, 255)
    } else {
        color_u8!(219, 169, 115, 255)
    });
    let [hip, knee, sole] = hind(l, far);
    // 허벅지는 굵고 정강이는 발끝으로 뾰족하다.
    for (edge, c) in [(1.8, ink), (0., fill)] {
        for (a, b, wide, thin) in [(hip, knee, 4.4, 2.2), (knee, sole, 2.2, 0.6)] {
            let n = (b - a).normalize_or_zero().perp();
            let (u, v) = (n * (wide + edge), n * (thin + edge));
            let [p, q, r, s] = [a + u, a - u, b + v, b - v].map(&place);
            draw_triangle(p, q, r, c);
            draw_triangle(q, r, s, c);
        }
    }
    let at = place(knee);
    draw_circle(at.x, at.y, 4.2, ink);
    draw_circle(at.x, at.y, 2.3, brass);
}
/// 네 다리. 가까운 둘은 밝고 먼 둘은 어둡다. 색을 가리지 않아도 밝기로 갈린다.
fn legs(l: &Look, tint: Color, place: impl Fn(Vec2) -> Vec2) {
    let shade = |c: Color| Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a);
    let ink = shade(color_u8!(16, 24, 44, 255));
    let navy = shade(color_u8!(27, 48, 71, 255));
    let brass = shade(color_u8!(245, 163, 46, 255));
    for (rest, far, share) in LEGS {
        if l.springs && rest > 0. {
            continue;
        }
        let (x, up) = stride(l.pace / 8. + share);
        let x = rest + x * (1. - l.tuck * 0.7) + l.tuck * 7.;
        let y = TALL + l.rise - up * l.gait - l.tuck * 6.;
        let side = rest.signum();
        let hip = vec2(side * 6., 3.);
        let knee = vec2((rest + x) * 0.5 + side * 3., 4. + (y - TALL) * 0.35);
        let tip = vec2(x, y);
        let fill = shade(if far {
            color_u8!(41, 81, 106, 255)
        } else {
            color_u8!(219, 169, 115, 255)
        });
        let (h, k) = (place(hip), place(knee));
        let line = |w: f32, c| draw_line(h.x, h.y, k.x, k.y, w, c);
        let spike = |w: f32, end: Vec2, c| {
            let [a, b, t] = [knee - vec2(w, 0.), knee + vec2(w, 0.), end].map(&place);
            draw_triangle(a, b, t, c);
        };
        line(6., ink);
        line(3., navy);
        spike(4.8, tip, ink);
        spike(2.9, knee.lerp(tip, 0.8), fill);
        draw_circle(k.x, k.y, 3.2, ink);
        draw_circle(k.x, k.y, 1.8, brass);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{foe::Kind, Input, Stage, BODY};
    use super::*;

    fn watch(gap: f32, ticks: usize, mood: Mood) -> Vec<(Foe, Crab)> {
        let mut rows = vec!["#".repeat(50)];
        rows.extend(vec![format!("#{}#", ".".repeat(48)); 7]);
        rows.push(format!("#{}P{}#", ".".repeat(16), ".".repeat(31)));
        rows.push("#".repeat(50));
        let mut s = Stage::with(&rows.join("\n"));
        let mut f = Foe::new(Kind::Crab, s.hero.at + vec2(gap, BODY.y));
        f.mood = mood;
        s.foes = vec![f];
        let mut c = Crab::default();
        (0..ticks)
            .map(|_| {
                s.step(Input::default());
                s.events.clear();
                c.tick(&s.foes[0], s.hero.chest());
                (s.foes[0].clone(), c.clone())
            })
            .collect()
    }
    #[test]
    fn legs_follow_the_ground() {
        let seen = watch(420., 60, Mood::Walk);
        let gone = seen[0].0.at.x - seen[59].0.at.x;
        let steps = seen[59].1.pace - seen[0].1.pace;
        assert!(
            gone > 40. && (steps * PACE - gone).abs() < 3.,
            "{gone} {steps}"
        );
    }
    #[test]
    fn a_planted_boot_keeps_its_spot_while_the_body_passes() {
        let seen = watch(420., 60, Mood::Walk);
        for (_, _, share) in LEGS {
            let (mut held, mut lifted) = (0, 0);
            for w in seen.windows(2) {
                let k = |c: &Crab| (c.now.pace / 8. + share).rem_euclid(1.);
                let (a, b) = (stride(k(&w[0].1)), stride(k(&w[1].1)));
                let moved = w[1].0.at.x - w[0].0.at.x;
                if a.1 == 0. && b.1 == 0. && k(&w[0].1) < k(&w[1].1) {
                    // 왼쪽으로 걷는 몸이 나아간 만큼 발은 몸에서 뒤로 간다.
                    assert!((b.0 - a.0 + moved).abs() < 0.05);
                    held += 1;
                } else if b.1 > 5. {
                    lifted += 1;
                }
            }
            assert!(held > 20 && lifted > 3, "{held} {lifted}");
        }
    }
    #[test]
    fn the_jaw_stays_open_until_the_leap_is_over() {
        let seen = watch(120., 140, Mood::Walk);
        let leap: Vec<_> = seen
            .iter()
            .filter(|(f, _)| f.mood == Mood::Strike)
            .collect();
        assert!(!leap.is_empty() && leap.iter().all(|(_, c)| c.now.jaw > 0.9));
        assert_eq!(seen.iter().filter(|(_, c)| c.thud).count(), 1);
        let shut = seen
            .iter()
            .find(|(f, _)| f.mood == Mood::Rest && f.age == 3);
        assert!(shut.unwrap().1.now.jaw < 0.05);
    }
    /// 막 뛰어오른 두 장에는 떠난 바닥을 기억해 뒷발이 그 밑으로 뻗지 않고, 높이 뜨면 잊는다.
    #[test]
    fn a_leap_pushes_off_the_floor_it_leaves() {
        let seen = watch(120., 140, Mood::Walk);
        let air: Vec<_> = seen
            .iter()
            .filter(|(f, _)| f.mood == Mood::Strike && !f.ground)
            .collect();
        let floor = air[0].1.now.floor.expect("떠난 바닥");
        assert!(air[..2].iter().all(|(_, c)| c.now.floor == Some(floor)));
        for (f, c) in air {
            let high = floor - (f.at.y + f.size().y);
            assert!(high < 60. || c.now.floor.is_none(), "{high}");
        }
    }
    /// 뛰는 집게는 무릎이 등의 고리보다 높고, 웅크리면 더 솟는다. 뛰면 다리가 뒤로 펴진다.
    #[test]
    fn the_leaping_one_reads_by_its_knees() {
        for far in [false, true] {
            let still = hind(&Look::default(), far);
            let coiled = hind(
                &Look {
                    coil: 1.,
                    ..Look::default()
                },
                far,
            );
            let flying = hind(
                &Look {
                    tuck: 1.,
                    ..Look::default()
                },
                far,
            );
            assert!(still[1].y < LOOP.y && coiled[1].y < still[1].y - 8.);
            assert!((still[2].y - TALL).abs() < 9. && still[1].x > LOOP.x + 14.);
            assert!(
                flying.windows(2).all(|w| w[1].x > w[0].x + 6.),
                "{flying:?}"
            );
        }
    }
    #[test]
    fn it_rolls_over_instead_of_flipping() {
        let seen = watch(200., 110, Mood::Stunned);
        for w in seen.windows(2) {
            assert!((w[1].1.was.turn - w[1].1.now.turn).abs() < 0.5);
            assert!((w[0].1.now.at - w[1].1.now.at).length() < 16.);
        }
        assert!((seen[30].1.now.turn.abs() - PI).abs() < 0.15);
        assert!(seen[80..].iter().any(|(_, c)| c.now.turn.abs() < 0.1));
    }
}
