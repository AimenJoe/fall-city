//! 집게의 몸짓. 그림 한 장(`clamp.png`)의 걷기 여덟 칸과 입 벌리기 여덟 칸을 쓴다.
//! 규칙은 읽기만 한다. 언제 물고 어디가 아픈지는 `foe.rs`가 정한다.
use super::super::foe::{Foe, Mood};
use super::mix;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// 다리 한 바퀴에 나아가는 거리의 8분의 1. 이만큼 움직일 때마다 한 칸 넘긴다.
const PACE: f32 = 2.7;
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
    /// 이 틱에 돌진을 마치고 내려앉았다. 먼지를 일으킨다.
    pub thud: bool,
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
        if f.mood == Mood::Rest && last == Some(Mood::Strike) {
            self.bounce += 0.34;
            self.thud = true;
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
        let mut lift = vec2(0., 0.);
        let mut spin = None;
        let (turn, grow, jaw, rate) = match f.mood {
            Mood::Tell => {
                // 뒤로 물러나 납작 웅크리며 입을 벌린다. 색이 아니라 꼴로 읽힌다.
                let k = (age / f.tell() as f32).min(1.);
                let low = (k * 1.5).min(1.);
                lift.x = -s * 8. * low * low + (age * 2.4).sin() * 1.8 * k;
                (
                    -s * 0.3 * low,
                    vec2(1.08 + 0.12 * low, 1.1 - 0.2 * low),
                    low,
                    0.2,
                )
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
        let flat = self.flat.clamp(-0.3, 0.42);
        // 옆으로 돌아선 만큼 바닥에서 띄운다. 모서리가 땅을 파고들지 않는다.
        let tall = 19. * n.grow.y * (1. - flat) + 13. * n.turn.sin().abs();
        let hop = (self.hop * PI).sin() * 13.;
        n.at = match f.mood {
            Mood::Pulled => {
                let ring = Vec2::from_angle(n.turn).rotate(vec2(-LOOP.x * s, LOOP.y));
                let at = f.mid() - ring * (age / 5.).min(1.) * 0.7;
                // 바닥에서 끌려 올 때 몸이 땅을 파고들지 않게 한다.
                vec2(at.x, at.y.min(foot.y - 24.))
            }
            Mood::Flung => f.mid(),
            _ => foot - vec2(0., tall + hop) + lift,
        };
        if fresh {
            self.was = self.now;
        }
    }
    pub fn draw(&self, art: &Texture2D, alpha: f32, tint: Color) {
        let (a, b) = (&self.was, &self.now);
        let f = |a: f32, b: f32| a + (b - a) * alpha;
        let side = f(a.side, b.side);
        let flat = self.flat.clamp(-0.3, 0.42);
        let grow =
            mix(a.grow, b.grow, alpha) * vec2((1. + flat * 0.45) * side.abs().max(0.6), 1. - flat);
        let jaw = f(a.jaw, b.jaw);
        let (frame, row) = if jaw > 0.07 {
            ((jaw * 7.).round().clamp(0., 7.), 1.)
        } else {
            (self.pace.rem_euclid(8.).floor(), 0.)
        };
        let dims = vec2(80., 64.) * grow;
        let at = mix(a.at, b.at, alpha);
        draw_texture_ex(
            art,
            at.x - dims.x / 2.,
            at.y - dims.y / 2.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(frame * 160., row * 128., 160., 128.)),
                dest_size: Some(dims),
                rotation: f(a.turn, b.turn),
                flip_x: side > 0.,
                ..Default::default()
            },
        );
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
