//! 문지기의 몸짓. 그림 두 장(몸, 팔)을 뼈대에 맞춰 휘어 그린다.
//! 규칙은 읽기만 한다. 언제 때리고 어디가 아픈지는 `foe.rs`가 정한다.
use super::super::foe::{Foe, Mood};
use super::super::sheet;
use super::{mix, DENSE, INK};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// 발 가운데에서 앞발과 뒷발까지.
const STANCE: f32 = 51.;
/// 발이 제자리에서 이만큼 벗어나면 옮겨 디딘다.
const SLACK: f32 = 5.;
/// 한 걸음에 걸리는 틱.
const STEP: f32 = 13.;
/// 쥐고 있을 때와 내리친 뒤의 사슬 고리 자리 높이.
const HANG: f32 = 15.;
const LINK: Color = color_u8!(206, 142, 52, 255);
const LANDED: f32 = -35.;
/// 내려치기 시작해 바닥에 닿을 때까지. 닿는 틱은 규칙이 때리는 틱과 같다.
const FALL: f32 = 7.;
/// 내리친 추가 바닥에 박혀 있는 틱.
const STUCK: f32 = 16.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Foot {
    at: Vec2,
    from: f32,
    to: f32,
    /// 옮기는 중이면 지난 틱, 디뎠으면 0.
    age: f32,
}

