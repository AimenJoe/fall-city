//! 문지기의 몸짓. 그림 두 장(몸, 팔)을 뼈대에 맞춰 휘어 그린다.
//! 규칙은 읽기만 한다. 언제 때리고 어디가 아픈지는 `foe.rs`가 정한다.
use super::super::foe::{Foe, Mood, Way, AGAIN, DROPS};
use super::super::sheet;
use super::{ease::Flinch, half, mix, DENSE, INK};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// 발 가운데에서 앞발과 뒷발까지.
const STANCE: f32 = 51.;
/// 발이 제자리에서 이만큼 벗어나면 옮겨 디딘다.
const SLACK: f32 = 5.;
/// 엎어진 몸이 발 가운데에서 앞으로 닿는 거리.
const LYING: f32 = 124.;
/// 이보다 많이 모자라면 엎어지지 않는다.
const NUDGE: f32 = 20.;
/// 맞은 윗몸이 밀리는 거리.
const SHOVE: f32 = 9.;
/// 떨어뜨린 추가 놓이는 자리.
const DROP: f32 = 62.;
/// 발 가운데에서 발끝까지.
const TOE: f32 = 16.;
/// 무릎 꿇은 몸에서 발까지.
const KNEEL: f32 = 40.;
/// 밀고 달릴 때 몸을 맞는 자리보다 뒤에 그리는 거리. 어깨와 가방이 앞으로 뻗어, 그대로
/// 그리면 덮이고 나서 한참 뒤에 맞는다.
const BEHIND: f32 = 36.;
/// 한 걸음에 걸리는 틱.
const STEP: f32 = 13.;
/// 쥐고 있을 때와 내리친 뒤의 사슬 고리 자리 높이.
const HANG: f32 = 15.;
const LINK: Color = color_u8!(206, 142, 52, 255);
const LANDED: f32 = -35.;
/// 든 추의 고리 자리와 천장 사이.
const ROOM: f32 = 40.;
/// 내려치기 시작해 바닥에 닿을 때까지. 닿는 틱은 규칙이 때리는 틱과 같다.
const FALL: f32 = 7.;
/// 쓰러져 바닥에 닿는 틱과, 부스러져 사라지기 시작하고 다 사라지는 틱.
pub const DOWN: f32 = 34.;
const CRUMBLE: f32 = 64.;
pub const GONE: f32 = 92.;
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
    /// 팔과 추가 보는 쪽. 몸보다 늦게 돈다.
    late: f32,
    arm: f32,
    lean: f32,
    push: f32,
    dip: f32,
    /// 무릎이 앞으로 꺾인 만큼.
    knee: f32,
    cloth: f32,
    /// 걸을 때 팔과 앞치마가 몸보다 늦게 오르내리는 만큼. 양수가 위다.
    sag: f32,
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
            late: f(self.late, to.late),
            arm: f(self.arm, to.arm),
            lean: f(self.lean, to.lean),
            push: f(self.push, to.push),
            dip: f(self.dip, to.dip),
            knee: f(self.knee, to.knee),
            cloth: f(self.cloth, to.cloth),
            sag: f(self.sag, to.sag),
            block: mix(self.block, to.block, k),
            tilt: f(self.tilt, to.tilt),
        }
    }
    /// 몸통이 화면에서 도는 너비. 앞을 볼 때도 어깨가 넓어 크게 줄지 않는다.
    fn wide(&self) -> f32 {
        let s = if self.side < 0. { -1. } else { 1. };
        s * (0.84 + 0.16 * around(self.side).abs())
    }
    /// 몸 가운데에서 `middle`만큼 앞에 있는 덩어리를 돌린다. 덩어리마다 제 너비로
    /// 가운데를 지나가서, 종이가 뒤집히듯 얇아지지 않는다.
    fn spun(&self, x: f32, middle: f32) -> f32 {
        self.wide() * (x - middle) + around(self.side) * middle
    }
    /// 엉덩이를 축으로 윗몸을 기울인 자리. 앞이 양수다.
    fn bent(&self, p: Vec2) -> Vec2 {
        let q = Vec2::from_angle(self.lean).rotate(vec2(p.x, p.y + 43.));
        vec2(q.x + self.push, q.y + self.dip - 43.)
    }
    fn lift(&self, p: Vec2, middle: f32) -> Vec2 {
        let q = self.bent(p);
        self.foot + vec2(self.spun(q.x, middle), q.y)
    }
    /// 다리에서 윗몸으로 이어지는 자리. 위로 갈수록 조금씩 더 돌아 허벅지가 납작해지지 않는다.
    fn hip(&self, p: Vec2, up: f32) -> Vec2 {
        let keep = ((p.y + 60.) / 60.).clamp(0., 1.);
        let bend = Vec2::from_angle(self.lean * up).rotate(vec2(p.x, p.y + 43.));
        let q = bend + vec2(self.push, self.dip) * (1. - keep).max(up) - vec2(0., 43.);
        self.foot + vec2(self.spun(q.x, 13. * up), q.y)
    }
    /// 빈손은 앞치마 위에서 팔꿈치부터 따로 움직인다. 돌아설 때 몸 앞을 지나고,
    /// 몸이 숙으면 아래로 늘어진다.
    fn glove(&self, p: Vec2) -> Vec2 {
        let (q, elbow, k) = (local(p), local(ELBOW), fist(p));
        let hang = Vec2::from_angle(-self.lean * 0.9 * k);
        let q = elbow + hang.rotate(q - elbow);
        self.lift(q, 13.).lerp(self.lift(q, local(FIST).x), k)
    }
    fn shoulder(&self) -> Vec2 {
        let (x, y) = sheet::SHOULDER;
        let q = self.bent(vec2(-x, y) / DENSE);
        self.foot + vec2(q.x * around(self.late), q.y)
    }
    /// 팔 끝, 사슬이 걸린 자리.
    fn tip(&self) -> Vec2 {
        let q = Vec2::from_angle(-self.arm).rotate(vec2(15., -40.));
        self.shoulder() + vec2(q.x * around(self.late), q.y)
    }
    /// 팔은 화면 앞쪽을 지나며 짧아 보인다. 굵기는 남긴다.
    fn sleeve(&self) -> f32 {
        let s = if self.late < 0. { -1. } else { 1. };
        s * around(self.late).abs().max(0.5)
    }
}
/// 고르게 도는 값을 화면의 앞뒤로. 옆을 볼 때 느리고 앞을 지날 때 빠르다.
fn around(side: f32) -> f32 {
    (side.clamp(-1., 1.) * FRAC_PI_2).sin()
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
    /// 물레가 돈 각도의 앞 틱과 이번 틱, 빠르기, 아직 덜 감긴 사슬.
    wheel: [f32; 2],
    whirl: f32,
    owed: f32,
    /// 앞 틱에 사슬 끝이 옆으로 움직인 만큼.
    haul: f32,
    seen: Option<(Mood, u16)>,
    /// 이 틱에 디딘 발. 먼지를 일으킨다.
    pub thud: Option<Vec2>,
    /// 이미 주저앉은 채 마지막 한 대를 맞았다.
    slumped: bool,
    pub flinch: Flinch,
    /// 앞에 엎어질 자리가 없어 무릎 꿇은 채 무너진다.
    kneels: bool,
    /// 무릎 꿇을 때 앞발이 몸에서 나갈 수 있는 거리.
    tuck: f32,
    /// 앞이 벼랑이라 추가 바닥에 닿지 않고 매달린다.
    void: bool,
    /// 팔과 앞치마가 출렁이는 빠르기.
    heave: f32,
    /// 엎어질 자리가 모자라 몸을 옮길 거리와, 지금까지 옮긴 거리.
    shift: f32,
    slid: [f32; 2],
    /// 밀고 달리느라 뒤에 그리는 만큼.
    behind: f32,
}
fn ease(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn toward(a: &mut f32, b: f32, step: f32) {
    *a += (b - *a).clamp(-step, step);
}
/// 몸짓이 따를 박자(기분, 지난 틱, 추가 닿는 틱). 뛰어 내려치면 닿는 틱이 알림보다 늦고,
/// 두 번 치면 첫 타 뒤에 추를 다시 든다.
fn beat(f: &Foe) -> (Mood, f32, f32) {
    let (age, tell) = (f.age as f32, f.tell() as f32);
    let (drops, again) = (f32::from(DROPS), f32::from(AGAIN));
    match (f.way, f.mood) {
        (Way::Drop, Mood::Tell) => (Mood::Tell, age, tell + drops),
        (Way::Drop, Mood::Strike) if age < drops => (Mood::Tell, tell + age, tell + drops),
        (Way::Twice, Mood::Strike) if (4. ..again).contains(&age) => {
            (Mood::Tell, tell - again + age, tell)
        }
        _ => (f.mood, age, tell),
    }
}
impl Guard {
    /// `roof`는 머리 위 천장의 높이. 든 추가 벽돌 위에 그려지지 않게 한다.
    pub fn tick(&mut self, f: &Foe, roof: f32) {
        self.was = self.now;
        self.slid[0] = self.slid[1];
        self.wheel[0] = self.wheel[1];
        self.thud = None;
        let size = f.size();
        // 무거운 몸이라 늦게 뛰쳐나가고, 규칙이 멈춘 뒤에 몇 틱 더 밀려가 제자리에 선다.
        let charges = f.way == Way::Rush && f.mood == Mood::Strike;
        if self.seen != Some((f.mood, f.age)) {
            self.behind += if charges {
                ((BEHIND - self.behind) * 0.3).min(6.)
            } else {
                -(self.behind * 0.22).max(0.4).min(self.behind)
            };
        }
        let foot = f.at + vec2(size.x * 0.5 - f.face * self.behind, size.y);
        let fresh = self.seen.is_none() || (foot - self.now.foot).length() > 60.;
        if self.seen == Some((f.mood, f.age)) && !fresh {
            return;
        }
        if f.mood == Mood::Dead && self.seen.is_some_and(|(mood, _)| mood != Mood::Dead) {
            self.slumped = self.seen.is_some_and(|(mood, _)| mood == Mood::Stunned);
        }
        self.seen = Some((f.mood, f.age));
        if fresh {
            self.place(f, foot);
        }
        let old = self.now;
        self.now.foot = foot;
        self.turn(f);
        self.walk(f, foot, old.foot);
        if f.mood == Mood::Dead && self.kneels && self.falling(f.age as f32) > 8. {
            for (b, seen) in self.feet.iter_mut().zip(&mut self.now.boots) {
                let ahead = (b.at.x - foot.x) * f.face;
                let into = ahead.clamp(-KNEEL, self.tuck.min(KNEEL));
                b.at.x += f.face * (into - ahead).clamp(-5., 5.);
                seen.x = b.at.x;
            }
        }
        self.act(f, old, roof + ROOM);
        self.now.block.y = self.now.block.y.max(roof + ROOM);
        self.wind(
            f,
            (self.now.block - self.now.tip()).length() - (old.block - old.tip()).length(),
        );
        if f.mood == Mood::Dead {
            let age = f.age as f32;
            if self.falling(age) == DOWN {
                self.thud = Some(foot + vec2(f.face * 70., 0.));
            } else if (CRUMBLE..GONE - 8.).contains(&age) && f.age.is_multiple_of(3) {
                // 부서지는 자리를 따라 먼지가 인다.
                let k = (age - CRUMBLE) / (GONE - 8. - CRUMBLE);
                self.thud = Some(foot + vec2(f.face * (95. - 150. * k), 0.));
            }
        }
        let k = if f.mood == Mood::Dead {
            ease(self.falling(f.age as f32) / DOWN)
        } else {
            0.
        };
        self.slid[1] = self.shift * k;
        if let Some(at) = &mut self.thud {
            at.x += self.slid[1];
        }
        if fresh {
            self.was = self.now;
        }
    }
    /// 쓰러지기 시작할 때 앞에 엎어질 바닥이 모자라거나 벽이 있으면, 무릎 꿇은 채 그 자리에서
    /// 무너진다. 조금 모자랄 때만 그만큼 뒤로 끌려가며 엎어진다. 그림만 바뀐다.
    /// `lies`는 그 자리에 몸이 놓이는지 답한다.
    pub fn topple(&mut self, face: f32, lies: impl Fn(f32) -> bool, void: impl Fn(f32) -> bool) {
        let reach = |side: f32, far: i32| {
            (0..=far / 4)
                .map(|i| i as f32 * 4.)
                .take_while(|x| lies(side * x))
                .last()
                .unwrap_or(0.)
        };
        let room = reach(face, LYING as i32);
        let short = LYING - room;
        let back = (reach(-face, 70) - 45.).max(0.);
        self.kneels = short > NUDGE.min(back);
        // 무릎 꿇을 때도 앞발은 바닥 안쪽에 둔다.
        let need = if self.kneels {
            (STANCE + TOE - room).clamp(0., NUDGE.min(back))
        } else {
            short
        };
        self.shift = -face * need;
        self.tuck = room + need - TOE;
        self.void = self.kneels && void(face * DROP);
    }
    /// 쓰러지는 흐름의 어디쯤인지. 주저앉아 있었으면 일어서지 않고 그 자리에서 이어진다.
    fn falling(&self, age: f32) -> f32 {
        age + if self.slumped { 14. } else { 0. }
    }
    fn place(&mut self, f: &Foe, foot: Vec2) {
        *self = Self {
            seen: self.seen,
            flinch: self.flinch,
            ..Self::default()
        };
        for (i, x) in [-STANCE, STANCE].into_iter().enumerate() {
            self.feet[i].at = foot + vec2(x, 0.);
        }
        self.now = Look {
            foot,
            side: f.face,
            late: f.face,
            arm: -0.95,
            ..Look::default()
        };
        self.now.boots = [self.feet[0].at, self.feet[1].at];
        self.now.block = self.now.tip() + vec2(0., HANG);
    }
    /// 규칙은 한 틱에 뒤집는다. 그림은 발을 모으며 먼저 돌기 시작하고, 팔과 추는
    /// 몸이 다 돈 뒤에 따라온다.
    fn turn(&mut self, f: &Foe) {
        let about = ease((f.turning() - 0.62) / 0.38) * 0.75;
        let n = &mut self.now;
        toward(&mut n.side, f.face * (1. - about), 0.12);
        let gap = n.side - n.late;
        n.late += gap * 0.2 + gap.signum() * gap.abs().min(0.025);
    }
    /// 디딘 발은 땅에 붙어 있고, 몸이 앞서 나가면 뒤처진 발을 옮긴다.
    fn walk(&mut self, f: &Foe, foot: Vec2, old: Vec2) {
        let v = foot.x - old.x;
        // 걸을 때는 조금 좁게, 돌아설 때는 더 모아 선다.
        let turning = f.turning() > 0.4 || self.now.side.abs() < 0.9;
        let reach = STANCE
            * if turning {
                0.7
            } else if v.abs() > 0.2 {
                0.84
            } else {
                1.
            };
        let home = |i: usize| foot.x + if i == 0 { -reach } else { reach };
        // 밀고 달릴 때는 잰걸음으로 몸을 따라간다.
        let charges = f.way == Way::Rush && matches!(f.mood, Mood::Strike | Mood::Rest);
        let stride = if charges { 4. } else { STEP };
        for i in 0..2 {
            let b = &mut self.feet[i];
            b.at.y = foot.y;
            if !f.ground {
                // 뛴 몸의 발은 몸 밑으로 모인다.
                b.at.x += (home(i) - b.at.x) * 0.5;
                b.age = 0.;
                continue;
            }
            if b.age <= 0. {
                continue;
            }
            b.age += 1.;
            // 걷는 동안에는 디딜 자리도 함께 나아간다.
            b.to = home(i) + v.clamp(-9., 9.) * stride * 0.75;
            let k = (b.age / stride).min(1.);
            b.at.x = b.from + (b.to - b.from) * ease(k);
            b.at.y =
                foot.y - (6. + (b.to - b.from).abs() * 0.3).min(13.) * (PI * k.powf(0.8)).sin();
            if k >= 1. {
                b.at.y = foot.y;
                b.age = 0.;
                self.drop += 4.6;
                self.thud = Some(b.at);
            }
        }
        let idle = self.feet.iter().all(|b| b.age <= 0.);
        let settled = matches!(f.mood, Mood::Walk | Mood::Tell | Mood::Stunned) || charges;
        let settled = settled && f.ground;
        if idle && settled {
            // 걷는 쪽으로 앞서 디딘 발은 늦은 발이 아니다. 갓 디딘 발을 또 들지 않는다.
            let late = |i: usize| {
                let gap = home(i) - self.feet[i].at.x;
                if v.abs() > 0.2 {
                    gap * v.signum()
                } else {
                    gap.abs()
                }
            };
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
    fn act(&mut self, f: &Foe, old: Look, roof: f32) {
        let (mood, age, tell) = beat(f);
        let fall = tell - FALL;
        let rush = f.way == Way::Rush;
        // 둘째 타는 추를 빠르게 되들어 친다.
        let again = f.way == Way::Twice && f.mood == Mood::Strike;
        let step = self.feet.iter().map(|b| b.age).fold(0., f32::max) / STEP;
        // 목표 자세(팔, 기울기, 밀기, 처짐)와 따라가는 빠르기.
        let (arm, lean, push, dip, rate) = match mood {
            Mood::Tell if rush => {
                // 추를 뒤로 물리고 낮게 웅크려, 어깨로 밀고 나갈 채비를 한다.
                let k = ease(age / (tell - 8.));
                let shake = (age * 2.1).sin() * 0.03 * k;
                (-1.5 - 0.5 * k + shake, -0.2 * k, -16. * k, 10. * k, 0.13)
            }
            Mood::Strike if rush => (-2.3, 0.5, 20., 9. + (age * 0.8).sin() * 2., 0.4),
            Mood::Rest if rush => {
                // 뒤꿈치를 박고 버티다 천천히 몸을 세운다.
                let k = ease((age - 6.) / 24.);
                let back = 1. - k;
                (-0.95 - 1.1 * back, 0.24 * back, 8. * back, 8. * back, 0.2)
            }
            Mood::Tell if again && age < fall => (0.3, -0.1, -4., 2., 0.42),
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
                // 무릎이 풀리고 어깨가 늘어진다. 가끔 더 무너졌다가 겨우 버틴다.
                let sway = (age * 0.11).sin();
                let sag = (age * 0.055).sin().max(0.).powi(4);
                (
                    -2.55 - 0.16 * sway,
                    0.74 + sway * 0.08 + sag * 0.14,
                    2. + sway * 5.,
                    11. + sag * 4.,
                    0.16,
                )
            }
            // 젖혀졌다가 무릎부터 꺾이고 앞으로 엎어진다.
            Mood::Dead => {
                let t = self.falling(age);
                let k = ((t - 20.) / (DOWN - 20.)).clamp(0., 1.).powi(2);
                let (arm, lean) = if self.slumped {
                    (-2.5, 0.86)
                } else {
                    (-1.8, 0.35)
                };
                if t < 9. {
                    (-0.8, -0.26, -8., 4., 0.3)
                } else if self.kneels {
                    // 버티려다 고개부터 떨구고 주저앉는다.
                    let sag = ((t - 16.) / 40.).clamp(0., 1.);
                    (-2.5, 0.66 + 0.24 * sag, -2., 10. + 4. * sag, 0.3)
                } else {
                    // 배와 물레의 두께만큼 엉덩이가 바닥에서 떠 있다.
                    (
                        arm + (-1.35 - arm) * k,
                        lean + (1.42 - lean) * k,
                        8. * k,
                        24. - 11. * k,
                        0.3 + 0.4 * k,
                    )
                }
            }
            _ => {
                // 발을 들면 몸이 솟으며 앞으로 실리고, 디디면 털썩 내려앉는다.
                let up = (step * PI).sin();
                let lean = 0.09 * up + 0.03 * (age * 0.05).sin();
                (
                    -0.95 + 0.05 * (age * 0.05).sin(),
                    lean,
                    7. * up,
                    -8. * up,
                    0.14,
                )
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
        toward(&mut n.dip, dip + self.drop * 1.8, 3.4);
        let knee = if matches!(f.mood, Mood::Stunned | Mood::Dead) {
            n.dip * 0.9
        } else {
            0.
        };
        toward(&mut n.knee, knee, 1.6);
        n.cloth += ((old.foot.x - n.foot.x + (old.lean - n.lean) * 60.) * n.wide() * 2.2
            + (age * 0.07).sin() * 1.6
            - n.cloth)
            * 0.14;
        n.cloth = n.cloth.clamp(-2.2, 2.2);
        // 몸이 내려앉으면 추를 든 팔과 앞치마는 잠깐 남았다가 따라 떨어지고, 한 번 더 출렁인다.
        if f.mood == Mood::Walk {
            self.heave += (n.dip - old.dip) * 0.34;
        }
        self.heave = (self.heave - n.sag * 0.2) * 0.84;
        n.sag = (n.sag + self.heave).clamp(-10., 10.);
        self.chain(f, old, roof);
    }
    /// 추는 사슬 끝에서 흔들리고, 내려칠 때는 사슬이 풀려 바닥까지 닿는다.
    fn chain(&mut self, f: &Foe, old: Look, roof: f32) {
        let (mood, age, tell) = beat(f);
        let fall = tell - FALL;
        let rush = f.way == Way::Rush;
        // 되드는 추는 짧은 동안 멀리 올라가야 한다.
        let haste = if f.mood == Mood::Strike && f.way == Way::Twice {
            34.
        } else {
            22.
        };
        let n = &mut self.now;
        let (tip, last) = (n.tip(), old.tip());
        let w = around(n.late);
        // 바닥에 박히는 자리. 규칙이 `Event::Slam`을 내는 곳과 같다.
        let down = n.foot + vec2(f.face * f.size().x * 0.9, LANDED);
        match mood {
            Mood::Tell if !rush => {
                // 어깨 너머로 넘겨 멨다가 앞으로 크게 돌려 내리친다.
                // 천장이 낮으면 물레에 가리지 않게 머리 앞쪽에 든다.
                let low = (roof - tip.y + 9.).clamp(0., 40.);
                let over = tip + vec2((low * 1.3 - 13.) * w, low - 9.);
                if age < fall {
                    let k = ease(age / (fall - 10.));
                    let low = tip + vec2(-self.swing.sin() * HANG * w, HANG);
                    let mid = tip + vec2(-24. * w, 6.);
                    let goal = low
                        .lerp(mid, (k * 2.).min(1.))
                        .lerp(over, (k * 2. - 1.).max(0.));
                    // 쉬다가 되받아칠 때도 추는 끌려 올라온다.
                    let pull = ((goal - n.block) * 0.4).clamp_length_max(haste);
                    n.block += pull + (tip - last) * 0.6;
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
            Mood::Strike if !rush => {
                n.block = down;
                n.tilt = 0.12;
            }
            // 버틸 힘이 없어 추를 바닥에 떨어뜨린다.
            Mood::Stunned | Mood::Dead => {
                let ground = n.foot.y + LANDED;
                let ground = if self.void { tip.y + HANG * 2. } else { ground };
                let rest = if self.kneels && !self.void {
                    DROP.min(self.tuck - 8.)
                } else {
                    DROP
                };
                let rest = n.foot.x + f.face * rest;
                self.spin = (self.spin + 0.9).min(9.);
                n.block.y += self.spin;
                if n.block.y >= ground {
                    let hard = !self.void && self.spin > 3.;
                    if last.y < ground && hard && old.block.y < ground {
                        self.thud = Some(vec2(n.block.x, n.foot.y));
                        self.drop += 1.;
                    }
                    n.block.y = ground;
                    self.spin = 0.;
                    self.swing = 0.;
                }
                n.block.x += (rest - n.block.x) * 0.12;
                n.tilt += (0.1 - n.tilt) * 0.2;
            }
            Mood::Rest if age < STUCK && !rush => {
                n.block.y = down.y;
                n.tilt = 0.12;
            }
            _ => {
                let haul = tip.x - last.x;
                let s = if n.late < 0. { -1. } else { 1. };
                let pull = (haul - self.haul) * s;
                self.haul = haul;
                self.spin -= 0.055 * self.swing.sin() + pull.clamp(-3., 3.) * 0.035;
                self.spin *= 0.955;
                self.swing = (self.swing + self.spin).clamp(-1.2, 1.2);
                let goal = tip + vec2(self.swing.sin() * s, self.swing.cos()) * HANG;
                let far = (goal - n.block).length();
                // 박혔던 추는 사슬을 감아 들어 올린다. 다 올라오면 흔들림만 남는다.
                let reel = if far > 6. { 0.13 } else { 0.55 };
                n.block += (goal - n.block) * reel + (tip - last) * (1. - reel);
                n.tilt += (self.swing - n.tilt) * 0.3;
                n.block.y = n.block.y.min(n.foot.y + LANDED);
            }
        }
    }
    /// 사슬이 풀리고 감긴 만큼 등의 물레가 돈다. 떨어질 때는 빠르게 돌고 헛돌다 멎으며,
    /// 감을 때는 무거운 추를 끌어 올리느라 천천히 돈다.
    fn wind(&mut self, f: &Foe, out: f32) {
        self.owed += if out.abs() < 0.3 { 0. } else { out / REEL };
        let step = (self.owed * 0.6).clamp(-0.13, 0.42);
        self.owed -= step;
        self.whirl = if step > self.whirl * 0.86 || step < -0.01 {
            step
        } else {
            self.whirl * 0.86
        };
        if f.mood == Mood::Dead {
            // 부스러지기 전에 바퀴살이 그림의 제자리에 와 있게 한다.
            (self.whirl, self.owed) = (0., 0.);
            let rest = (self.wheel[1] / SPOKE).round() * SPOKE;
            self.wheel[1] += (rest - self.wheel[1]) * 0.12;
        }
        self.wheel[1] += self.whirl;
    }
    /// 머리 위. 기절한 별이 숙인 머리를 따라간다.
    pub fn crown(&self, alpha: f32) -> Vec2 {
        self.was.mix(&self.now, alpha).lift(vec2(-55., -128.), 0.)
    }
    /// 맞은 윗몸이 밀려 그려지는 만큼.
    pub fn shoved(&self, alpha: f32) -> Vec2 {
        vec2(SHOVE * self.flinch.shove(alpha), 0.)
    }
    pub fn draw(&self, art: &Texture2D, own: &Art, fine: bool, alpha: f32, tint: Color) {
        let mut l = self.was.mix(&self.now, alpha);
        // 맞으면 발은 두고 윗몸이 눌리며 밀린다.
        let (press, shove) = (self.flinch.press(alpha), self.flinch.shove(alpha));
        let ahead = if l.side < 0. { -1. } else { 1. };
        l.dip += 11. * press;
        l.lean += 0.15 * shove * ahead;
        l.push += SHOVE * shove * ahead;
        let slid = self.slid[0] + (self.slid[1] - self.slid[0]) * alpha;
        let [a, b] = &mut l.boots;
        for p in [&mut l.foot, a, b, &mut l.block] {
            p.x += slid;
        }
        l.foot.x += self.flinch.buzz();
        let hand = l.tip();
        l.arm += l.sag * 0.022;
        l.block += l.tip() - hand;
        let l = l;
        let (tint, shards) = match self.seen {
            Some((Mood::Dead, age)) => {
                let dim = 1. - 0.3 * smooth(DOWN, CRUMBLE, age as f32);
                let tint = Color::new(tint.r * dim, tint.g * dim, tint.b * dim, tint.a);
                let t = age as f32 + alpha - CRUMBLE;
                (tint, (t > 0.).then_some(Shards { t, foot: l.foot }))
            }
            _ => (tint, None),
        };
        // 엎어진 몸이 바닥을 뚫고 내려가지 않는다.
        let lay = |q: Vec2| vec2(q.x, q.y.min(l.foot.y + 2.));
        block(art, &l, tint, shards);
        let tip = l.tip();
        links(vec2(tip.x, tip.y.min(l.foot.y - 5.)), l.block, shards);
        let pivot = vec2(sheet::GUARD_ARM.px, sheet::GUARD_ARM.py);
        let turn = Vec2::from_angle(-l.arm);
        let (shoulder, w) = (l.shoulder(), l.sleeve());
        let elbow = shoulder.lerp(l.tip(), 0.5);
        fan(art, sheet::GUARD_ARM, &ARM, tint, |p| {
            let q = turn.rotate(vec2(pivot.x - p.x, p.y - pivot.y) / DENSE);
            whole(shards, 3, elbow, lay(shoulder + vec2(q.x * w, q.y)))
        });
        let k = usize::from(!fine);
        let drum = |p: Vec2| {
            // 등의 물레는 몸 뒤를 돌아 반대편으로 간다.
            let flag = smooth(268., 282., p.x) * ((p.y - 104.) / 78.).clamp(0., 1.).powi(2);
            let q = l.lift(local(p), -31.);
            lay(q + vec2(l.cloth * l.wide() * 4., -l.sag * 0.7) * flag)
        };
        weave(&own.drum[k], tint, shards, drum);
        if shards.is_none() {
            let turn = self.wheel[0] + (self.wheel[1] - self.wheel[0]) * alpha;
            spokes(&own.wheel[k], turn, tint, drum);
            // 바퀴살 앞에 걸린 천.
            drape(&own.drum[k], tint, drum);
        }
        self.body(&own.body[k], &l, tint, shards);
        weave(&own.glove[k], tint, shards, |p| lay(l.glove(p)));
    }
    fn body(&self, art: &Texture2D, l: &Look, tint: Color, shards: Option<Shards>) {
        // 앞발은 보는 쪽 발이다.
        let boots = if l.wide() < 0. {
            l.boots
        } else {
            [l.boots[1], l.boots[0]]
        };
        let soles = [vec2(41., 344.), vec2(287., 339.)];
        let shift = |i: usize| boots[i] - l.lift_leg(local(soles[i]));
        let shift = [shift(0), shift(1)];
        weave(art, tint, shards, |p| {
            let q = local(p);
            let up = smooth(262., 178., p.y);
            let mut q = l.hip(q, up);
            // 앞치마는 몸보다 늦게 따라온다.
            let skirt = smooth(108., 130., p.x) * smooth(240., 186., p.x);
            let hem = ((p.y - 180.) / 105.).clamp(0., 1.).powi(2) * skirt;
            q += vec2(l.cloth * l.wide() * 5., -l.sag * 0.7) * hem;
            for (i, d) in shift.iter().enumerate() {
                let (knee, ankle) = leg(i, p);
                // 든 발은 무릎부터 접힌다.
                let bend = vec2(l.wide() * -d.y * 0.55, d.y * 0.62);
                let half = vec2(d.x * 0.46 + l.wide() * l.knee, 0.) + bend;
                q += half * knee + (*d - half) * ankle;
            }
            vec2(q.x, q.y.min(l.foot.y + 2.))
        });
    }
}
/// 그림의 px을 발 가운데에서 잰 자리로. 앞이 양수다.
fn local(p: Vec2) -> Vec2 {
    vec2(sheet::GUARD.px - p.x, p.y - sheet::GUARD.py) / DENSE
}
/// 쓰러진 몸이 흩어지는 조각들. `t`는 부서지기 시작한 뒤의 틱이다.
#[derive(Clone, Copy)]
struct Shards {
    t: f32,
    foot: Vec2,
}
impl Shards {
    /// 조각마다 다른 때에 떨어져 나와 튀었다가 바닥에 떨어지며 작아진다.
    fn fling(&self, seed: usize, c: Vec2) -> (Vec2, f32, f32) {
        let roll = |k: usize| ((seed * 7 + k) * 7919 % 997) as f32 / 997.;
        let ahead = (c.x - self.foot.x).abs();
        let s = (self.t - 1. - roll(1) * 7. - (110. - ahead).clamp(0., 110.) * 0.03).max(0.);
        let v = vec2(
            (roll(2) - 0.5) * 6. + (c.x - self.foot.x) * 0.02,
            -1.5 - roll(3) * 4.,
        );
        let at = c + v * s + vec2(0., 0.24 * s * s);
        let k = (s / 16.).min(1.);
        let floor = (self.foot.y - 3.).max(c.y);
        (
            vec2(at.x, at.y.min(floor)),
            (roll(4) - 0.5) * 0.5 * s,
            1. - k * k,
        )
    }
}
/// 한 덩어리로 떨어져 나가는 부분의 한 점.
fn whole(shards: Option<Shards>, seed: usize, c: Vec2, q: Vec2) -> Vec2 {
    shards.map_or(q, |b| {
        let (at, turn, size) = b.fling(seed, c);
        at + Vec2::from_angle(turn).rotate(q - c) * size
    })
}
/// 문지기 그림 한 장을 그물로 휘어 그린다.
fn weave(art: &Texture2D, tint: Color, shards: Option<Shards>, place: impl Fn(Vec2) -> Vec2) {
    const CELL: f32 = 13.;
    let g = sheet::GUARD;
    let (nx, ny) = ((g.w / CELL).ceil() as u16, (g.h / CELL).ceil() as u16);
    if let Some(b) = shards {
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        let size = vec2(CELL * 2., CELL * 2.);
        for n in 0..usize::from(nx.div_ceil(2) * ny.div_ceil(2)) {
            let w = usize::from(nx.div_ceil(2));
            let a = vec2((n % w) as f32, (n / w) as f32) * size;
            let c = place((a + size * 0.5).min(vec2(g.w, g.h)));
            let (at, turn, k) = b.fling(n, c);
            let first = vertices.len() as u16;
            for corner in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                let p = (a + size * Vec2::from(corner)).min(vec2(g.w, g.h));
                let q = at + Vec2::from_angle(turn).rotate(place(p) - c) * k;
                vertices.push(Vertex::new(q.x, q.y, 0., p.x / g.w, p.y / g.h, tint));
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(art.clone()),
        });
        return;
    }
    let mut vertices = Vec::with_capacity((nx as usize + 1) * (ny as usize + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            let p = vec2((i as f32 * CELL).min(g.w), (j as f32 * CELL).min(g.h));
            let at = place(p);
            vertices.push(Vertex::new(at.x, at.y, 0., p.x / g.w, p.y / g.h, tint));
        }
    }
    let row = nx + 1;
    let indices = (0..ny)
        .flat_map(|j| (0..nx).map(move |i| j * row + i))
        .flat_map(|a| [a, a + 1, a + row, a + 1, a + row + 1, a + row])
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(art.clone()),
    });
}
/// 몸, 등의 물레, 빈손 석 장. 돌아설 때 따로 돈다. 저마다 원본과 반 크기.
pub struct Art {
    body: [Texture2D; 2],
    glove: [Texture2D; 2],
    drum: [Texture2D; 2],
    /// 천에 가린 바퀴살까지 채운 물레.
    wheel: [Texture2D; 2],
}
impl Art {
    pub fn new(atlas: &Image) -> Self {
        let g = sheet::GUARD;
        let whole = atlas.sub_image(Rect::new(g.x, g.y, g.w, g.h));
        let keep = |wanted: fn(Vec2) -> bool| {
            let mut i = whole.clone();
            for y in 0..i.height as usize {
                for x in 0..i.width as usize {
                    if !wanted(vec2(x as f32 + 0.5, y as f32 + 0.5)) {
                        i.bytes[(y * i.width as usize + x) * 4 + 3] = 0;
                    }
                }
            }
            [Texture2D::from_image(&i), Texture2D::from_image(&half(&i))]
        };
        let art = Self {
            // 팔꿈치 둘레는 몸에도 남겨 이음매가 벌어지지 않게 한다.
            body: keep(|p| !inside(&DRUM, p) && !(inside(&GLOVE, p) && fist(p) > 0.02)),
            glove: keep(|p| inside(&GLOVE, p)),
            drum: keep(|p| inside(&DRUM, p)),
            wheel: {
                let i = bare_wheel(&whole);
                [Texture2D::from_image(&i), Texture2D::from_image(&half(&i))]
            },
        };
        for t in art
            .body
            .iter()
            .chain(&art.glove)
            .chain(&art.drum)
            .chain(&art.wheel)
        {
            t.set_filter(FilterMode::Linear);
        }
        art
    }
}
/// 물레 앞면의 바퀴통과 테 안쪽. 그림의 px이고, 테는 옆에서 봐 납작하다.
const HUB: Vec2 = Vec2::new(257.5, 80.);
const RIM: Vec2 = Vec2::new(252.5, 79.);
const OPEN: Vec2 = Vec2::new(40.5, 57.5);
/// 바퀴통이 가리는 안쪽 몫.
const NAVE: f32 = 0.3;
const SPOKE: f32 = std::f32::consts::FRAC_PI_3;
/// 사슬이 감기는 반지름.
const REEL: f32 = 22.;
/// 앞면의 한 점. `r`은 바퀴통에서 0, 테 안쪽에서 1이다.
fn wheel(r: f32, a: f32) -> Vec2 {
    HUB.lerp(RIM, r) + Vec2::from_angle(a) * OPEN * r
}
/// 바퀴살 앞에 걸린 천과 손잡이.
const CLOTH: [(f32, f32); 9] = [
    (286., 100.),
    (281., 83.),
    (287., 82.),
    (294., 86.),
    (295., 104.),
    (290., 122.),
    (278., 132.),
    (277., 122.),
    (280., 100.),
];
/// 천이 가린 오른쪽 살을 맞은편 살로 채운다.
fn bare_wheel(whole: &Image) -> Image {
    let mut i = whole.clone();
    let read = |p: Vec2| {
        let at = |v: f32, n: u16| (v as i32).clamp(0, i32::from(n) - 1) as u32;
        whole.get_pixel(at(p.x, whole.width), at(p.y, whole.height))
    };
    for y in 78..140 {
        for x in 276..300 {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
            // 가운데가 몫을 따라 옮겨 가므로 몇 번 되풀이해 찾는다.
            let mut r = 0.5;
            for _ in 0..12 {
                r = ((p - HUB.lerp(RIM, r)) / OPEN).length();
            }
            let a = ((p - HUB.lerp(RIM, r)) / OPEN).to_angle();
            if r < 1.05 {
                i.set_pixel(x, y, read(wheel(r, a + std::f32::consts::PI)));
            }
        }
    }
    i
}
/// 바퀴살 앞의 천만 다시 얹는다. 첫 점이 가운데다.
fn drape(art: &Texture2D, tint: Color, place: impl Fn(Vec2) -> Vec2) {
    let g = sheet::GUARD;
    let vertices = CLOTH.map(|p| {
        let at = place(p.into());
        Vertex::new(at.x, at.y, 0., p.0 / g.w, p.1 / g.h, tint)
    });
    let n = CLOTH.len() as u16;
    let indices = (1..n)
        .flat_map(|i| [0, i, if i + 1 < n { i + 1 } else { 1 }])
        .collect();
    draw_mesh(&Mesh {
        vertices: vertices.into(),
        indices,
        texture: Some(art.clone()),
    });
}
/// 돌아간 바퀴살. 테와 바퀴통은 그림 그대로 두고 그 사이만 고리 모양 그물로 덮는다.
fn spokes(art: &Texture2D, turn: f32, tint: Color, place: impl Fn(Vec2) -> Vec2) {
    const N: u16 = 48;
    const RINGS: u16 = 4;
    let g = sheet::GUARD;
    let mut vertices = Vec::with_capacity(usize::from((N + 1) * (RINGS + 1)));
    for j in 0..=RINGS {
        let r = NAVE + (1. - NAVE) * j as f32 / RINGS as f32;
        for i in 0..=N {
            let a = i as f32 / N as f32 * std::f32::consts::TAU;
            let (at, from) = (place(wheel(r, a)), wheel(r, a - turn));
            vertices.push(Vertex::new(
                at.x,
                at.y,
                0.,
                from.x / g.w,
                from.y / g.h,
                tint,
            ));
        }
    }
    let row = N + 1;
    let indices = (0..RINGS)
        .flat_map(|j| (0..N).map(move |i| j * row + i))
        .flat_map(|a| [a, a + 1, a + row, a + 1, a + row + 1, a + row])
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(art.clone()),
    });
}
const DRUM: [(f32, f32); 21] = [
    (160., 0.),
    (300., 0.),
    (322., 60.),
    (325., 200.),
    (285., 190.),
    (264., 170.),
    (260., 152.),
    (233., 162.),
    (228., 156.),
    (222., 142.),
    (205., 132.),
    (196., 129.),
    (190., 122.),
    (189., 106.),
    (178., 104.),
    (172., 92.),
    (172., 84.),
    (164., 78.),
    (162., 60.),
    (160., 58.),
    (160., 40.),
];
const GLOVE: [(f32, f32); 21] = [
    (183., 170.),
    (182., 150.),
    (195., 139.),
    (212., 137.),
    (222., 142.),
    (228., 156.),
    (233., 162.),
    (250., 166.),
    (264., 169.),
    (281., 181.),
    (286., 200.),
    (281., 224.),
    (264., 241.),
    (246., 242.),
    (230., 235.),
    (217., 224.),
    (213., 214.),
    (215., 203.),
    (220., 195.),
    (211., 191.),
    (194., 181.),
];
fn inside(cut: &[(f32, f32)], p: Vec2) -> bool {
    let mut odd = false;
    for (i, &(ax, ay)) in cut.iter().enumerate() {
        let (bx, by) = cut[(i + 1) % cut.len()];
        if (ay > p.y) != (by > p.y) && p.x < ax + (p.y - ay) / (by - ay) * (bx - ax) {
            odd = !odd;
        }
    }
    odd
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
/// 빈손의 가운데와 팔꿈치.
const FIST: Vec2 = Vec2::new(243., 205.);
const ELBOW: Vec2 = Vec2::new(205., 153.);
/// 팔꿈치에서 주먹 쪽으로 갈수록 팔을 따라간다.
fn fist(p: Vec2) -> f32 {
    let along = (FIST - ELBOW).normalize();
    smooth(2., 42., (p - ELBOW).dot(along))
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
fn block(art: &Texture2D, l: &Look, tint: Color, shards: Option<Shards>) {
    let turn = Vec2::from_angle(LEVEL - l.tilt);
    let w = l.sleeve();
    fan(art, sheet::GUARD_ARM, &BLOCK, tint, |p| {
        let q = turn.rotate(vec2(EYE.x - p.x, p.y - EYE.y) / DENSE);
        whole(shards, 5, l.block, l.block + vec2(q.x * w, q.y))
    });
}
/// 사슬. 고리를 앞모습과 옆모습으로 번갈아 잇는다.
fn links(a: Vec2, b: Vec2, shards: Option<Shards>) {
    let d = b - a;
    let n = (d.length() / 6.5).round().max(1.) as usize;
    let turn = d.y.atan2(d.x);
    let deg = turn.to_degrees();
    let long = (d.length() / n as f32 * 0.8).max(5.);
    let at = |i: usize| {
        let c = a + d * (i as f32 / n as f32);
        shards.map_or((c, 1.), |b| {
            let (p, _, k) = b.fling(i + 40, c);
            (p, k)
        })
    };
    // 옆모습 고리가 뒤, 앞모습 고리가 앞이다.
    for i in (1..=n).step_by(2) {
        let (p, k) = at(i);
        let h = Vec2::from_angle(turn) * long * k;
        draw_line(p.x - h.x, p.y - h.y, p.x + h.x, p.y + h.y, 4.6 * k, INK);
        draw_line(p.x - h.x, p.y - h.y, p.x + h.x, p.y + h.y, 2.4 * k, LINK);
    }
    for i in (0..=n).step_by(2) {
        let (p, k) = at(i);
        draw_ellipse(p.x, p.y, (long + 1.2) * k, 4.4 * k, deg, INK);
        draw_ellipse(p.x, p.y, long * k, 3.4 * k, deg, LINK);
        draw_ellipse(p.x, p.y, (long - 2.4) * k, 1.3 * k, deg, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{foe::Kind, Input, Stage};
    use super::*;

    /// 밀고 달리는 동안 몸은 맞는 자리 뒤에 그려지고, 멈춘 뒤 뒷걸음 없이 제자리에 선다.
    #[test]
    fn a_charging_body_is_drawn_behind_its_box_and_catches_up() {
        for face in [1., -1.] {
            let mut f = Foe::new(Kind::Guard, vec2(600., 200.));
            (f.face, f.way, f.mood, f.age) = (face, Way::Rush, Mood::Tell, 31);
            let mut g = Guard::default();
            let mut last = f32::MIN;
            for t in 0..60u16 {
                (f.mood, f.age) = match t {
                    0..4 => (Mood::Tell, 28 + t),
                    4..26 => (Mood::Strike, t - 4),
                    _ => (Mood::Rest, t - 26),
                };
                if f.mood == Mood::Strike {
                    f.at.x += 9. * face;
                }
                g.tick(&f, 0.);
                let box_mid = f.at.x + f.size().x * 0.5;
                let late = (box_mid - g.now.foot.x) * face;
                let ahead = g.now.foot.x * face;
                assert!(ahead >= last - 0.01, "{t} {late}");
                last = ahead;
                if (14..26).contains(&t) {
                    assert!((30. ..=BEHIND).contains(&late), "{t} {late}");
                }
                if t == 59 {
                    assert!(late.abs() < 0.5, "{late}");
                }
            }
        }
    }
    #[test]
    fn the_wheel_spins_fast_as_the_block_falls_and_slowly_as_it_climbs() {
        let f = Foe::new(Kind::Guard, vec2(200., 200.));
        let mut g = Guard::default();
        let spin = |g: &mut Guard, out: f32, n: usize| -> Vec<f32> {
            (0..n)
                .map(|_| {
                    let old = g.wheel[1];
                    g.wind(&f, out);
                    g.wheel[1] - old
                })
                .collect()
        };
        let most = |v: &[f32]| v.iter().fold(0f32, |m, x| m.max(x.abs()));
        let fall = spin(&mut g, 12., 7);
        // 바닥에 닿아도 바로 멎지 않고 조금 헛돈다.
        let idle = spin(&mut g, 0., 30);
        assert!(idle[0] > 0.1 && idle[29].abs() < 0.02);
        let climb = spin(&mut g, -2.4, 35);
        assert!(climb.iter().all(|x| *x < 0.));
        assert!(most(&fall) > most(&climb) * 2.5);
        // 살 하나의 반보다 빨리 돌면 거꾸로 도는 것처럼 보인다.
        assert!(most(&fall) < SPOKE * 0.5);
    }
    #[test]
    fn the_far_spoke_fills_the_one_behind_the_cloth() {
        for a in [0.2, 1.4, 3.] {
            for r in [NAVE, 1.] {
                let p = wheel(r, a);
                assert!((0. ..sheet::GUARD.w).contains(&p.x) && p.y > 0.);
            }
        }
        let open = |p: (f32, f32)| ((Vec2::from(p) - RIM) / OPEN).length();
        assert!(CLOTH.iter().all(|p| open(*p) < 1.2));
    }
    #[test]
    fn a_guard_with_no_room_ahead_crumbles_on_its_knees() {
        let fall = |room: f32| {
            let mut g = Guard::default();
            g.topple(1., |x| x < room, |_| false);
            (g.kneels, g.shift)
        };
        assert_eq!(fall(200.), (false, 0.));
        assert_eq!(fall(30.), (true, -20.));
        // 조금 모자라면 그만큼만 뒤로 끌려간다.
        let (kneels, shift) = fall(110.);
        assert!(!kneels && (-20. ..0.).contains(&shift), "{shift}");
    }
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
                g.tick(&s.foes[0], f32::MIN);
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
    fn a_walking_guard_puts_one_boot_down_before_the_other() {
        let seen = watch(330, 100, |_| 0.);
        let mut lands = vec![];
        for w in seen.windows(2) {
            for i in 0..2 {
                if w[0].1.feet[i].age > 0. && w[1].1.feet[i].age <= 0. {
                    lands.push(i);
                }
            }
            // 적어도 한 발은 늘 바닥에 있고, 디딘 발은 뜨지 않는다.
            let (f, g) = &w[1];
            let floor = f.at.y + f.size().y;
            let down: Vec<_> = g.feet.iter().filter(|b| b.age <= 0.).collect();
            assert!(!down.is_empty());
            assert!(down.iter().all(|b| (b.at.y - floor).abs() < 0.01));
        }
        assert!(lands.len() >= 4, "{lands:?}");
        assert!(lands.windows(2).all(|w| w[0] != w[1]), "{lands:?}");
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
            let hand = |l: Look| l.glove(FIST);
            assert!((hand(a) - hand(b)).length() < 20., "{a:?} {b:?}");
        }
    }
    #[test]
    fn a_stunned_body_slumps_and_a_dead_one_topples_then_goes() {
        let mut f = Foe::new(Kind::Guard, vec2(400., 400.));
        f.ground = true;
        let mut g = Guard::default();
        let mut run = |f: &mut Foe, mood: Mood, ticks: u16| {
            f.mood = mood;
            for age in 1..=ticks {
                f.age = age;
                g.tick(f, 0.);
            }
            g.clone()
        };
        let head = |g: &Guard| g.now.lift(vec2(10., -110.), 0.).y - g.now.foot.y;
        let up = run(&mut f, Mood::Walk, 40);
        let stun = run(&mut f, Mood::Stunned, 40);
        assert!(head(&stun) > head(&up) + 25.);
        assert!(stun.now.block.y >= stun.now.foot.y + LANDED - 1.);
        assert!(stun.now.tip().y > up.now.tip().y + 25.);
        let dead = run(&mut f, Mood::Dead, DOWN as u16 + 10);
        assert!(head(&dead) > -45., "{}", head(&dead));
        assert!(dead.now.boots == stun.now.boots);
        // 주저앉아 있다가 쓰러지면 도로 일어서지 않는다.
        let mut g = stun.clone();
        let mut last = head(&g);
        f.mood = Mood::Dead;
        for age in 1..=DOWN as u16 {
            f.age = age;
            g.tick(&f, 0.);
            assert!(head(&g) > last - 3., "{age} {last} {}", head(&g));
            last = head(&g);
        }
    }
    #[test]
    fn a_countered_block_is_hauled_and_stays_under_the_roof() {
        let mut f = Foe::new(Kind::Guard, vec2(400., 400.));
        f.ground = true;
        let floor = f.at.y + f.size().y;
        let roof = floor - 170.;
        let mut g = Guard::default();
        for (mood, ages) in [(Mood::Rest, 0..20), (Mood::Tell, 22..44)] {
            for age in ages {
                (f.mood, f.age) = (mood, age);
                let old = g.now.block;
                g.tick(&f, roof);
                assert!(g.now.block.y >= roof + ROOM);
                if mood == Mood::Tell && age < 37 {
                    assert!((g.now.block - old).length() < 30., "{age}");
                }
            }
        }
    }
}