/// 한 틱의 모습. 두 틱 사이는 섞어 그린다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Look {
    foot: Vec2,
    /// 화면 왼쪽, 오른쪽 발.
    boots: [Vec2; 2],
    /// 보는 쪽. 돌아설 때 -1과 1 사이를 지난다.
    side: f32,
    arm: f32,
    lean: f32,
    push: f32,
    dip: f32,
    cloth: f32,
    /// 추의 고리 자리와 기운 각도.
    block: Vec2,
    tilt: f32,
}
impl Look {
    fn mix(&self, to: &Self, k: f32) -> Self {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Self {
            foot: mix(self.foot, to.foot, k),
            boots: [
                mix(self.boots[0], to.boots[0], k),
                mix(self.boots[1], to.boots[1], k),
            ],
            side: f(self.side, to.side),
            arm: f(self.arm, to.arm),
            lean: f(self.lean, to.lean),
            push: f(self.push, to.push),
            dip: f(self.dip, to.dip),
            cloth: f(self.cloth, to.cloth),
            block: mix(self.block, to.block, k),
            tilt: f(self.tilt, to.tilt),
        }
    }
    /// 보는 쪽으로 양수인 자리를 화면으로 옮기는 배율. 도는 동안 좁아진다.
    fn wide(&self) -> f32 {
        let s = if self.side < 0. { -1. } else { 1. };
        s * self.side.abs().max(0.52)
    }
    fn hip(&self) -> Vec2 {
        self.foot + vec2(self.wide() * self.push, self.dip - 43.)
    }
    fn lift(&self, p: Vec2) -> Vec2 {
        // 엉덩이를 축으로 윗몸을 기울인다. 앞이 양수다.
        let q = Vec2::from_angle(self.lean).rotate(vec2(p.x, p.y + 43.));
        self.hip() + vec2(q.x * self.wide(), q.y)
    }
    fn shoulder(&self) -> Vec2 {
        let (x, y) = sheet::SHOULDER;
        self.lift(vec2(-x, y) / DENSE)
    }
    /// 팔 끝, 사슬이 걸린 자리.
    fn tip(&self) -> Vec2 {
        let q = Vec2::from_angle(-self.arm).rotate(vec2(15., -40.));
        self.shoulder() + vec2(q.x * self.wide(), q.y)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Guard {
    was: Look,
    now: Look,
    feet: [Foot; 2],
    next: usize,
    drop: f32,
    swing: f32,
    spin: f32,
    /// 앞 틱에 사슬 끝이 옆으로 움직인 만큼.
    haul: f32,
    seen: Option<(Mood, u16)>,
    /// 이 틱에 디딘 발. 먼지를 일으킨다.
    pub thud: Option<Vec2>,
}
fn ease(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn toward(a: &mut f32, b: f32, step: f32) {
    *a += (b - *a).clamp(-step, step);
}
impl Guard {
    pub fn tick(&mut self, f: &Foe) {
        self.was = self.now;
        self.thud = None;
        let size = f.size();
        let foot = f.at + vec2(size.x * 0.5, size.y);
        let fresh = self.seen.is_none() || (foot - self.now.foot).length() > 60.;
        if self.seen == Some((f.mood, f.age)) && !fresh {
            return;
        }
        self.seen = Some((f.mood, f.age));
        if fresh {
            self.place(f, foot);
        }
        let old = self.now;
        self.now.foot = foot;
        self.turn(f);
        self.walk(f, foot, old.foot);
        self.act(f, old);
        if fresh {
            self.was = self.now;
        }
    }
    fn place(&mut self, f: &Foe, foot: Vec2) {
        *self = Self {
            seen: self.seen,
            ..Self::default()
        };
        for (i, x) in [-STANCE, STANCE].into_iter().enumerate() {
            self.feet[i].at = foot + vec2(x, 0.);
        }
        self.now = Look {
            foot,
            side: f.face,
            arm: -0.95,
            ..Look::default()
        };
        self.now.boots = [self.feet[0].at, self.feet[1].at];
        self.now.block = self.now.tip() + vec2(0., HANG);
    }
    /// 규칙은 한 틱에 뒤집는다. 그림은 그 앞뒤로 나눠 돈다.
    fn turn(&mut self, f: &Foe) {
        let about = ease((f.turning() - 0.6) / 0.4) * 0.7;
        toward(&mut self.now.side, f.face * (1. - about), 0.17);
    }
    /// 디딘 발은 땅에 붙어 있고, 몸이 앞서 나가면 뒤처진 발을 옮긴다.
    fn walk(&mut self, f: &Foe, foot: Vec2, old: Vec2) {
        let v = foot.x - old.x;
        // 걸을 때는 조금 좁게 선다.
        let reach = STANCE * if v.abs() > 0.2 { 0.84 } else { 1. };
        let home = |i: usize| foot.x + if i == 0 { -reach } else { reach };
        for i in 0..2 {
            let b = &mut self.feet[i];
            b.at.y = foot.y;
            if b.age <= 0. {
                continue;
            }
            b.age += 1.;
            // 걷는 동안에는 디딜 자리도 함께 나아간다.
            b.to = home(i) + v.clamp(-2., 2.) * STEP * 0.75;
            let k = (b.age / STEP).min(1.);
            b.at.x = b.from + (b.to - b.from) * ease(k);
            b.at.y = foot.y - 13. * (PI * k.powf(0.8)).sin();
            if k >= 1. {
                b.at.y = foot.y;
                b.age = 0.;
                self.drop += 1.5;
                self.thud = Some(b.at);
            }
        }
        let idle = self.feet.iter().all(|b| b.age <= 0.);
        let settled = matches!(f.mood, Mood::Walk | Mood::Tell | Mood::Stunned) && f.ground;
        if idle && settled {
            let late = |i: usize| (self.feet[i].at.x - home(i)).abs();
            let slack = if v.abs() > 0.2 { SLACK } else { 3. };
            // 번갈아 딛되, 다른 쪽이 훨씬 뒤처졌으면 그쪽부터.
            let mut i = self.next;
            if late(1 - i) > late(i) + 6. || late(i) <= slack {
                i = 1 - i;
            }
            if late(i) > slack {
                let b = &mut self.feet[i];
                (b.from, b.age) = (b.at.x, 1.);
                self.next = 1 - i;
            }
        }
        self.now.boots = [self.feet[0].at, self.feet[1].at];
    }
    fn act(&mut self, f: &Foe, old: Look) {
        let age = f.age as f32;
        let fall = f.tell() as f32 - FALL;
        let step = self.feet.iter().map(|b| b.age).fold(0., f32::max) / STEP;
        // 목표 자세(팔, 기울기, 밀기, 처짐)와 따라가는 빠르기.
        let (arm, lean, push, dip, rate) = match f.mood {
            Mood::Tell if age < fall => {
                let k = ease(age / (fall - 8.));
                let shake = (age * 2.1).sin() * 0.025 * k;
                (-0.95 + 1.55 * k + shake, -0.17 * k, -9. * k, 3. * k, 0.13)
            }
            Mood::Tell => {
                let k = ((age - fall) / FALL).powi(2);
                (0.6 - 2.5 * k, -0.17 + 0.37 * k, -9. + 24. * k, 3. - k, 0.7)
            }
            Mood::Strike => (-1.9, 0.2, 15., 5., 0.7),
            Mood::Rest if age < STUCK - 12. => (-1.9, 0.18, 14., 4., 0.3),
            Mood::Rest => {
                // 박힌 추를 뒤로 힘껏 당겨 뽑는다.
                let k = (age - STUCK + 12.) / 38.;
                let heave = (PI * (k * 1.6).min(1.)).sin();
                let back = ease(k * 1.2);
                (
                    -1.9 + 0.95 * back,
                    0.18 * (1. - back) - 0.12 * heave,
                    14. * (1. - back) - 6. * heave,
                    4. * (1. - back) + 2. * heave,
                    0.2,
                )
            }
            Mood::Stunned => {
                let sway = (age * 0.13).sin();
                (-2.05, 0.2 + sway * 0.05, sway * 3., 9., 0.16)
            }
            _ => {
                let lean = 0.035 * (step * PI).sin() + 0.03 * (age * 0.05).sin();
                (-0.95 + 0.05 * (age * 0.05).sin(), lean, 0., 0., 0.09)
            }
        };
        // 등 뒤를 맞으면 앞으로 휘청인다. 앞에서는 검이 튕긴다.
        if f.flash == 6 {
            self.now.lean += 0.09;
            self.drop += 0.6;
        }
        self.drop *= 0.86;
        let n = &mut self.now;
        toward(&mut n.arm, arm, rate);
        toward(&mut n.lean, lean, rate * 0.4);
        toward(&mut n.push, push, rate * 22.);
        toward(&mut n.dip, dip + self.drop * 1.8, 2.2);
        n.cloth += ((old.foot.x - n.foot.x + (old.lean - n.lean) * 60.) * n.wide() * 2.2
            + (age * 0.07).sin() * 1.6
            - n.cloth)
            * 0.14;
        self.chain(f, old, age, fall);
    }
    /// 추는 사슬 끝에서 흔들리고, 내려칠 때는 사슬이 풀려 바닥까지 닿는다.
    fn chain(&mut self, f: &Foe, old: Look, age: f32, fall: f32) {
        let n = &mut self.now;
        let (tip, last) = (n.tip(), old.tip());
        let w = n.wide();
        // 바닥에 박히는 자리. 규칙이 `Event::Slam`을 내는 곳과 같다.
        let down = n.foot + vec2(f.face * f.size().x * 0.9, LANDED);
        match f.mood {
            Mood::Tell => {
                // 어깨 너머로 넘겨 멨다가 앞으로 크게 돌려 내리친다.
                let over = tip + vec2(-13. * w, -9.);
                if age < fall {
                    let k = ease(age / (fall - 10.));
                    let low = tip + vec2(-self.swing.sin() * HANG * w, HANG);
                    let mid = tip + vec2(-24. * w, 6.);
                    let goal = low
                        .lerp(mid, (k * 2.).min(1.))
                        .lerp(over, (k * 2. - 1.).max(0.));
                    n.block += (goal - n.block) * 0.4 + (tip - last) * 0.6;
                    n.tilt += (-2.5 * k - n.tilt) * 0.3;
                } else {
                    let k = ((age - fall + 1.) / FALL).clamp(0., 1.);
                    let a = -0.35 + 2.9 * k.powf(1.3);
                    let r = 56. + 32. * k;
                    let arc = n.shoulder() + vec2(a.sin() * r * w, -a.cos() * r);
                    n.block = n.block.lerp(arc, 0.75).lerp(down, k.powi(3));
                    n.tilt += (0. - n.tilt) * 0.45;
                }
                (self.swing, self.spin) = (0., 0.);
            }
            Mood::Strike => {
                n.block = down;
                n.tilt = 0.12;
            }
            Mood::Rest if age < STUCK => {
                n.block.y = down.y;
                n.tilt = 0.12;
            }
            _ => {
                let haul = tip.x - last.x;
                let pull = (haul - self.haul) * w.signum();
                self.haul = haul;
                self.spin -= 0.055 * self.swing.sin() + pull.clamp(-3., 3.) * 0.035;
                self.spin *= 0.955;
                self.swing = (self.swing + self.spin).clamp(-1.2, 1.2);
                let goal = tip + vec2(self.swing.sin() * w, self.swing.cos()) * HANG;
                let far = (goal - n.block).length();
                // 박혔던 추는 사슬을 감아 들어 올린다. 다 올라오면 흔들림만 남는다.
                let reel = if far > 6. { 0.13 } else { 0.55 };
                n.block += (goal - n.block) * reel + (tip - last) * (1. - reel);
                n.tilt += (self.swing - n.tilt) * 0.3;
                n.block.y = n.block.y.min(n.foot.y + LANDED);
            }
        }
    }
    pub fn draw(&self, art: &Texture2D, alpha: f32, tint: Color) {
        let l = self.was.mix(&self.now, alpha);
        let (w, side) = (l.wide(), l.wide().signum());
        block(art, &l, tint);
        links(l.tip(), l.block);
        let pivot = vec2(sheet::GUARD_ARM.px, sheet::GUARD_ARM.py);
        let turn = Vec2::from_angle(-l.arm);
        let shoulder = l.shoulder();
        fan(art, sheet::GUARD_ARM, &ARM, tint, |p| {
            let q = turn.rotate(vec2(pivot.x - p.x, p.y - pivot.y) / DENSE);
            shoulder + vec2(q.x * w, q.y)
        });
        self.body(art, &l, side, tint);
    }
    fn body(&self, art: &Texture2D, l: &Look, side: f32, tint: Color) {
        let g = sheet::GUARD;
        let origin = vec2(g.px, g.py);
        let local = |p: Vec2| vec2(origin.x - p.x, p.y - origin.y) / DENSE;
        // 앞발은 보는 쪽 발이다.
        let boots = if side < 0. {
            l.boots
        } else {
            [l.boots[1], l.boots[0]]
        };
        let soles = [vec2(41., 344.), vec2(287., 339.)];
        let shift = |i: usize| boots[i] - l.lift_leg(local(soles[i]));
        let shift = [shift(0), shift(1)];
        let place = |p: Vec2| {
            let q = local(p);
            let mut q = {
                let up = smooth(262., 178., p.y);
                l.lift_leg(q).lerp(l.lift(q), up)
            };
            // 앞치마와 자락은 몸보다 늦게 따라온다.
            let skirt = smooth(108., 130., p.x) * smooth(236., 212., p.x);
            let hem = ((p.y - 180.) / 105.).clamp(0., 1.).powi(2) * skirt;
            let flag = smooth(268., 282., p.x) * ((p.y - 104.) / 78.).clamp(0., 1.).powi(2);
            let flag = if p.y < 190. { flag } else { 0. };
            q.x += l.cloth * l.wide() * (hem * 5. + flag * 4.);
            for (i, d) in shift.iter().enumerate() {
                let (knee, ankle) = leg(i, p);
                // 든 발은 무릎부터 접힌다.
                let bend = vec2(l.wide() * -d.y * 0.55, d.y * 0.62);
                q += vec2(d.x * 0.46, 0.) * knee
                    + bend * knee
                    + (*d - vec2(d.x * 0.46, 0.) - bend) * ankle;
            }
            q
        };
        const CELL: f32 = 13.;
        let (nx, ny) = ((g.w / CELL).ceil() as usize, (g.h / CELL).ceil() as usize);
        let mut vertices = Vec::with_capacity((nx + 1) * (ny + 1));
        for j in 0..=ny {
            for i in 0..=nx {
                let p = vec2((i as f32 * CELL).min(g.w), (j as f32 * CELL).min(g.h));
                vertices.push(vertex(art, g, p, place(p), tint));
            }
        }
        let mut indices = Vec::with_capacity(nx * ny * 6);
        let row = nx as u16 + 1;
        for j in 0..ny as u16 {
            for i in 0..nx as u16 {
                let a = j * row + i;
                indices.extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
            }
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(art.clone()),
        });
    }
}
impl Look {
    /// 다리는 엉덩이와 함께 움직이고 윗몸처럼 기울지 않는다.
    fn lift_leg(&self, p: Vec2) -> Vec2 {
        let keep = ((p.y + 60.) / 60.).clamp(0., 1.);
        self.foot
            + vec2(
                (p.x + self.push * (1. - keep)) * self.wide(),
                p.y + self.dip * (1. - keep),
            )
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    ease((x - a) / (b - a))
}
/// 그림의 한 점이 무릎과 발목을 얼마나 따라가는지. 0은 앞다리, 1은 뒷다리.
fn leg(i: usize, p: Vec2) -> (f32, f32) {
    if i == 0 {
        let own = smooth(126., 92., p.x + (p.y - 270.).max(0.) * -0.6);
        (own * smooth(196., 248., p.y), own * smooth(262., 304., p.y))
    } else {
        let own = smooth(200., 250., p.x);
        (own * smooth(240., 278., p.y), own * smooth(286., 314., p.y))
    }
}
fn vertex(art: &Texture2D, part: super::Part, p: Vec2, at: Vec2, tint: Color) -> Vertex {
    // 표의 자리는 원본 그림의 px이다. 반으로 줄인 그림도 비율은 같다.
    let full = if art.width() > 700. { 1. } else { 0.5 };
    let u = (part.x + p.x) * full / art.width();
    let v = (part.y + p.y) * full / art.height();
    Vertex::new(at.x, at.y, 0., u, v, tint)
}
/// 별 모양 다각형을 오려 그린다. 첫 점이 가운데다.
fn fan(
    art: &Texture2D,
    part: super::Part,
    cut: &[(f32, f32)],
    tint: Color,
    place: impl Fn(Vec2) -> Vec2,
) {
    let vertices = cut
        .iter()
        .map(|&p| vertex(art, part, p.into(), place(p.into()), tint))
        .collect();
    let n = cut.len() as u16;
    let indices = (1..n)
        .flat_map(|i| [0, i, if i + 1 < n { i + 1 } else { 1 }])
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(art.clone()),
    });
}
const ARM: [(f32, f32); 13] = [
    (158., 60.),
    (124., 1.),
    (136., 5.),
    (178., 28.),
    (189., 52.),
    (189., 104.),
    (138., 132.),
    (131., 104.),
    (140., 68.),
    (112., 43.),
    (117., 36.),
    (120., 24.),
    (112., 10.),
];
const BLOCK: [(f32, f32); 15] = [
    (58., 98.),
    (42., 52.),
    (54., 45.),
    (72., 54.),
    (76., 53.),
    (82., 42.),
    (91., 44.),
    (91., 62.),
    (109., 72.),
    (109., 92.),
    (113., 120.),
    (109., 129.),
    (75., 146.),
    (0., 111.),
    (15., 79.),
];
/// 추의 고리와, 고리에 매달려 똑바로 늘어졌을 때의 기울기.
const EYE: Vec2 = Vec2::new(83., 57.);
const LEVEL: f32 = 0.56;
fn block(art: &Texture2D, l: &Look, tint: Color) {
    let turn = Vec2::from_angle(LEVEL - l.tilt);
    let w = l.wide();
    fan(art, sheet::GUARD_ARM, &BLOCK, tint, |p| {
        let q = turn.rotate(vec2(EYE.x - p.x, p.y - EYE.y) / DENSE);
        l.block + vec2(q.x * w, q.y)
    });
}
/// 사슬. 고리를 앞모습과 옆모습으로 번갈아 잇는다.
fn links(a: Vec2, b: Vec2) {
    let d = b - a;
    let n = (d.length() / 6.5).round().max(1.) as usize;
    let turn = d.y.atan2(d.x);
    let deg = turn.to_degrees();
    let long = (d.length() / n as f32 * 0.8).max(5.);
    let at = |i: usize| a + d * (i as f32 / n as f32);
    // 옆모습 고리가 뒤, 앞모습 고리가 앞이다.
    for i in (1..=n).step_by(2) {
        let (p, h) = (at(i), Vec2::from_angle(turn) * long);
        draw_line(p.x - h.x, p.y - h.y, p.x + h.x, p.y + h.y, 4.6, INK);
        draw_line(p.x - h.x, p.y - h.y, p.x + h.x, p.y + h.y, 2.4, LINK);
    }
    for i in (0..=n).step_by(2) {
        let p = at(i);
        draw_ellipse(p.x, p.y, long + 1.2, 4.4, deg, INK);
        draw_ellipse(p.x, p.y, long, 3.4, deg, LINK);
        draw_ellipse(p.x, p.y, long - 2.4, 1.3, deg, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{foe::Kind, Input, Stage};
    use super::*;

    /// 왼쪽을 보는 문지기와 주인공. 틱마다 문지기의 모습을 모은다.
    fn watch(gap: usize, ticks: usize, stick: impl Fn(usize) -> f32) -> Vec<(Foe, Guard)> {
        let wall = "#".repeat(60);
        let air = format!("#{}#", ".".repeat(58));
        let stand = format!("#{}P{}#", ".".repeat(20), ".".repeat(37));
        let mut rows = vec![wall.clone()];
        rows.extend(vec![air; 9]);
        rows.extend([stand, wall]);
        let mut s = Stage::with(&rows.join("\n"));
        s.foes.clear();
        let foot = s.hero.at + vec2(gap as f32, super::super::BODY.y);
        s.foes.push(Foe::new(Kind::Guard, foot));
        let mut g = Guard::default();
        (0..ticks)
            .map(|t| {
                let mut a = Input::default();
                a.stick.x = stick(t);
                s.step(a);
                s.events.clear();
                g.tick(&s.foes[0]);
                (s.foes[0].clone(), g.clone())
            })
            .collect()
    }
    #[test]
    fn planted_boots_never_slide() {
        let seen = watch(330, 100, |_| 0.);
        let walked = seen[0].0.at.x - seen[99].0.at.x;
        assert!(walked > 90., "걷지 않았다: {walked}");
        let mut steps = 0;
        for w in seen.windows(2) {
            for i in 0..2 {
                let (a, b) = (w[0].1.feet[i], w[1].1.feet[i]);
                if a.age <= 0. && b.age <= 0. {
                    assert_eq!(a.at.x, b.at.x);
                }
                steps += (a.age <= 0. && b.age > 0.) as i32;
            }
            // 두 발이 함께 뜨지 않는다.
            assert!(w[1].1.feet.iter().filter(|f| f.age > 0.).count() < 2);
        }
        assert!(steps >= 5, "{steps}");
    }
    #[test]
    fn the_block_lands_on_the_tick_that_hurts() {
        let seen = watch(170, 130, |_| 0.);
        let hit = seen
            .iter()
            .position(|(f, _)| f.mood == Mood::Strike)
            .unwrap();
        let (f, g) = &seen[hit];
        let floor = f.at.y + f.size().y;
        assert!((g.now.block.y - LANDED - floor).abs() < 0.1);
        // 내리치기 전에는 머리 위에 있어 멀리서도 보인다.
        let (f, g) = &seen[hit - FALL as usize - 1];
        assert_eq!(f.mood, Mood::Tell);
        assert!(g.now.block.y < floor - 140.);
    }
    #[test]
    fn turning_and_recovery_have_no_popping_frame() {
        // 등 뒤로 넘어갔다가 되돌아온다.
        let seen = watch(90, 260, |t| if t < 40 { 1. } else { 0. });
        assert_eq!((seen[0].1.now.side, seen[259].1.now.side), (-1., 1.));
        for w in seen.windows(2) {
            let (a, b) = (w[0].1.now, w[1].1.now);
            let fast = matches!(w[1].0.mood, Mood::Tell | Mood::Strike);
            assert!((a.side - b.side).abs() < 0.18);
            assert!((a.lean - b.lean).abs() < 0.3);
            assert!(fast || (a.arm - b.arm).abs() < 0.31);
            assert!(fast || (a.block - b.block).length() < 26., "{a:?} {b:?}");
        }
    }
}
