//! 갈고리 구간을 그린다. 규칙은 바꾸지 않고 읽기만 한다.
use super::{
    foe::{Foe, Kind, Mood, Way},
    map::{Cell, Tile, TILE},
    sheet, Event, Mark, Rope, Stage, BODY, T,
};
use crate::painted::kit;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
/// 그림 한 장에서 오린 자리와 기준점. 그림 2.4px이 화면 1이다.
#[derive(Clone, Copy)]
pub struct Part {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    px: f32,
    py: f32,
}
impl Part {
    pub const fn new(x: f32, y: f32, w: f32, h: f32, px: f32, py: f32) -> Self {
        Self { x, y, w, h, px, py }
    }
}
const DENSE: f32 = 2.4;
const INK: Color = color_u8!(12, 20, 32, 255);
const THREAD: Color = color_u8!(226, 62, 36, 255);
const PALE: Color = color_u8!(255, 240, 208, 255);
const BRASS: Color = color_u8!(250, 200, 104, 255);
const HOT: Color = color_u8!(255, 214, 120, 255);
/// 갈고리를 누른 대답이 이어지는 틱.
const READY: u8 = 8;
/// 뗀 조준 표시가 옅어지며 남는 틱.
const LINGER: u8 = 5;
/// 망치는 검의 그림을 빌려 쓰지만 닿는 거리는 검보다 짧다. 내딛는 만큼을 이만큼 덜어
/// 머리가 맞는 네모보다 한참 앞서 나가 보이지 않게 한다. 무거운 것을 끌어당겼다 치는 몸짓으로 읽힌다.
const HEFT: f32 = 14.;
/// 다음 틱에 몸을 물려 그릴 만큼. 준비하는 동안 물러났다가 거두며 돌아온다.
fn heft(s: &Stage, now: f32) -> f32 {
    let h = &s.hero;
    let swings = s.weapon == crate::combat::Weapon::Hammer
        && h.ground
        && h.swing.is_some()
        && h.swing_dir.y == 0.
        && matches!(s.rope, Rope::Idle);
    let goal = if swings { -HEFT * h.face } else { 0. };
    now + (goal - now).clamp(-2., 2.)
}
const STRIDE: f32 = 132.;
/// 줄을 끌며 뛸 때의 짧은 한 바퀴.
const HAUL: f32 = 88.;
/// 가만히 서서 한 번 숨 쉬는 틱.
const BREATH: u32 = 108;
/// 선 자세에서 달려 나갈 때 시작하는 자리. 뒷발이 막 땅을 민다.
const PUSH: f32 = STRIDE * 12. / 16.;
/// 내려앉아 받는 틱. 그 뒤로 네 틱에 걸쳐 검을 뒤로 넘긴다.
const LANDS: u8 = 5;
/// 줄을 쥐고 달리는 칸 가운데 겨누는 몸과 가장 비슷한 칸.
const AIMED: f32 = HAUL * 12.5 / 32.;
/// 검을 뒤에 끄는 채로 달리기 시작하는 칸.
const TRAILING: f32 = HAUL * 4.5 / 32.;
/// 다 휘두른 베기에서 딴 몸짓으로 넘어갔으면(`was`는 그때의 틱) 그 베기가 끝날 때까지 넘어간 채다.
/// 새로 베기 시작하면 틱이 처음으로 돌아간다.
fn settles(was: Option<u8>, swing: Option<u8>, leaves: bool) -> bool {
    swing.is_some_and(|age| leaves || was.is_some_and(|was| age >= was))
}
/// 줄을 탄 공격의 몸짓(`was`)이 끝났는데(`now`) 그 베기는 남았는가. 새로 벤 첫 틱은 아니다.
fn outlasts(was: bool, now: bool, swing: Option<u8>) -> bool {
    was && !now && swing != Some(0)
}
/// 첫 타를 다 휘두른 틱. 이때부터 다시 달릴 수 있다.
const FIRST: u8 = 13;

// Keep the same grip while the boots catch up. A full reversal takes at
// least nine simulation ticks. Small speed changes don't toggle the pose.
#[derive(Default)]
struct SwingLegs {
    frame: u8,
    wait: u8,
}
impl SwingLegs {
    fn step(&mut self, hanging: bool, forward: f32) {
        if !hanging {
            *self = Self::default();
            return;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        let target = (2.0 + forward * 0.28).clamp(0., 5.);
        if (target - self.frame as f32).abs() > 0.7 {
            if target > self.frame as f32 {
                self.frame += 1;
            } else {
                self.frame -= 1;
            }
            self.wait = 1;
        }
    }
}
/// 빛이 바닥 돌 밑으로 새지 않게 `p`를 그 아래 첫 바닥의 윗면까지만 내린다. `top`은 빛이 도는
/// 가운데의 높이다. 벽 속은 바닥으로 보지 않는다.
fn above(s: &Stage, top: f32, p: Vec2) -> Vec2 {
    let solid = |y: i32| s.map.get(Cell(Cell::at(p).0, y)).blocks();
    let floor =
        (Cell::at(vec2(p.x, top)).1 + 1..=Cell::at(p).1).find(|y| solid(*y) && !solid(y - 1));
    // 얇은 발판은 지도의 칸이 아니다.
    let shelf = |b: &crate::collision::Aabb| (b.x..b.right()).contains(&p.x) && b.y > top;
    let shelf = s.ledge.filter(shelf).map_or(p.y, |b| b.y);
    let floor = floor.map_or(p.y, |y| y as f32 * TILE);
    vec2(p.x, p.y.min(floor).min(shelf))
}
/// 몸 가운데를 도는 휜 빛. 각도는 앞이 0이고 화면에서 시계 방향으로 는다.
#[derive(Clone, Copy)]
struct Crescent {
    mid: Vec2,
    face: f32,
    r: Vec2,
    from: f32,
    to: f32,
    /// 가장 두꺼운 자리(0~1).
    peak: f32,
    light: f32,
    rush: bool,
}
impl Crescent {
    /// `stage`가 있으면 바닥에서 잘린다.
    fn draw(&self, dim: f32, stage: Option<&Stage>) {
        let light = self.light * dim;
        let turn = |u: f32| {
            let v = Vec2::from_angle(self.from + (self.to - self.from) * u);
            vec2(v.x * self.face, v.y)
        };
        let n = 36;
        // 다 벤 뒤 짧아진 빛은 함께 가늘어진다. 허공에 둥근 점이 남지 않는다.
        let long = (self.to - self.from).abs() * self.r.max_element();
        for i in 0..n {
            let (u, v) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let x = if u < self.peak {
                u / self.peak * 0.5
            } else {
                0.5 + (u - self.peak) / (1. - self.peak).max(0.01) * 0.5
            };
            // 꼬리는 길게 가늘어지고 머리는 도톰하다.
            let taper = if u < self.peak { 0.95 } else { 0.5 };
            let thick = (x * (1. - x) * 4.).max(0.).powf(taper) * light;
            if thick <= 0. {
                continue;
            }
            let (a, b) = (turn(u), turn(v));
            // 납작한 빛은 두께도 함께 얇다.
            let w = if self.rush { 29. } else { 19. } * (0.4 + 0.6 * self.r.y / self.r.x).min(1.);
            let w = w.min(long * 0.2) * thick;
            let c = if self.rush { HOT } else { PALE };
            let at = |a: Vec2, w: f32| {
                let p = self.mid + a * (self.r - Vec2::splat(w));
                stage.map_or(p, |s| above(s, self.mid.y, p))
            };
            let (p0, p1) = (at(a, 0.), at(b, 0.));
            let (q0, q1) = (at(a, w), at(b, w));
            let (inner, next) = (at(a, w * 1.6), at(b, w * 1.6));
            draw_triangle(q0, q1, inner, fade(THREAD, light * 0.62));
            draw_triangle(inner, q1, next, fade(THREAD, light * 0.62));
            draw_triangle(p0, p1, q0, fade(c, light * 0.95));
            draw_triangle(q0, p1, q1, fade(c, light * 0.95));
            // 바닥에서 잘린 자리에는 흰 테가 없다.
            let whole = |a: Vec2, p: Vec2| p.y >= self.mid.y + a.y * self.r.y;
            if whole(a, p0) && whole(b, p1) {
                let wide = (long * 0.08).min(3.);
                draw_line(p0.x, p0.y, p1.x, p1.y, wide, fade(WHITE, light));
            }
        }
    }
}
/// 공중에서 벤 빛. 땅에 닿아도 그 자리에서 잦아든다.
#[derive(Clone, Copy)]
enum Glow {
    Ring(Crescent),
    Path(Trail, Vec2),
}
/// 공중에서 돌던 빛이 내려앉은 뒤 사라지는 틱.
/// 바늘 끝에서 줄이 묶인 고리까지.
const RING: Vec2 = vec2(-31., 4.);
const EMBER: u8 = 6;
/// 다시 나올 때 실이 모이는 틱.
const WAKE: u8 = 9;
/// 누운 몸이 옅어지는 마지막 틱.
const FADE: f32 = 10.;
/// 피하며 지나온 자리의 모습이 사라지기까지.
const SHADE: u8 = 10;
/// 되짚어 온 몸이 지금의 자세로 먼저 서는 틱.
const UPRIGHT: u8 = 3;
fn upright(back: &crate::echo::Rewind) -> bool {
    back.age + UPRIGHT >= crate::tuning::REWIND
}
/// 맞은 표시가 남는 틱.
const SCAR: u8 = 12;
/// 허공을 내려 벨 때 검끝에서 휘어 내려가는 빛의 크기.
const HOOK: Vec2 = vec2(46., 62.);
const DUSK: Color = Color::new(0.82, 0.68, 1., 1.);
/// 땅에서 앞을 베는 세 타와 띄운 적을 공중에서 베는 앞의 두 타의 빛. 그림을 구울 때 잰 검끝의 길을 그대로 따라간다.
#[derive(Clone, Copy)]
struct Trail {
    /// 1~3은 땅의 세 타, 4와 5는 공중의 두 타.
    chain: u8,
    face: f32,
    /// 첫 판정 틱부터 잰 머리와 꼬리의 틱.
    head: f32,
    tail: f32,
    light: f32,
    rush: bool,
    /// 검끝의 길을 도는 가운데로 당기는 비율. 망치는 머리가 검끝보다 안쪽에 있다.
    reach: f32,
    /// 올려 벤 빛의 배를 맞는 네모의 끝까지 앞으로 더 내미는 비율.
    belly: f32,
    /// 그림자의 검이 남기는 빛.
    dusk: bool,
}
impl Trail {
    fn of(s: &Stage) -> Option<Self> {
        let h = &s.hero;
        let live = h.swing?.checked_sub(h.windup())? as f32;
        let chain = match (!h.aloft(), h.flurry) {
            (true, _) if h.swing_dir.y == 0. => h.tier().min(3),
            (false, n @ 1..=2) if !s.hanging() => 3 + n,
            _ => return None,
        };
        // 첫 타는 검이 등 뒤로 가면 앞쪽의 빛부터 바로 지운다.
        let last = T.active + if matches!(chain, 1 | 4) { 1 } else { 4 };
        let k = (live / last as f32).min(1.);
        // 머리는 그 틱에 그린 검끝이다. 꼬리는 칼을 당긴 자리에서 뒤따라온다.
        let (back, end) = match chain {
            1 => (-1., 5.),
            2 | 4 | 5 => (-1.6, 5.),
            _ => (-1.6, 1.),
        };
        Some(Self {
            chain,
            face: h.face,
            head: live.min(end),
            tail: back
                + (end - back)
                    * match chain {
                        1 | 4 => k.powf(1.5),
                        2 => k * k,
                        // 올려 벤 빛은 몸 앞에서 머리 위까지 이어진 채 잠깐 머문다.
                        5 => k * k * k,
                        _ => k * (2. - k),
                    },
            light: 1. - if chain == 5 { k * k * k } else { k * k },
            rush: chain == 3 || h.v.length() > T.rush,
            // 옆으로 도는 첫 타는 빛의 끝이 머리 앞으로 칼날처럼 삐져나오지 않게 더 당긴다.
            reach: match (s.weapon, chain) {
                (crate::combat::Weapon::Hammer, 1 | 4) => 0.78,
                (crate::combat::Weapon::Hammer, _) => 0.94,
                // 공중의 빛은 칼끝보다 조금 멀리 뻗는다. 맞는 네모가 땅에서보다 넓다.
                (_, 4) => 1.18,
                // 긴 창은 빛의 머리도 더 멀리 있다.
                (crate::combat::Weapon::Spear, 5) => 1.5,
                (_, 5) => 1.15,
                _ => 1.,
            },
            belly: match (s.weapon, chain) {
                (crate::combat::Weapon::Hammer, 5) => 0.2,
                (crate::combat::Weapon::Sword, 5) => 0.2,
                (crate::combat::Weapon::Spear, 5) => 0.35,
                _ => 0.,
            },
            dusk: false,
        })
    }
    /// 몸통을 감고 도는 납작한 베기인가.
    fn wraps(&self) -> bool {
        matches!(self.chain, 1 | 4)
    }
    /// 빛이 도는 가운데.
    fn hub(&self) -> Vec2 {
        match self.chain {
            1 => vec2(34. * self.face, -38.),
            4 => vec2(12. * self.face, -36.),
            5 => vec2(4. * self.face, -52.),
            _ => vec2(20. * self.face, -48.),
        }
    }
    /// 발에서 잰 자리와, 화면 안쪽으로 들어간 깊이.
    fn at(&self, t: f32) -> (Vec2, f32) {
        let path = &super::cel_map::SWEEP[usize::from(self.chain) - 1];
        let i = ((t + 2.) * 8.).clamp(0., path.len() as f32 - 1.);
        let (a, b) = (path[i as usize], path[i.ceil() as usize]);
        let [x, y, z] = std::array::from_fn(|n| a[n] + (b[n] - a[n]) * i.fract());
        // 공중의 첫 타는 비스듬히 내려다본 고리라, 몸 앞을 지나는 쪽이 더 처진다.
        let y = if self.chain == 4 { y - z * 0.5 } else { y };
        let hub = self.hub();
        // 빛의 머리는 검끝에 붙고, 맞는 높이에서만 앞으로 나온다.
        let bulge = (1. - ((y + 45.) / 60.).powi(2)).max(0.);
        let reach = vec2(self.reach + self.belly * bulge, self.reach);
        (hub + (vec2(x * self.face, y) - hub) * reach, z)
    }
    /// `near`면 몸보다 앞에 있는 쪽만 그린다. 첫 타만 몸을 한 바퀴 감는다.
    fn draw(&self, foot: Vec2, near: bool, stage: Option<&Stage>) {
        const N: usize = 40;
        if self.light <= 0. {
            return;
        }
        // 빛의 두께는 도는 가운데를 향한다. 납작하게 도는 첫 타는 위아래로 붙는다.
        let hub = self.hub();
        let flat = if self.wraps() { 0.3 } else { 1. };
        let along = |i: usize| self.tail + (self.head - self.tail) * i as f32 / N as f32;
        // 검이 멈춘 뒤에는 남은 길이 짧아지는 만큼 빛도 가늘어진다.
        let long: f32 = (1..=N)
            .map(|i| self.at(along(i)).0.distance(self.at(along(i - 1)).0))
            .sum();
        let width: f32 = [8., 14., 18., 18., 28.][usize::from(self.chain) - 1];
        let width = width.min(long * 0.2);
        let color = match (self.dusk, self.rush) {
            (true, _) => DUSK,
            (_, true) => HOT,
            _ => PALE,
        };
        let light = self.light;
        // 한 자리의 바깥 선, 빛, 붉은 꼬리. 두께는 휜 안쪽으로 붙는다.
        let section = |i: usize| {
            let u = i as f32 / N as f32;
            let (p, z) = self.at(along(i));
            let inward = ((hub - p) * vec2(flat, 1.)).normalize_or_zero();
            let x = if u < 0.7 {
                u / 0.7 * 0.5
            } else {
                0.5 + (u - 0.7) / 0.6
            };
            let w = inward * (width * (x * (1. - x) * 4.).max(0.).sqrt() * light);
            let set = [foot + p, foot + p + w, foot + p + w * 1.6];
            let cut = set.map(|q| stage.map_or(q, |s| above(s, foot.y + hub.y, q)));
            (z, cut, cut[0] == set[0])
        };
        let mut last = section(0);
        for i in 1..=N {
            let next = section(i);
            // 뻗은 팔과 검은 가리지 않는다. 몸통을 감는 쪽만 앞에 얹고, 팔에 닿기 전에
            // 가늘어져 몸 뒤의 빛으로 넘어간다.
            let front = self.wraps() && last.0 + next.0 < 0.;
            let wrap = |p: Vec2| ((26. - (p.x - foot.x) * self.face) / 36.).clamp(0., 1.);
            let (from, to) = (wrap(last.1[0]), wrap(next.1[0]));
            let shown = if near {
                front && from + to > 0.
            } else {
                !front || from.min(to) < 1.
            };
            if shown {
                let thin = |p: [Vec2; 3], k: f32| match near {
                    true => p.map(|q| p[0] + (q - p[0]) * k),
                    false => p,
                };
                let (a, b) = (thin(last.1, from), thin(next.1, to));
                for (j, c) in [fade(color, 0.95 * light), fade(THREAD, 0.62 * light)]
                    .into_iter()
                    .enumerate()
                {
                    draw_triangle(a[j], b[j], a[j + 1], c);
                    draw_triangle(a[j + 1], b[j], b[j + 1], c);
                }
                // 바닥에서 잘린 자리에는 흰 테가 없다.
                if last.2 && next.2 {
                    draw_line(a[0].x, a[0].y, b[0].x, b[0].y, 2., fade(WHITE, light));
                }
            }
            last = next;
        }
    }
}

// One sampled pose per simulation tick. A hit stop repeats the same
// cell, and a buffered link replaces the recovery immediately.
pub(crate) mod air;
mod bits;
mod cel;
pub(crate) use cel::Imprint;
mod blaze;
mod cable;
mod city;
mod cloth;
mod crab;
mod dial;
mod ease;
mod guard;
mod lens;
mod line;
mod parry;
mod prop;
mod ready;
mod wield;
use bits::{Bit, Bits, Kind as Spray, Look};
use cel::Cel;

pub struct Show {
    /// 화살표가 가리킬 새 종.
    pub goal: Option<crate::way::Way>,
    /// 화살표가 가리키는 각도. 모퉁이가 바뀌어도 확 돌지 않게 따라간다.
    pub point: f32,
    clamp: Texture2D,
    cel: Cel,
    impact: Option<Star>,
    /// 줄을 탄 공격이 남긴 빛.
    blaze: Option<blaze::Blaze>,
    travel: f32,
    legs: SwingLegs,
    footing: cel::Footing,
    cloth: cloth::Cloth,
    /// 되짚어 가는 동안 입은 지난 모습.
    film: Option<Imprint>,
    ease: ease::Ease,
    /// 겨누는 자세.
    aims: ready::Ready,
    /// 던지는 틱에 이어 갈 무기.
    wield: wield::Wield,
    /// 걸면 처지는 가로줄.
    cable: cable::Cable,
    /// 앞 틱에 그린 목과 기울기, 그리고 떠 있었는가. 몸의 자리에서 잰다.
    worn: Option<(Vec2, f32, bool)>,
    /// 갈고리를 누른 뒤 지난 틱.
    ready: u8,
    /// 마지막으로 보인 조준 표시와, 뗀 뒤 옅어지는 데 남은 틱.
    trace: (Mark, Vec2, u8),
    refill: dial::Refill,
    /// 매달린 몸이 줄 쪽으로 기운 각도.
    sway: f32,
    sway_was: f32,
    /// 망치를 휘두를 때 몸을 뒤로 물려 그리는 만큼과 앞 틱의 값.
    heft: f32,
    heft_was: f32,
    /// 바늘이 가리키던 각도. 손에 바짝 붙으면 이것을 지킨다.
    needle: f32,
    line: line::Line,
    props: prop::Props,
    focus: prop::Focus,
    /// 이 틱에 던져져 부서진 적의 자리, 날던 쪽, 먼지의 수.
    crushed: Vec<(Vec2, Vec2, usize)>,
    /// 이 틱에 무너진 기둥의 칸과, 넘어가는 덩어리들.
    broken: Vec<Cell>,
    wrecks: Vec<prop::Wreck>,
    /// 이 틱에 내려앉은 발과 빠르기.
    trod: Option<(Vec2, f32)>,
    /// 이 틱에 울린 종.
    struck: Option<Vec2>,
    /// 앞 틱에도 줄이 나가 있었다.
    reeling: bool,
    /// 바늘이 박힌 벽의 안쪽.
    bite: Option<Vec2>,
    fall: Option<cel::Fall>,
    /// 앞 틱에 적을 들고 있었는가.
    held: bool,
    /// 끌려오던 적의 가운데, 그리고 잡은 손까지 남은 거리.
    yanked: Option<Vec2>,
    clasp: Vec2,
    facing: f32,
    /// 앞 틱에 던지고 있었는가.
    threw: bool,
    /// 앞 틱에 벤 나이. 다 거둔 뒤로는 마지막 칸에 머문다.
    cutting: u8,
    /// 다 휘두른 베기를 그만 그리고 딴 몸짓으로 넘어갔다. 그 베기의 그림으로는 돌아가지 않는다.
    settled: bool,
    /// 앞 틱에 줄을 탄 공격을 그리고 있었다.
    tricked: bool,
    /// 이번 타를 이은 틱에 보이던 앞 타의 칸.
    linked: u8,
    /// 달리다 멈출 때 뒤꿈치를 박은 뒤로 지난 틱.
    halt: u8,
    /// 검을 뒤에 둔 채 고리를 던졌거나 적을 끌어오는가.
    trails: bool,
    /// 땅에서 줄에 끌려 미끄러진 틱.
    drag: u8,
    /// 앞 틱의 빠르기.
    pace: f32,
    /// 미끄러지며 돈 뒤 달려 나가기까지 웅크림을 지키는 틱.
    skid: u8,
    /// 쓰러진 동안 주인공 말고 모두를 덮는 어둠. 0에서 1까지.
    dusk: f32,
    /// 피하기 시작하고 지난 틱과 남은 틱.
    dash: (u8, u8),
    /// 마지막 회피가 뒤로 물러난 것이었다.
    retreat: bool,
    /// 피하기 시작하는 두 틱의 칸과, 물러난 뒤 일어선 틱.
    draws: [usize; 2],
    rest: u8,
    /// 맞지 않는 동안 지나온 자리에 남은 모습과 지난 틱.
    wakes: Vec<(Imprint, u8)>,
    idle: u32,
    landing: u8,
    grabbing: u8,
    recoil: u8,
    /// 줄을 감아 오른 틱과 앞 틱의 줄 길이.
    climb: u16,
    length: Option<f32>,
    /// 공중 베기의 마지막 빛과 내려앉은 뒤로 지난 틱.
    /// 막 맞은 자리. 어느 쪽에서 맞았는지는 다음 틱에 안다.
    wound: Option<Vec2>,
    /// 맞은 자리, 맞은 쪽, 지난 틱.
    scar: Option<(Vec2, f32, u8)>,
    wake: u8,
    /// 앞 틱에 검이 몸 앞에 있었는가, 그리고 그 검을 뒤로 넘기는 데 남은 틱.
    ahead: bool,
    gather: u8,
    /// 머리 위로 벤 채 막 내려앉은 틱인가.
    falls: Option<usize>,
    parry: parry::Parry,
    ember: Option<(Glow, u8)>,
    /// 맞고 뒤로 뜬 뒤로 지난 틱.
    tossed: u8,
    /// 맞고 날아가는 몸짓.
    blow: cel::Blow,
    /// 떠밀리기를 마치고 젖힌 허리를 도로 세우는 남은 틱.
    righting: u8,
    /// 빠르게 흔들리다 줄을 놓고 길게 뻗은 몸.
    soar: Option<cel::Soar>,
    roped: bool,
    /// 맞은 틱의 눌림과 떨림.
    flinch: ease::Flinch,

    /// 원본과 반으로 줄인 것. 화면이 성기면 줄인 쪽이 덜 지글거린다.
    art: [Texture2D; 2],
    bits: Bits,
    /// 던져져 날던 적마다 앞 틱의 가운데와 빠르기.
    flung: Vec<(Vec2, Vec2)>,
    /// 땅을 디딘 적의 발.
    stood: Vec<Vec2>,
    /// 지금 베는 쪽.
    cut: Vec2,
    /// 바닥을 내려치는 셋째 타다.
    slams: bool,
    lens: lens::Lens,
    /// 마지막으로 그린 화면의 크기.
    screen: std::cell::Cell<Vec2>,
    /// 몸 가운데. 때린 쪽을 여기서 잰다.
    mid: Vec2,
    squash: f32,
    lean: f32,
    pub time: u32,
    pub cheer: u16,
    /// 문지기마다 디딘 발과 사슬. 적 순서와 같고, 문지기가 아니면 쓰지 않는다.
    guards: Vec<guard::Guard>,
    crabs: Vec<crab::Crab>,
    /// 나는 적의 그림만의 기억. 탐험의 적 순서와 같다.
    pub wings: Vec<crate::painted::flyer::Wing>,
    guard_art: guard::Art,
    pub touch: bool,
    /// 위쪽 안내 글이 끝나는 높이. 글이 두 줄이 되면 화면이 그만큼 더 비켜 선다.
    pub sign: f32,
    /// 그 높이를 부드럽게 따라간 값.
    brow: f32,
    /// 도시에서 엄지에 가린 적을 비켜 보이려고 화면이 오른쪽으로 간 만큼. 앞 틱과 이번 틱.
    aside: (f32, f32),
}
/// 네 점을 하나로 줄인다. 비치는 점의 색은 비치는 만큼만 섞는다.
fn half(i: &Image) -> Image {
    let (w, h) = (i.width as usize, i.height as usize);
    let mut out = Image::gen_image_color(i.width / 2, i.height / 2, BLANK);
    for y in 0..h / 2 {
        for x in 0..w / 2 {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = ((y * 2 + dy) * w + x * 2 + dx) * 4;
                let a = i.bytes[p + 3] as u32;
                for (k, s) in sum.iter_mut().take(3).enumerate() {
                    *s += i.bytes[p + k] as u32 * a;
                }
                sum[3] += a;
            }
            let p = (y * (w / 2) + x) * 4;
            for k in 0..3 {
                out.bytes[p + k] = (sum[k] / sum[3].max(1)) as u8;
            }
            out.bytes[p + 3] = (sum[3] / 4) as u8;
        }
    }
    out
}
/// 금 간 돌에 그려진 두 가지 금의 길. 한 칸 안의 자리다.
const CRACKS: [&[(f32, f32)]; 2] = [
    &[
        (16., 0.),
        (9.4, 5.4),
        (15.2, 9.),
        (9.4, 12.5),
        (8.3, 18.3),
        (13.3, 24.4),
        (19.2, 29.4),
        (23.5, 34.),
        (18.3, 38.),
        (18., 40.),
    ],
    &[
        (21.3, 0.),
        (25., 6.),
        (19.6, 12.3),
        (23.7, 19.4),
        (15., 26.7),
        (24.8, 36.3),
        (19.6, 40.),
    ],
];
/// 그려진 금을 따라 틈이 벌어진다.
fn split(at: Vec2, c: Cell, open: f32) {
    let w = 1.6 + open * 4.4;
    let path = CRACKS[(c.0 + c.1).rem_euclid(2) as usize];
    for l in path.windows(2) {
        let [a, b] = [l[0], l[1]].map(|p| at + vec2(p.0, p.1));
        draw_line(a.x, a.y, b.x, b.y, w, INK);
        draw_circle(a.x, a.y, w * 0.5, INK);
    }
}
/// 맞은 자리의 별. `slam`이면 바닥을 따라 양쪽으로 길다.
#[derive(Clone, Copy)]
struct Star {
    at: Vec2,
    turn: f32,
    n: u8,
    slam: bool,
}
fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
/// 어두운 테를 두른 굵은 금.
fn rimmed(a: Vec2, b: Vec2, c: Color, k: f32) {
    draw_line(a.x, a.y, b.x, b.y, 8., fade(INK, k));
    draw_line(a.x, a.y, b.x, b.y, 4., fade(c, k));
}
/// 지금 빠르기로 떨어지면 내려앉을 바닥의 높이와 그때까지의 틱. 화면이 미리 내려다보는 데만 쓴다.
fn landing(s: &Stage) -> Option<(f32, f32)> {
    let (mut foot, mut v) = (s.hero.at + vec2(BODY.x * 0.5, BODY.y), s.hero.v);
    for t in 1..60 {
        v.y = (v.y + T.gravity_down).min(T.fall);
        foot += v;
        for side in [-0.4, 0.4] {
            let c = Cell::at(foot + vec2(BODY.x * side, 0.));
            let tile = s.map.get(c);
            if v.y > 0. && (tile.blocks() || tile == Tile::Plank) {
                return Some((c.1 as f32 * TILE, t as f32));
            }
        }
    }
    None
}
/// 두 각도의 차이를 가까운 쪽으로 잰다.
fn ease_turn(gap: f32) -> f32 {
    (gap + PI).rem_euclid(TAU) - PI
}
fn mix(a: Vec2, b: Vec2, k: f32) -> Vec2 {
    a + (b - a) * k
}
/// 한 줄짜리 안내가 끝나는 높이.
pub const LINE: f32 = 73.;
impl Show {
    pub fn new(s: &Stage) -> Self {
        let full = Image::from_file_with_format(
            include_bytes!("../../assets/hook/atlas.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        let art = [
            Texture2D::from_image(&full),
            Texture2D::from_image(&half(&full)),
        ];
        for t in &art {
            t.set_filter(FilterMode::Linear);
        }
        Self {
            goal: None,
            point: 0.,
            cel: Cel::load(),
            clamp: Texture2D::from_file_with_format(
                include_bytes!("../../assets/hook/clamp.png"),
                Some(ImageFormat::Png),
            ),
            impact: None,
            blaze: None,
            travel: 0.,
            legs: SwingLegs::default(),
            footing: cel::Footing::default(),
            cloth: cloth::Cloth::new(),
            film: None,
            ease: ease::Ease::default(),
            aims: Default::default(),
            cable: Default::default(),
            wield: Default::default(),
            worn: None,
            ready: READY,
            trace: (Mark::Empty, Vec2::ZERO, 0),
            refill: dial::Refill::default(),
            sway: 0.,
            sway_was: 0.,
            heft: 0.,
            heft_was: 0.,
            needle: 0.,
            line: line::Line::default(),
            props: prop::Props::default(),
            focus: prop::Focus::default(),
            crushed: vec![],
            broken: vec![],
            wrecks: vec![],
            trod: None,
            struck: None,
            reeling: false,
            bite: None,
            fall: None,
            held: false,
            yanked: None,
            clasp: Vec2::ZERO,
            facing: 1.,
            threw: false,
            cutting: 16,
            settled: false,
            tricked: false,
            linked: 0,
            halt: 0,
            trails: false,
            drag: 0,
            pace: 0.,
            skid: 0,
            dusk: 0.,
            dash: (0, 0),
            retreat: false,
            draws: [71, 72],
            rest: 0,
            wakes: vec![],
            idle: 0,
            landing: 0,
            grabbing: 0,
            recoil: 0,
            climb: 0,
            length: None,
            ember: None,
            wound: None,
            scar: None,
            wake: 0,
            ahead: false,
            gather: 0,
            falls: None,
            parry: parry::Parry::default(),
            tossed: 0,
            blow: cel::Blow::default(),
            righting: 0,
            soar: None,
            roped: false,
            flinch: ease::Flinch::default(),
            art,
            bits: Bits::default(),
            flung: vec![],
            stood: vec![],
            cut: Vec2::X,
            slams: false,
            lens: lens::Lens::new(s.hero.at),
            screen: std::cell::Cell::new(vec2(960., 540.)),
            mid: s.hero.at + BODY * 0.5,
            squash: 0.,
            lean: 0.,
            time: 0,
            cheer: 0,
            guards: vec![],
            crabs: vec![],
            wings: vec![],
            guard_art: guard::Art::new(&full),
            touch: false,
            sign: LINE,
            brow: LINE,
            aside: (0., 0.),
        }
    }
    /// 규칙이 간 틱마다 나는 적을 본다.
    pub fn watch(&mut self, foes: &[crate::enemy::Enemy]) {
        self.wings.truncate(foes.len());
        for (i, e) in foes.iter().enumerate() {
            match self.wings.get_mut(i) {
                Some(w) => w.tick(e),
                None => self.wings.push(crate::painted::flyer::Wing::new(e)),
            }
        }
    }
    pub fn reset(&mut self, s: &Stage) {
        self.wings.clear();
        self.props.clear();
        self.focus = prop::Focus::default();
        self.trod = None;
        self.crushed.clear();
        self.broken.clear();
        self.wrecks.clear();
        self.travel = 0.;
        self.legs = SwingLegs::default();
        self.footing = cel::Footing::default();
        self.cloth.drop();
        self.film = None;
        self.ease.reset();
        self.worn = None;
        self.aims = Default::default();
        self.cable = Default::default();
        self.wield = Default::default();
        (self.sway, self.sway_was) = (0., 0.);
        self.ready = READY;
        self.trace.2 = 0;
        self.refill = dial::Refill::default();
        (self.heft, self.heft_was) = (0., 0.);
        self.fall = None;
        self.held = false;
        self.yanked = None;
        self.clasp = Vec2::ZERO;
        self.threw = false;
        self.halt = 0;
        self.drag = 0;
        self.pace = 0.;
        self.skid = 0;
        self.dusk = 0.;
        self.dash = (0, 0);
        self.wakes.clear();
        self.idle = 0;
        self.time = 0;
        self.lean = 0.;
        self.squash = 0.;
        self.landing = 0;
        self.grabbing = 0;
        self.recoil = 0;
        self.ember = None;
        (self.ahead, self.gather) = (false, 0);
        (self.wound, self.scar, self.wake) = (None, None, 0);
        self.tossed = 0;
        self.righting = 0;
        self.line = line::Line::default();
        self.soar = None;
        self.bits.clear();
        self.impact = None;
        self.blaze = None;
        self.lens = lens::Lens::new(s.hero.at);
        self.cheer = 0;
        self.guards.clear();
        self.crabs.clear();
    }
    #[allow(clippy::too_many_arguments)]
    fn spray(
        &mut self,
        at: Vec2,
        n: usize,
        speed: f32,
        size: f32,
        color: Color,
        look: Look,
        life: f32,
    ) {
        self.bits.spray(at, n, speed, size, color, look, life);
    }
    #[allow(clippy::too_many_arguments)]
    fn jet(
        &mut self,
        at: Vec2,
        dir: Vec2,
        wide: f32,
        n: usize,
        speed: f32,
        size: f32,
        color: Color,
        look: Look,
        life: f32,
    ) {
        let kind = Spray {
            speed,
            size,
            color,
            look,
            life,
        };
        self.bits.jet(at, dir, wide, n, &kind);
    }
    /// `p`에 닿은 힘의 방향. 던져진 적이 왔으면 그 적이 날던 쪽, 아니면 벤 쪽이다.
    fn blow(&self, p: Vec2) -> Vec2 {
        self.flung
            .iter()
            .filter(|f| (f.0 - p).length() < 130.)
            .min_by(|a, b| (a.0 - p).length().total_cmp(&(b.0 - p).length()))
            .map(|f| f.1.normalize_or(Vec2::X))
            .unwrap_or_else(|| {
                if self.cutting < 16 {
                    self.cut
                } else {
                    (p - self.mid).normalize_or(Vec2::X)
                }
            })
    }
    fn ring(&mut self, at: Vec2, size: f32, color: Color, life: f32) {
        self.bits
            .add(Bit::new(at, Vec2::ZERO, life, size, color, Look::Ring));
    }
    fn jolt(&mut self, n: f32) {
        self.lens.shake(n);
    }
    /// 몸에서 `p` 쪽으로 화면을 민다.
    fn push(&mut self, p: Vec2, n: f32) {
        self.lens.push(p - self.mid, n);
    }
    pub fn feel(&mut self, e: Event) {
        let brick = color_u8!(186, 116, 84, 255);
        let stone = color_u8!(150, 170, 180, 255);
        match e {
            Event::Stick(p) => {
                self.spray(p, 7, 6., 9., HOT, Look::Spark, 14.);
                self.ring(p, 26., PALE, 12.);
                self.push(p, 2.5);
            }
            Event::Miss(p) => self.spray(p, 3, 2.5, 7., stone, Look::Dust, 14.),
            // 벽에서 바늘이 빠진 자리에 돌가루가 인다. 몸에는 먼지를 두지 않는다.
            Event::Release(_) => {
                if let Some(at) = self.line.bitten() {
                    let out = (self.mid - at).normalize_or(Vec2::Y);
                    self.jet(at, out, 0.8, 4, 2.6, 7., stone, Look::Dust, 18.);
                }
            }
            Event::Jump(p) => {
                self.squash = -0.22;
                self.bits.puff(p, 0., 6, 2.6, 8., stone);
            }
            Event::Land(p, v) => {
                self.landing = 9;
                self.trod = Some((p, v));
                self.squash = (v / 40.).min(0.34);
                let n = (v * 0.7) as usize;
                self.bits.puff(p, 0., n, 2.2 + v * 0.2, 7. + v * 0.3, stone);
                if v > 13. {
                    self.lens.push(Vec2::Y, 4.5);
                }
            }
            Event::Bump(p) => {
                // 부딪힌 벽이나 천장을 따라 양쪽으로 퍼진다.
                let d = p - self.mid;
                let along = if d.x.abs() > 8. { Vec2::Y } else { Vec2::X };
                for side in [-1., 1.] {
                    self.jet(
                        p,
                        along * side - d * 0.02,
                        0.35,
                        4,
                        4.,
                        8.,
                        stone,
                        Look::Dust,
                        18.,
                    );
                }
                self.push(p, 3.);
            }
            Event::Hit(p, hard) => {
                let cut = self.cut;
                let slam = hard && self.slams;
                // 키 큰 적을 내려쳐도 힘은 바닥에서 갈라진다. 별이 얼굴이나 투구를 지나지 않는다.
                let low = self.mid.y + BODY.y * 0.5 - 20.;
                let p = if slam { vec2(p.x, p.y.max(low)) } else { p };
                self.impact = Some(Star {
                    at: p,
                    turn: if slam {
                        vec2(cut.x, 0.).to_angle()
                    } else {
                        cut.to_angle()
                    },
                    n: if slam {
                        11
                    } else if hard {
                        9
                    } else {
                        6
                    },
                    slam,
                });
                if slam {
                    // 내려친 힘이 바닥에 부딪혀 양옆으로 길게 갈라진다.
                    // 몸 쪽은 바닥에 붙어 얼굴 밑으로 지나간다.
                    let ahead = vec2(cut.x.signum(), -0.2);
                    self.jet(p, ahead, 0.3, 13, 19., 17., HOT, Look::Spark, 17.);
                    let under = vec2(-ahead.x, 0.12);
                    self.jet(p, under, 0.1, 7, 16., 15., HOT, Look::Spark, 12.);
                    self.jet(p, -Vec2::Y, 0.7, 5, 11., 12., HOT, Look::Spark, 14.);
                } else {
                    let (n, v) = if hard { (15, 15.) } else { (8, 10.) };
                    self.jet(p, cut, 0.55, n, v, 13., HOT, Look::Spark, 16.);
                    self.jet(p, -cut, 0.9, n / 3, v * 0.5, 9., HOT, Look::Spark, 11.);
                }
                self.ring(p, if hard { 74. } else { 38. }, PALE, 12.);
                self.push(p, if hard { 9. } else { 5. });
            }
            Event::Feat(p, trick, clean) => self.trick(p, trick, clean),
            Event::Clang(p) => {
                // 검과 갑옷이 부딪힌 자리에서 위로 솟는다. 얼굴 앞을 지나지 않는다.
                let side = (p.x - self.mid.x).signum();
                let at = p + (p - self.mid) * 0.7;
                self.impact = Some(Star {
                    at,
                    turn: -PI * 0.5 + side * 0.5,
                    n: 5,
                    slam: false,
                });
                self.jet(
                    at,
                    vec2(side * 0.15, -1.),
                    0.6,
                    12,
                    12.,
                    13.,
                    PALE,
                    Look::Spark,
                    14.,
                );
                self.push(self.mid * 2. - p, 5.);
            }
            Event::Grab(p) => {
                self.grabbing = 12;
                self.ring(p, 44., PALE, 12.);
                self.squash = 0.14;
            }
            Event::Throw(p) => {
                self.push(p + vec2(self.facing, 0.), 3.);
            }
            Event::Hurt(p) => {
                self.recoil = 12;
                self.wound = Some(p);
            }
            Event::Slam(p) => {
                for side in [-1., 1.] {
                    self.jet(
                        p - vec2(0., 8.),
                        vec2(side, -0.45),
                        0.4,
                        8,
                        12.,
                        13.,
                        HOT,
                        Look::Spark,
                        18.,
                    );
                }
                self.bits.puff(p, 0., 16, 9., 15., stone);
                self.ring(p, 120., HOT, 16.);
                self.lens.push(Vec2::Y, 8.);
                self.jolt(0.35);
            }
            Event::Smash(p) => {
                let blow = self.blow(p);
                self.impact = Some(Star {
                    at: p,
                    turn: blow.to_angle(),
                    n: 9,
                    slam: false,
                });
                self.jet(p, blow, 0.6, 14, 17., 15., HOT, Look::Spark, 18.);
                self.jet(p, -blow, 0.8, 5, 8., 11., HOT, Look::Spark, 13.);
                self.ring(p, 90., PALE, 14.);
                self.push(p, 9.);
            }
            Event::Burst(p, big) => {
                let n = if big { 3 } else { 1 };
                let wood = color_u8!(226, 190, 146, 255);
                // 날아온 적은 온 쪽으로 튀어 나오고, 먼지는 부딪힌 면을 따라 퍼진다.
                let flung = self.flung.iter().any(|f| (f.0 - p).length() < 70.);
                let blow = self.blow(p);
                let (out, wide) = if flung {
                    (-blow - Vec2::Y * 0.5, 1.)
                } else {
                    (blow - Vec2::Y * 0.35, 0.9)
                };
                self.jet(p, out, wide, 6 * n, 12., 11., wood, Look::Chunk, 46.);
                self.jet(p, out, wide, 6 * n, 10., 9., BRASS, Look::Chunk, 50.);
                self.spray(p, 4 * n, 7., 9., wood, Look::Chunk, 46.);
                if flung {
                    // 먼지는 부딪힌 면을 알아야 깔 수 있다. 지도를 보는 `tick`에서 낸다.
                    self.crushed.push((p, blow, 4 * n));
                } else {
                    let near =
                        |f: &&Vec2| (f.x - p.x).abs() < 40. && (0. ..90.).contains(&(f.y - p.y));
                    let foot = self.stood.iter().find(near).copied();
                    if let Some(foot) = foot {
                        // 쓰러지는 몸이 보이게 먼지는 발밑에만 깔린다.
                        self.bits.puff(foot, 0., 8 * n, 5., 11., stone);
                    } else {
                        self.spray(p, 5, 5., 13., stone, Look::Dust, 22.);
                    }
                }
                self.ring(p, 80. * n as f32, PALE, 18.);
                self.push(p, 3.);
                self.jolt(if big { 0.7 } else { 0.2 });
            }
            Event::Brick(p) => {
                self.spray(p, 6, 6., 13., brick, Look::Chunk, 44.);
                self.spray(p, 2, 3., 22., brick, Look::Dust, 26.);
                self.lens.rumble(0.07);
            }
            Event::Crack(p) => {
                // 큰 덩어리로 갈라져 넘어간 다음에 부서진다. 처음에는 부스러기만 튄다.
                self.broken.push(Cell::at(p));
                self.spray(p, 3, 4., 6., PALE, Look::Chunk, 34.);
                self.spray(p, 1, 1.6, 15., stone, Look::Dust, 20.);
                self.jolt(0.16);
            }
            Event::Crash(p, k) => {
                for x in [-150., -75., 0., 75., 150.] {
                    let q = p + vec2(x, 0.);
                    self.spray(q, (9. * k) as usize, 8., 15., stone, Look::Chunk, 50.);
                    self.spray(q, (9. * k) as usize, 7., 30., stone, Look::Dust, 44.);
                }
                // 층마다는 작게, 마지막 한 번은 크게 떤다. 멀리서 무너지면 약하게만 전해진다.
                let near = (1. - ((p - self.mid).length() - 300.) / 800.).clamp(0.25, 1.);
                self.lens.rumble(if k < 1. { k * 0.6 } else { k } * near);
            }
            Event::Bell(p) => {
                self.struck = Some(p);
                self.jolt(0.3);
            }
            // 흩어졌던 실이 모여 몸이 된다. 조작은 첫 틱부터 된다.
            // 쓰러져 어두워진 세상이 다시 밝아지며 깨어난다.
            Event::Wake(_) => (self.wake, self.dusk) = (WAKE, 1.),
            Event::Win => self.cheer = 300,
            Event::Ready => self.ready = 0,
            Event::Shoot | Event::Slash | Event::Tell(_) | Event::Glint(_) | Event::Dread(_) => {}
        }
    }
    /// 규칙의 틱마다 한 번. 멈춘 동안에도 흔들림과 조각은 흐른다.
    pub fn tick(&mut self, s: &Stage) {
        self.time = self.time.wrapping_add(1);
        self.impact = self
            .impact
            .and_then(|i| (i.n > 1).then_some(Star { n: i.n - 1, ..i }));
        blaze::Blaze::step(&mut self.blaze, s);
        self.cheer = self.cheer.saturating_sub(1);
        self.squash *= 0.82;
        self.ready = (self.ready + 1).min(READY);
        self.refill.tick(s.focus.run, s.focus.left);
        self.trace = if s.sighted() {
            let aim = s.aim();
            (aim.mark, aim.at, LINGER)
        } else {
            (self.trace.0, self.trace.1, self.trace.2.saturating_sub(1))
        };
        self.grabbing = self.grabbing.saturating_sub(1);
        self.landing = if s.hero.ground {
            self.landing.saturating_sub(1)
        } else {
            0
        };
        self.recoil = self.recoil.saturating_sub(1);
        let h = &s.hero;
        // 날아가다 돌아서면 무기는 몸의 반대쪽에 온다.
        if self.wield.faces(h.face) {
            self.blow.behind ^= true;
            self.ease.reaches(self.wield.reaches());
        }
        self.wake = self.wake.saturating_sub(1);
        if h.swing == Some(0) {
            // 딴 몸짓으로 넘어갔던 베기는 되감지 않는다. 검이 이미 그 몸짓을 따라가 있다.
            self.linked = if self.settled || self.wield.trails() {
                0
            } else {
                self.cutting
            };
        }
        let (last, was) = (self.cutting, self.settled);
        self.cutting = h.swing.unwrap_or(16);
        let departs = h.swing.is_some_and(|age| self.departs(s, age));
        let lands = self.landing == 8 && h.swing.is_some_and(|age| self.lands_after(s, age));
        // 줄을 탄 공격의 몸짓이 다 보인 뒤에도 무거운 무기의 베기는 조금 남는다. 그 베기는
        // 땅에서 베는 그림이 아니다.
        let tricks = cel::feat(s).is_some();
        let outlasts = outlasts(self.tricked, tricks, h.swing);
        self.tricked = tricks;
        self.settled = settles(
            was.then_some(last),
            h.swing,
            departs || lands || outlasts || cel::spent(s),
        );
        // 달려 나간 몸이 다음 타를 이으면 검은 아직 뒤에 있다.
        if departs {
            self.cutting = FIRST - 1;
        }
        let departs = departs && !was && s.freeze == 0;
        let cuts = self.cuts(s).is_some();
        let still = h.ground && h.v.x.abs() <= 0.8 && h.swing.is_none();
        let away = !h.ground && h.v.x * h.face < 0. && h.down == 0;
        let hit = self.recoil == 11 && h.hurt > 0;
        if hit && s.freeze > 0 {
            self.lens.push(vec2(h.v.x.signum(), -0.3), 9.);
        }
        self.scar = self
            .scar
            .and_then(|(at, side, age)| (age < SCAR).then_some((at, side, age + 1)));
        if let Some(p) = self.wound.take() {
            // 맞은 쪽 몸 끝에서 터진다. 가운데는 비워 놀란 몸짓이 그대로 보인다.
            let side = -h.v.x.signum();
            let at = p + vec2(side * 30., 4.);
            self.jet(
                at,
                vec2(side, -0.35),
                1.1,
                12,
                10.,
                14.,
                THREAD,
                Look::Spark,
                20.,
            );
            self.jet(
                at,
                vec2(-side * 0.5, -1.),
                0.5,
                5,
                7.,
                11.,
                THREAD,
                Look::Spark,
                16.,
            );
            self.scar = Some((at, side, 0));
        }
        self.flinch
            .tick(if hit { 7 } else { 0 }, h.v.x.signum(), s.freeze > 0);
        self.righting = if h.ground || h.swing.is_some() {
            0
        } else if self.tossed > 0 && !away && !self.blow.shoved {
            if self.tossed < 6 {
                2
            } else {
                4
            }
        } else {
            self.righting - u8::from(self.righting > 0 && s.freeze == 0)
        };
        let struck = hit && h.down == 0 && self.tossed == 0;
        if struck {
            self.blow = cel::Blow {
                behind: self.wield.behind(),
                shoved: h.v.x * h.face > 0.,
            };
        }
        // 맞은 첫 틱에는 아직 땅에 있다. 화면이 멈춘 동안에도 날아가는 몸짓이다.
        let flies = away || self.blow.shoved && !h.ground && self.tossed < 6 && h.down == 0;
        if struck || self.tossed > 0 && (flies || s.freeze > 0) {
            self.tossed = self.tossed.saturating_add(u8::from(s.freeze == 0)).max(1);
        } else if self.tossed > 0 && h.ground {
            // 내려앉으며 한 번 더 휘청인다.
            if !self.blow.behind && !self.blow.shoved {
                self.recoil = if h.swing.is_none() { 8 } else { 0 };
                self.landing = 0;
            }
            self.tossed = 0;
        } else {
            self.tossed = 0;
        }
        // 들고 있던 적이 뿌리치고 나가면 그 힘에 휘청인다.
        if self.held && h.holding.is_none() && h.thrown == 0 && h.hurt == 0 && still {
            self.recoil = 11;
        }
        self.held = h.holding.is_some();
        // 던지고 나면 등의 검을 뽑아 앞으로 내린다.
        let threw = std::mem::replace(&mut self.threw, h.thrown > 0) && h.thrown == 0 && still;
        if h.ground {
            self.travel = (self.travel + (h.at.x - h.was.x).abs()) % (HAUL * 3.);
        }
        let pace = if h.ground { h.v.x * h.face } else { 0. };
        // 앞에 든 검은 달리는 다리와 함께 세 틱에 걸쳐 뒤로 넘긴다. 내려앉는 틱에는 먼저
        // 웅크려 받고, 곧바로 멈추는 몸이면 검을 앞에 둔 채 일어선다.
        let runs = pace > 0.8 && !cuts && h.holding.is_none();
        let runs = runs && matches!(s.rope, Rope::Idle);
        // 머리 위까지 벤 검은 앞을 지나 내려온다. 등 뒤로 한 장에 넘어가지 않는다.
        let high = self.wield.high();
        self.falls = cel::topples(self.landing, self.falls, self.wield.turn())
            .filter(|_| h.ground && (high || matches!(self.landing, 6 | 7)));
        let lands = runs && self.landing == 8 && (self.ahead || high);
        let stops = self.gather == LANDS && self.pace - pace > 0.4;
        // 웅크려 멈추던 몸이 다시 달리는 틱부터 앞의 검을 넘긴다.
        let rises = pace > self.pace || matches!(self.halt, 15 | 28 | 40..);
        self.gather = match self.gather {
            _ if !runs || stops || self.halt > 0 && !rises => 0,
            // 피하거나 쳐낸 몸짓이 끝난 뒤에 검을 넘긴다.
            _ if self.parry.cell().is_some() || self.slides(s).is_some() => 0,
            _ if lands => LANDS + u8::from(high),
            0 => self.wield.tuck(),
            // 머리 위에서 내려오는 검이 한 틱 더 지나는 동안 기다린다.
            n if self.falls == Some(290) => n,
            n => n.saturating_sub(u8::from(s.freeze == 0)),
        };
        // 내려앉는 발이 곧바로 딛는 발이 된다.
        if self.gather == LANDS - 1 || departs {
            self.travel = PUSH;
        } else if h.ground && self.landing == 8 {
            self.travel = 0.;
        } else if self.pace <= 0.8 && pace > 0.8 {
            // 줄을 던진 몸은 뻗은 손과 앞의 검을 그대로 두고 끌려간다.
            self.travel = if matches!(s.rope, Rope::Idle) {
                PUSH
            } else if self.wield.trails() {
                TRAILING
            } else {
                AIMED
            };
        }
        // 빠르게 달리다 스틱을 놓으면 뒤꿈치를 박고 서서, 웅크렸다 일어선다.
        let blocked = |x: f32| {
            let toe = h.at + vec2(BODY.x * 0.5 + h.face * x, BODY.y - 4.);
            s.map.get(Cell::at(toe)).blocks()
        };
        self.drag = self.wield.drag(self.drag, s);
        if s.freeze == 0 {
            let flies = matches!(s.rope, Rope::Fly { .. }) && self.wield.trails();
            self.trails = h.ground && (flies || matches!(s.rope, Rope::Yank { .. }));
        }
        let brakes = self.pace > 3. && self.pace - pace > 0.4;
        self.halt = if rises || !h.ground || cuts {
            0
        } else if stops && self.falls.is_none() {
            31
        } else if self.halt == 0 && brakes && !self.wield.behind() {
            // 검이 아직 앞에 있으면 뒤로 보냈다 되가져오지 않는다.
            cel::GENTLE
        } else if let Some(halt) = cel::halts_ahead(self.halt, self.wield.levels()) {
            halt
        } else if (stops || self.halt > 0) && self.falls == Some(290) {
            // 검이 내려오는 동안 이미 웅크렸으니 다시 깊이 웅크리지 않는다.
            33
        } else if self.halt > 0 || brakes {
            // 바로 앞이 벽이면 발을 뻗지 않고 웅크렸다 일어선다.
            (self.halt + 1).max(if blocked(20.) { 9 } else { 0 })
        } else if threw {
            16
        } else {
            0
        };
        self.pace = pace;
        self.idle =
            if h.ground && h.v.x.abs() <= 0.8 && !cuts && h.holding.is_none() && !s.hanging() {
                (self.idle + 1) % BREATH
            } else {
                0
            };
        // 줄을 감는 동안 다리를 접었다 차며 한 손씩 올라간다.
        let len = match s.rope {
            Rope::Stuck { len, .. } => Some(len),
            _ => None,
        };
        let shorter = s.hanging() && len.zip(self.length).is_some_and(|(a, b)| a < b);
        self.climb = if shorter { self.climb + 1 } else { 0 };
        self.length = len;
        let kick = (self.climb as f32 * TAU / 24.).sin();
        let cut = h.swing.filter(|age| *age >= h.windup());
        self.ember = match (cut, self.ember) {
            (Some(age), _) if !h.ground => {
                let k = (age - h.windup()) as f32 / (T.active + 4) as f32;
                (k < 1.).then(|| {
                    let glow = match Trail::of(s) {
                        Some(t) => Glow::Path(t, h.at + vec2(BODY.x * 0.5, BODY.y)),
                        None => {
                            let mid = h.at + BODY * 0.5 + vec2(self.heft, 0.);
                            Glow::Ring(self.crescent(s, mid, age, (k, 1.)))
                        }
                    };
                    (glow, 0)
                })
            }
            // 땅에 닿아 맞는 네모가 바뀌어도, 돌던 빛은 그 자리에서 잦아든다.
            // 베다가 줄을 던져도 마찬가지다.
            (_, Some((ring, age)))
                if (h.ground || !matches!(s.rope, Rope::Idle)) && age < EMBER =>
            {
                Some((ring, age + 1))
            }
            _ => None,
        };
        if s.freeze == 0 && h.ground && h.swing_dir.y > 0. && cut == Some(h.windup()) {
            let at = h.at + vec2(BODY.x * 0.5 + h.face * 40., BODY.y);
            if s.map.get(Cell::at(at + vec2(0., 4.))) != Tile::Air {
                self.spray(at, 7, 5., 8., BRASS, Look::Spark, 14.);
                let stone = color_u8!(150, 170, 180, 200);
                self.bits.puff(at, 0., 4, 3., 9., stone);
            }
        }
        self.legs.step(s.hanging(), h.v.x * h.face + kick * 11.);
        // 겨누는 자세에서 바로 던진 틱.
        let threw_hook = self.aims.on() && matches!(s.rope, Rope::Fly { .. });
        if threw_hook && !h.ground && self.footing.free() {
            self.footing.readied(self.aims.high(), h.face);
        }
        self.footing.step(s);
        if self.dash.1 > 0 {
            self.footing.drops();
        }
        self.sway_was = self.sway;
        self.heft_was = self.heft;
        self.heft = heft(s, self.heft);
        self.sway = cel::sway(s, &self.footing, self.sway, kick);
        let roped = cel::hangs(s, &self.footing);
        self.footing.duck(s, self.sway);
        self.soar = if roped || h.ground || cuts || h.hurt > 40 || h.holding.is_some() {
            None
        } else if self.roped && h.v.length() > T.rush {
            Some(cel::Soar::new(h.v, h.face))
        } else {
            // 뻗은 머리와 팔이 벽 속에 들어가기 전에 몸을 접는다.
            let ahead = h.at + vec2(h.face * 14. + h.v.x * 2., 0.);
            let open = s.map.free(ahead, BODY);
            self.soar
                .filter(|_| open)
                .and_then(|f| f.step(h.v, h.face, s.freeze > 0))
        };
        self.roped = roped;
        // 벽에 박힌 바늘은 몸을 따라 천천히 기울되, 끝은 늘 벽 속을 향한다.
        let slack = self.point(s, 1.).3;
        self.cable.step(s, slack);
        let live = self.point(s, 1.).2;
        let bite = match s.rope {
            Rope::Stuck { at, foe: None, .. } => Some(at),
            _ => None,
        };
        let inward = match (bite, self.bite) {
            (Some(_), Some(old)) => old,
            (Some(at), None) => [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .into_iter()
                .filter(|d| s.map.get(Cell::at(at + *d * 6.)) != Tile::Air)
                .sum::<Vec2>()
                .try_normalize()
                .unwrap_or(Vec2::from_angle(live)),
            (None, _) => Vec2::from_angle(live),
        };
        let lean = |turn: f32| (turn - inward.to_angle() + PI).rem_euclid(TAU) - PI;
        let goal = lean(live).clamp(-1.15, 1.15);
        // 줄이 짧아도 한 틱에 20도 넘게 돌지 않는다.
        self.needle = if !self.reeling {
            inward.to_angle() + goal
        } else {
            let gap = (inward.to_angle() + goal - self.needle + PI).rem_euclid(TAU) - PI;
            let share = if bite.is_some() { 0.3 } else { 1. };
            self.needle + (gap * share).clamp(-0.34, 0.34)
        };
        self.reeling = !matches!(s.rope, Rope::Idle);
        let (hand, tip, _, slack) = self.point(s, 1.);
        self.line.tick(
            &s.rope,
            (hand, tip, self.needle, slack),
            h.at,
            h.down > 0 || h.holding.is_some(),
            s.freeze > 0,
        );
        self.bite = bite.map(|_| inward);
        if (1..14).contains(&h.down) && self.time.is_multiple_of(2) {
            if let Some(f) = &self.fall {
                let at = f.at + vec2(BODY.x * 0.5 - f.face * 6., BODY.y - 8.);
                let at = at + vec2(self.bits.rnd(-38., 38.), self.bits.rnd(-8., 4.));
                let v = vec2(self.bits.rnd(-0.6, 0.6), -self.bits.rnd(1., 2.6));
                self.bits.add(Bit::new(at, v, 26., 9., THREAD, Look::Spark));
            }
        }
        // 물러난 몸은 미끄러진 채 그대로 일어선다.
        let slides = self.slides(s).is_some();
        self.skid = match cel::skid(s) {
            _ if slides => 0,
            Some(_) => 3,
            None => self.skid.saturating_sub(1),
        };
        let heel = match self.halt {
            _ if self.drag > 4 => Some(32.),
            1..=6 => Some(20.),
            _ => (cel::skid(s) == Some(172) && !slides).then_some(-20.),
        };
        if let Some(x) = heel.filter(|x| s.freeze == 0 && !blocked(*x)) {
            let at = h.at + vec2(BODY.x * 0.5 + h.face * x, BODY.y);
            let dust = color_u8!(150, 176, 190, 150);
            self.bits.puff(at, 0., 2, 2.4, 8., dust);
        }
        self.dusk = (self.dusk + if h.down > 0 { 0.07 } else { -0.05 }).clamp(0., 1.);
        let lay = self.fall.is_some();
        if cel::Fall::step(&mut self.fall, s) {
            if let Some(at) = self
                .fall
                .as_ref()
                .map(|f| f.at + vec2(BODY.x * 0.5, BODY.y))
            {
                let stone = color_u8!(150, 170, 180, 255);
                self.bits.puff(at, 0., 9, 5., 12., stone);
                self.jolt(0.25);
            }
        }
        self.lean += ((h.v.x * 0.018).clamp(-0.3, 0.3) - self.lean) * 0.25;
        if lay && self.fall.is_none() {
            self.cloth.drop();
        }
        let free = h.holding.is_none() && !cuts && h.thrown == 0 && h.down == 0;
        let hurt = h.hurt > 40 || self.recoil > 0 || self.tossed > 0;
        let hung = cel::dangles(s, &self.footing).then_some(self.sway);
        self.aims.step(s, free && !hurt && self.dash.1 == 0, hung);
        let loose = matches!(s.rope, Rope::Idle) && !cel::hangs(s, &self.footing);
        let busy = hurt || !loose || h.holding.is_some() || h.thrown > 0 || h.down > 0;
        self.parry
            .step(s, self.slides(s), h.v.x * h.face > 0.8, busy);
        let (mut goal, mut cell) = cel::wielded(s, &self.bare(s, 1.));
        // 달리다 고리를 들거나 던져도 딛던 발이 그대로 이어진다. 두 걸음은 길이가 다르다.
        let takes = self.aims.on() || !matches!(s.rope, Rope::Idle);
        if takes && self.wield.ran() && matches!(cell, Some(101..=116)) {
            self.travel = self.travel.rem_euclid(STRIDE) / STRIDE * HAUL;
            (goal, cell) = cel::wielded(s, &self.bare(s, 1.));
        }
        if let wield::Way::Stride(c) = self.wield.step(
            &s.rope,
            self.aims.fresh() || self.aims.on() && self.footing.lifts(),
            cell.filter(|_| free && !hurt),
            cell.map_or(0., |c| goal - cel::blade(c)),
        ) {
            self.travel = HAUL * ((c - 101) as f32 * 2. + 0.5) / 32.;
        }
        self.crosses(s, hurt);
        let body = cel::Body::of(s, &self.bare(s, 1.));
        if self.fall.is_some() {
            self.ease.reset();
        } else {
            self.ease
                .step(&body, cel::aloft(s, &self.footing), s.freeze > 0);
        }
        self.ahead = body.ahead;
        self.bridge(s);
        let pose = self.stance(s, 1.);
        let (turn, cell) = cel::wielded(s, &pose);
        self.wield
            .keep(turn, matches!(cell, Some(8..=23)), pose.face);
        self.footing.grasped(s, self.sway);
        let glove = cel::lead(s, &pose).0;
        self.aims.keep(glove.map(|p| p - h.at));
        self.clasp *= 0.6;
        if let (Some(at), Some(_)) = (self.yanked, h.holding) {
            self.clasp = (at - cel::grasp(s, &pose)).clamp_length_max(70.) * 0.7;
        }
        self.yanked = match s.rope {
            Rope::Yank { foe, .. } if h.holding.is_none() => Some(s.foes[foe].mid()),
            _ => None,
        };
        let (neck, lean) = cel::collar(s, &pose);
        match self.film.and_then(|old| old.scarf) {
            Some(scarf) => self.cloth.wear(scarf),
            None => self.cloth.tick(&cloth::Pull {
                neck,
                face: pose.face,
                lean,
                map: &s.map,
                still: s.freeze > 0,
                back: self.retreat && self.dash.1 > 0,
            }),
        }
        let speed = h.v.length();
        self.mid = h.at + BODY * 0.5;
        let windy = s
            .map
            .wind
            .is_some_and(|(l, r, _)| (l..r).contains(&self.mid.x));
        let size = self.screen.get() / self.lens.zoom;
        let edges = self.edges(s, size, h.at.y);
        let below = landing(s);
        let aim = s.aim();
        self.lens.tick(
            &lens::Subject {
                at: h.at,
                v: h.v,
                ground: h.ground,
                loose: s.hanging() || windy,
                below,
                mark: (aim.at.y, aim.mark != Mark::Empty),
                aiming: s.focus.aiming(),
                brow: self.brow,
            },
            edges,
            size.y,
            T.rush,
        );
        self.brow += (self.sign - self.brow) * 0.12;
        self.step_aside(s);
        // 던지는 틱에는 적이 떠난 자리에서 뒤로 바람이 인다.
        for f in &s.foes {
            let known = |p: &(Vec2, Vec2)| (p.0 - f.mid()).length() < 60.;
            if f.mood == Mood::Flung && !self.flung.iter().any(known) {
                self.jet(f.mid(), -f.v, 0.4, 6, 8., 15., PALE, Look::Spark, 11.);
            }
        }
        self.stood.clear();
        let stood = s.foes.iter().filter(|f| f.ground && f.alive());
        self.stood
            .extend(stood.map(|f| f.at + f.size() * vec2(0.5, 1.)));
        self.flung.clear();
        let flown = s.foes.iter().filter(|f| f.mood == Mood::Flung);
        self.flung.extend(flown.map(|f| (f.mid(), f.v)));
        if h.swing.is_some() {
            self.slams = h.ground && h.swing_dir.y == 0. && h.chain == 3;
            self.cut = match (h.swing_dir.y, h.ground, h.tier()) {
                (y, ..) if y != 0. => vec2(h.face * 0.25, y),
                (_, true, 2) => vec2(h.face * 0.6, -0.8),
                (_, true, 3) => vec2(h.face * 0.8, 0.55),
                (_, true, _) => vec2(h.face, 0.),
                _ => match h.flurry {
                    1 => vec2(h.face, 0.),
                    2 => vec2(h.face * 0.35, -0.95),
                    _ => vec2(h.face, 0.35),
                },
            };
        }
        if let Some(at) = self.struck.take() {
            // 몸에서 먼 쪽으로 밀린다.
            let side = if at.x < self.mid.x { -1. } else { 1. };
            if let Some(i) = s.bells.iter().position(|b| b.at == at) {
                self.props.ring(i, side);
                // 울림은 규칙의 자리가 아니라 보이는 종에서 퍼진다.
                let mid = Self::peg(s, &s.bells[i]).0 + vec2(0., kit::BODY);
                for i in 0..3 {
                    self.ring(mid, 110. + 90. * i as f32, HOT, 26. + 12. * i as f32);
                }
                self.spray(mid, 22, 9., 14., HOT, Look::Spark, 34.);
            }
        }
        if let Some((at, v)) = self.trod.take() {
            if s.map.get(Cell::at(at + vec2(0., 4.))) == Tile::Plank {
                self.props.press(at, v);
            }
        }
        self.props.tick();
        self.topple(s);
        self.smash(s);
        let (kind, spot) = match aim.mark {
            Mark::Wall => (0, aim.at),
            Mark::Crack => (1, aim.at),
            Mark::Empty => (2, aim.at),
            Mark::Bell(i) => (3 + i as u32, aim.at),
            Mark::Crab(i) | Mark::Guard(i) => (100 + i as u32, s.foes[i].mid()),
        };
        self.focus.tick(kind, spot);
        self.grit(s);
        self.bits.tick(&s.map);
        self.crabs.resize_with(s.foes.len(), Default::default);
        let grasp = cel::grasp(s, &pose) + self.clasp;
        let turned = self.facing * h.face < 0.;
        self.facing = h.face;
        for (i, f) in s.foes.iter().enumerate() {
            if f.kind == Kind::Crab && s.hero.holding == Some(i) {
                self.crabs[i].hold(f, grasp, turned);
                continue;
            }
            if f.kind != Kind::Crab || matches!(f.mood, Mood::Dead | Mood::Held) {
                self.crabs[i] = crab::Crab::default();
                continue;
            }
            self.crabs[i].tick(f, s.hero.chest());
            let away = (f.mid().x - h.chest().x).signum();
            self.crabs[i].flinch.tick(f.flash, away, s.freeze > 0);
            if self.crabs[i].thud {
                let foot = f.at + f.size() * vec2(0.5, 1.);
                let dust = color_u8!(150, 176, 190, 170);
                self.bits.puff(foot, 0., 7, 4., 9., dust);
            }
        }
        self.guards.resize_with(s.foes.len(), Default::default);
        for (i, f) in s.foes.iter().enumerate() {
            if f.kind != Kind::Guard || f.mood == Mood::Dead && f.age as f32 > guard::GONE {
                self.guards[i] = guard::Guard::default();
                continue;
            }
            // 추를 드는 자리 위의 가장 낮은 천장.
            let c = Cell::at(f.mid());
            let roof = (0..8)
                .find(|k| (-1..=1).any(|x| s.map.get(Cell(c.0 + x, c.1 - k)).blocks()))
                .map_or(f32::MIN, |k| (c.1 - k + 1) as f32 * TILE);
            if f.mood == Mood::Dead && f.age <= 1 {
                let foot = f.at + vec2(f.size().x * 0.5, f.size().y);
                let tile = |x: f32, y: f32| s.map.get(Cell::at(foot + vec2(x, y)));
                let floor = |x: f32| {
                    let under = tile(x, 4.);
                    under.blocks() || under == Tile::Plank
                };
                let wall = |x: f32| [-10., -40.].iter().any(|y| tile(x, *y).blocks());
                self.guards[i].topple(f.face, |x| floor(x) && !wall(x), |x| !floor(x) && !wall(x));
            }
            self.guards[i].tick(f, roof);
            let away = (f.mid().x - h.chest().x).signum();
            self.guards[i].flinch.tick(f.flash, away, s.freeze > 0);
            if let Some(at) = self.guards[i].thud {
                let dust = color_u8!(150, 176, 190, 120);
                self.bits.puff(at, 0., 3, 2.2, 7., dust);
            }
        }
        if speed > T.rush && self.time.is_multiple_of(2) {
            let at = h.at + BODY * vec2(0.5, self.bits.rnd(0.1, 0.9));
            self.bits.add(Bit::new(
                at,
                h.v * 0.12,
                13.,
                speed * 2.6,
                fade(PALE, 0.42),
                Look::Spark,
            ));
        }
        if let Some((l, r, top)) = s.map.wind {
            if self.time.is_multiple_of(3) {
                let at = vec2(self.bits.rnd(l, r), self.bits.rnd(top, top + 200.));
                let v = vec2(0., -self.bits.rnd(5., 9.));
                self.bits.add(Bit::new(
                    at,
                    v,
                    40.,
                    46.,
                    color_u8!(190, 240, 236, 120),
                    Look::Spark,
                ));
            }
        }
    }
    /// 걸려서 뜯기는 금 간 기둥의 한 칸.
    fn crumble(&self, s: &Stage, c: Cell) -> Option<prop::Crumble> {
        let Rope::Stuck {
            at,
            crack: true,
            age,
            ..
        } = s.rope
        else {
            return None;
        };
        let far = (at - c.mid()).length();
        let k = f32::from(age) / f32::from(T.strain);
        let seed = (c.0 * 7 + c.1 * 3) as f32;
        (far < 260.).then(|| prop::Crumble::at(far, k, self.time as f32, seed))
    }
    /// 던진 적이 부딪힌 바닥, 벽, 천장을 따라 먼지가 양쪽으로 깔린다.
    fn smash(&mut self, s: &Stage) {
        let stone = color_u8!(150, 170, 180, 255);
        for (p, blow, n) in std::mem::take(&mut self.crushed) {
            // 가까운 면 가운데 날던 쪽을 마주 보는 것.
            let face = [Vec2::Y, -Vec2::Y, Vec2::X, -Vec2::X]
                .into_iter()
                .filter_map(|d| Some((d, s.map.ray(p, d, 46.)?.0)))
                .min_by(|a, b| {
                    let far = |(d, q): &(Vec2, Vec2)| (*q - p).length() - 24. * d.dot(blow);
                    far(a).total_cmp(&far(b))
                });
            match face {
                Some((Vec2::Y, q)) => {
                    self.bits.puff(q, blow.x * 0.4, 5 * n, 11., 11., stone);
                }
                Some((d, q)) => {
                    for side in [-1., 1.] {
                        let along = d.perp() * side - d * 0.12;
                        let from = q - d * 9. + d.perp() * side * 6.;
                        let n = n * 2;
                        self.jet(from, along, 0.25, n, 10., 11., stone, Look::Dust, 24.);
                    }
                }
                None => {
                    for side in [-1., 1.] {
                        let along = blow.perp() * side - blow * 0.25;
                        self.jet(p, along, 0.5, n, 7., 18., stone, Look::Dust, 28.);
                    }
                }
            }
        }
    }
    /// 무너진 칸을 세로로 이어 금의 왼쪽과 오른쪽 덩어리로 나누고, 넘어간 것은 부순다.
    fn topple(&mut self, s: &Stage) {
        let mut cells = std::mem::take(&mut self.broken);
        cells.sort_by_key(|c| (c.0, c.1));
        for run in cells.chunk_by(|a, b| a.0 == b.0 && a.1 + 1 == b.1) {
            let mid = run[run.len() / 2].mid();
            let side = if self.mid.x < mid.x { -1. } else { 1. };
            // 당기던 쪽 반이 먼저 통째로, 반대쪽은 둘로 나뉘어 뒤따른다.
            let near = side < 0.;
            let half = run.len().div_ceil(2);
            self.wrecks
                .push(prop::Wreck::new(run.to_vec(), near, side, 12.));
            for (part, life) in [(&run[..half], 14.), (&run[half..], 10.)] {
                if !part.is_empty() {
                    let w = prop::Wreck::new(part.to_vec(), !near, side, life);
                    self.wrecks.push(w);
                }
            }
        }
        let mut wrecks = std::mem::take(&mut self.wrecks);
        wrecks.retain_mut(|w| {
            let whole = w.tick(&s.map);
            if !whole {
                for c in &w.cells {
                    let p = w.place(c.mid(), 1.);
                    let v = w.speed();
                    let n = v.length();
                    let dust = color_u8!(150, 170, 180, 255);
                    self.jet(p, v, 0.9, 1, n + 1., 19., PALE, Look::Chunk, 56.);
                    self.jet(p, v, 1.4, 2, n + 3., 12., PALE, Look::Chunk, 50.);
                    self.jet(p, v, 2.2, 3, n + 4., 6., PALE, Look::Chunk, 42.);
                    self.spray(p, 1, 2., 18., dust, Look::Dust, 22.);
                }
            }
            whole
        });
        self.wrecks = wrecks;
    }
    /// 금을 따라 갈라진 덩어리.
    fn wreck(&self, w: &prop::Wreck, alpha: f32) {
        let (art, k) = self.sheet();
        let page = vec2(art.width(), art.height());
        for c in &w.cells {
            let home = vec2(c.0 as f32, c.1 as f32) * TILE;
            let kind = (c.0 + c.1).rem_euclid(2) as usize;
            let part = vec2(sheet::PILLAR.x + kind as f32 * 96., sheet::PILLAR.y);
            let spot = |x: f32, y: f32| {
                let at = w.place(home + vec2(x, y), alpha);
                let uv = (part + vec2(x, y) * DENSE) * k / page;
                Vertex::new(at.x, at.y, 0., uv.x, uv.y, WHITE)
            };
            let edge = if w.left { 0.6 } else { TILE - 0.6 };
            let mut mesh = Mesh {
                vertices: vec![],
                indices: vec![],
                texture: Some(art.clone()),
            };
            for (i, (x, y)) in CRACKS[kind].iter().enumerate() {
                mesh.vertices.extend([spot(edge, *y), spot(*x, *y)]);
                if i > 0 {
                    let n = i as u16 * 2;
                    mesh.indices.extend([n - 2, n - 1, n, n - 1, n + 1, n]);
                }
            }
            draw_mesh(&mesh);
            for l in CRACKS[kind].windows(2) {
                let [a, b] = [l[0], l[1]].map(|p| w.place(home + vec2(p.0, p.1), alpha));
                draw_line(a.x, a.y, b.x, b.y, 2.4, INK);
            }
        }
    }
    /// 뜯기는 기둥에서 가루와 돌 부스러기가 떨어진다.
    fn grit(&mut self, s: &Stage) {
        let Rope::Stuck {
            at, crack: true, ..
        } = s.rope
        else {
            return;
        };
        for c in super::map::Map::cover(at - Vec2::splat(200.), Vec2::splat(400.)) {
            if s.map.get(c) != Tile::Crack {
                continue;
            }
            let open = self.crumble(s, c).map_or(0., |k| k.open);
            if self.bits.rnd(0., 1.) > open * 0.3 {
                continue;
            }
            let side = if self.bits.rnd(0., 1.) < 0.5 { -1. } else { 1. };
            let p = c.mid() + vec2(side * TILE * 0.52, self.bits.rnd(-16., 16.));
            let v = vec2(side * self.bits.rnd(0.4, 1.6), self.bits.rnd(-1., 0.5));
            let size = self.bits.rnd(4., 5. + 5. * open);
            self.bits.add(Bit::new(p, v, 40., size, PALE, Look::Chunk));
        }
    }
    /// 지금 화면에 맞는 그림과 그 배율.
    fn sheet(&self) -> (&Texture2D, f32) {
        let dense = screen_height() * screen_dpi_scale() / 540.;
        if dense > 1.5 {
            (&self.art[0], 1.)
        } else {
            (&self.art[1], 0.5)
        }
    }
    fn part(&self, p: Part, at: Vec2, turn: f32, flip: bool, scale: Vec2, tint: Color) {
        let size = vec2(p.w, p.h) / DENSE * scale;
        let mut pivot = vec2(p.px, p.py) / DENSE * scale;
        if flip {
            pivot.x = size.x - pivot.x;
        }
        let (art, k) = self.sheet();
        draw_texture_ex(
            art,
            at.x - pivot.x,
            at.y - pivot.y,
            tint,
            DrawTextureParams {
                dest_size: Some(size),
                source: Some(Rect::new(p.x * k, p.y * k, p.w * k, p.h * k)),
                rotation: turn,
                flip_x: flip,
                pivot: Some(at),
                ..Default::default()
            },
        );
    }
    /// 칸 하나. 무늬가 네 칸마다 이어진다.
    fn cell(&self, p: Part, c: Cell, at: Vec2, tint: Color) {
        let u = c.0.rem_euclid(4) as f32 * 96.;
        let v = c.1.rem_euclid(4) as f32 * 96.;
        let (art, k) = self.sheet();
        draw_texture_ex(
            art,
            at.x,
            at.y,
            tint,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(TILE + 0.3)),
                source: Some(Rect::new(
                    (p.x + u + 0.5) * k,
                    (p.y + v + 0.5) * k,
                    95. * k,
                    95. * k,
                )),
                ..Default::default()
            },
        );
    }
    fn cap(&self, p: Part, c: Cell, at: Vec2, tint: Color) {
        let u = c.0.rem_euclid(4) as f32 * 96.;
        let (art, k) = self.sheet();
        draw_texture_ex(
            art,
            at.x - 0.2,
            at.y - 4.,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(TILE + 0.5, p.h / DENSE)),
                source: Some(Rect::new((p.x + u) * k, p.y * k, 96. * k, p.h * k)),
                ..Default::default()
            },
        );
    }
    /// 화면 가운데가 갈 수 있는 끝. 터치에서는 아래 버튼만큼 더 내려다본다.
    fn edges(&self, s: &Stage, size: Vec2, hero: f32) -> (Vec2, Vec2) {
        let world = s.map.size();
        let low = if self.touch { 110. } else { 24. };
        let half = size * 0.5;
        // 오른쪽 끝에서는 주인공이 버튼 밑에 들어가지 않게 바깥 벽까지 비춘다.
        let side = if self.touch { 230. } else { 0. };
        // 하늘로 솟구치면 주인공이 화면 위로 나가지 않을 만큼만 따라 올라간다.
        let top = half.y + (hero - 130.).min(-30.);
        let far = vec2(world.x + side, world.y + low) - half;
        let near = vec2(half.x, top);
        (near, far.max(near))
    }
    pub fn street(&self, s: &Stage, alpha: f32) {
        self.tiles(s, Cell(0, 12), Cell(23, 12), alpha);
        for w in &self.wrecks {
            self.wreck(w, 1.);
        }
        for q in s.slabs.iter().filter(|q| q.falling) {
            self.slab(q.at, q.size);
        }
        for (i, b) in s.bells.iter().enumerate() {
            self.bell(s, i, b, 1.);
        }
    }
    /// 방 위쪽을 가로지르는 줄.
    pub fn cable(&self, s: &Stage, alpha: f32) {
        let size = s.map.size();
        for y in 0..(size.y / TILE) as i32 {
            if let Some(high) = cable::strung(s, Cell(0, y)) {
                self.cable.draw(high, size.x, alpha);
            }
        }
    }
    pub fn shake(&self, alpha: f32) -> Vec2 {
        self.lens.jolt(self.time as f32, alpha)
    }
    pub fn city_foe(&self, s: &Stage, i: usize, alpha: f32) {
        if let Some(f) = s.foes.get(i) {
            self.foe(f, i, alpha);
        }
    }
    pub fn imprint(&self, s: &Stage) -> Imprint {
        let mut body = Imprint::new(s, &self.stance(s, 1.));
        body.scarf = Some(self.cloth.worn());
        body
    }
    /// 적을 쫓아가 베는 그림자. 옅은 빛을 등지고 서서 어두운 몸이 또렷하고, 검의 빛은 나와 색이 다르다.
    pub fn shade(&self, s: &crate::shade::Shade, alpha: f32) {
        if let Some((from, to)) = s.leap {
            let c = Color { a: 0.55, ..DUSK };
            draw_triangle(from, to + vec2(0., -13.), to + vec2(0., 13.), c);
        }
        for &(p, was) in &s.ghosts {
            let p = p.between(was, alpha);
            let Some(frame) = p.frame else { continue };
            let mid = vec2(p.body.mid(), p.body.y + p.body.h * 0.5 - 6.);
            for i in 0..7 {
                let r = 46. - i as f32 * 5.;
                draw_circle(mid.x, mid.y, r, Color { a: 0.075, ..DUSK });
            }
            let (foot, light) = frame.light();
            let light = light.map(|l| Trail { dusk: true, ..l });
            if let Some(l) = light {
                l.draw(foot, false, None);
            }
            self.cel.print(frame, Color::new(0.5, 0.34, 0.86, 0.96));
            if let Some(l) = light {
                l.draw(foot, true, None);
            }
        }
    }
    pub fn ghost(&self, old: crate::echo::Pose, replay: bool) {
        if let Some(frame) = old.frame {
            self.cel.print(
                frame,
                Color::new(0.67, 0.48, 1., if replay { 0.68 } else { 0.32 }),
            );
        }
        crate::art::afterimage(old, replay);
    }
    /// 첫 화면에 세우는 몸과 줄. 조준점과 싸움의 표시는 없다.
    pub fn figure(&self, s: &Stage, alpha: f32) {
        self.rope(s, alpha);
        self.hero(s, alpha);
    }
    /// 앞으로 피하며 쳐냈다.
    pub fn deflect(&mut self) {
        self.parry.catch();
    }
    /// 방의 규칙이 센 피하기. `left`는 남은 틱, `safe`는 맞지 않는 동안인가다.
    /// `back`이면 보는 쪽은 그대로 두고 뒤로 간다.
    /// `wary`는 앞에서 공격이 곧 닿는가다.
    pub fn dodge(&mut self, s: &Stage, left: u8, safe: bool, back: bool, wary: bool) {
        self.wakes.retain_mut(|w| {
            w.1 += 1;
            w.1 < SHADE
        });
        let (age, before) = self.dash;
        let fresh = left > before;
        self.dash = match left {
            _ if fresh => (1, left),
            0 if before == 0 && !(self.retreat && self.rest < 5 && age > 0) => (0, 0),
            _ => (age.saturating_add(1), left),
        };
        self.rest = if left == 0 && before == 0 {
            self.rest.saturating_add(1)
        } else {
            0
        };
        if fresh {
            self.footing.drops();
            self.retreat = back;
            self.wield.faces(s.hero.face);
            let turn = self.wield.turn();
            let ahead = parry::ahead(turn);
            self.draws = match turn {
                t if back => cel::draws_back(t),
                t => cel::draws_in(t),
            };
            self.parry.slide(wary && !back, ahead);
        }
        if fresh && s.hero.ground {
            // 나가는 쪽의 반대로 먼지를 찬다.
            let kick = if back { s.hero.face } else { -s.hero.face };
            let heel = s.hero.at + vec2(BODY.x * 0.5 + 14. * kick, BODY.y);
            let stone = color_u8!(150, 170, 180, 255);
            self.bits.puff(heel, kick, 7, 4., 10., stone);
        }
        if safe && left > 0 && left % 2 == 1 {
            self.wakes.push((Imprint::new(s, &self.stance(s, 1.)), 0));
        }
    }
    /// 되짚어 가는 동안 입을 지난 모습을 고른다. 닿기 앞 세 틱은 지금 보는 쪽으로 선 몸이다.
    pub fn recall(&mut self, s: &Stage, back: Option<&crate::echo::Rewind>) {
        let old = back.and_then(|b| b.poses[b.index()].frame);
        let near = back.is_some_and(upright);
        if near && self.film.is_some_and(|f| f.stood().1 != s.hero.face) {
            self.ease.spin();
            self.cloth.settle();
        }
        self.film = old.filter(|_| !near);
    }
    /// 되짚어 가는 몸. 갈 자리까지 자취를 잇고, 지나온 자리에 옅은 몸을 남긴다.
    pub fn rewind(&self, s: &Stage, back: &crate::echo::Rewind) {
        let lilac = |a: f32| Color::new(0.72, 0.56, 1., a);
        let at = back.index();
        let mid = |i: usize| {
            let b = back.poses[i].body;
            vec2(b.mid(), b.y + b.h * 0.5)
        };
        for i in 0..at {
            let (a, b) = (mid(i), mid(i + 1));
            draw_line(a.x, a.y, b.x, b.y, 3., lilac(0.55));
        }
        if self.film.is_some() {
            self.ghost(back.poses[0], false);
        }
        for step in (1..=5).rev() {
            let old = at + step * 5;
            if let Some(frame) = back.poses.get(old).and_then(|p| p.frame) {
                self.cel.print(frame, lilac(0.6 - 0.1 * step as f32));
            }
        }
        if let Some(old) = self.film {
            let tint = Color::new(0.88, 0.8, 1., 1.);
            self.cloth.draw(old.stood().0, self.cloth.neck(), 1., tint);
            self.cel.print(old, tint);
        } else {
            self.hero(s, 1.);
        }
        // 시계 반대로 도는 바늘 셋이 몸으로 모인다.
        let (c, k) = (mid(at), back.progress());
        let r = 52. - 18. * k;
        for arm in 0..3 {
            let turn = -k * 7. + arm as f32 * std::f32::consts::TAU / 3.;
            for i in 0..7 {
                let a = c + Vec2::from_angle(turn + i as f32 * 0.16) * r;
                let b = c + Vec2::from_angle(turn + (i + 1) as f32 * 0.16) * r;
                draw_line(a.x, a.y, b.x, b.y, 3., lilac(0.25 + 0.1 * i as f32));
            }
        }
    }
    /// 돌아온 뒤 맞지 않는 동안 몸을 두른 고리. 남은 만큼만 남는다.
    pub fn guard(&self, body: crate::collision::Aabb, left: f32) {
        let c = vec2(body.mid(), body.y + body.h * 0.5);
        for i in 0..(24. * left).ceil() as usize {
            let turn =
                |i: usize| i as f32 * std::f32::consts::TAU / 24. - std::f32::consts::FRAC_PI_2;
            let a = c + Vec2::from_angle(turn(i)) * 36.;
            let b = c + Vec2::from_angle(turn(i + 1)) * 36.;
            draw_line(a.x, a.y, b.x, b.y, 3., Color::new(0.8, 0.66, 1., 0.9));
        }
    }
    /// `view`는 화면에 보이는 자리의 왼쪽 위와 크기.
    pub fn actor(&self, s: &Stage, alpha: f32, view: (Vec2, Vec2)) {
        // 갓 남긴 모습은 이번 틱의 자리다. 느려진 동안 틱 사이의 몸보다 앞서 보이지 않게 한 틱 뒤부터 그린다.
        for (shape, age) in self.wakes.iter().filter(|w| w.1 > 0) {
            let k = 1. - (*age as f32 + alpha) / SHADE as f32;
            self.cel
                .print(*shape, Color::new(0.75, 0.93, 1., 0.55 * k.max(0.)));
        }
        self.sight(s, alpha, view);
        // 줄이 발아래로 뻗으면 몸 앞을 지난다. 뒤에 그리면 등이나 발에서 솟은 듯 보인다.
        let over = cel::crosses(s, &self.footing);
        if !over {
            self.rope(s, alpha);
        }
        let held = self.held(s, alpha);
        match &held {
            Some(h) if h.stowed => self.hook(h),
            Some(h) if h.coil => self.coil(h),
            _ => {}
        }
        self.hero(s, alpha);
        if over {
            self.rope(s, alpha);
        }
        if let Some(h) = held.filter(|h| !h.stowed) {
            self.hook(&h);
        }
        self.glint(s, alpha);
        if let Some(i) = s.hero.holding {
            let k = s.foes[i].age as f32 / super::BREAK_FREE as f32;
            let at = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, -41.);
            let color = if k >= 0.7 { THREAD } else { BRASS };
            draw_rectangle(at.x - 24., at.y - 2., 48., 7., INK);
            draw_rectangle(at.x - 22., at.y, 44. * (1. - k).max(0.), 3., color);
            if k >= 0.7 {
                for side in [-1., 1.] {
                    let x = at.x + side * (27. + 3. * (k * 65.).sin());
                    draw_line(x, at.y + 24., x + side * 7., at.y + 15., 3., HOT);
                }
            }
        }
        self.bits.draw(&s.map, alpha);
        if let Some(b) = &self.blaze {
            b.over();
        }
        if let Some(scar) = self.scar {
            Self::scar(scar, alpha);
        }
        if let Some(Star { at, turn, n, slam }) = self.impact {
            // 벤 쪽으로 길고 옆으로 짧은 별. 내려친 별은 바닥을 따라 양쪽으로 길다.
            let length = 14. + n as f32 * 7.;
            let arms = if slam {
                [1.6, 0.45, 0.4, 0.95, 0.55, 0.55]
            } else {
                [1.35, 0.5, 0.42, 0.75, 0.42, 0.5]
            };
            for (i, far) in arms.into_iter().enumerate() {
                let dir = Vec2::from_angle(turn + i as f32 * TAU / 6.);
                let cross = dir.perp() * n as f32 * 0.9;
                // 뾰족한 끝이 돌 속으로 들어가지 않는다.
                let clear = |k: &f32| !s.map.get(Cell::at(at + dir * length * *k)).blocks();
                let far = [far, far * 0.7, far * 0.45].into_iter().find(clear);
                let tip = at + dir * length * far.unwrap_or(0.3);
                draw_triangle(at - cross, at + cross, tip, HOT);
            }
            draw_circle(at.x, at.y, n as f32 * 1.5, WHITE);
        }
    }
    fn tiles(&self, s: &Stage, a: Cell, b: Cell, alpha: f32) {
        let m = &s.map;
        let mut grass = air::Grass::default();
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                let c = Cell(x, y);
                let still = vec2(x as f32, y as f32) * TILE;
                let at = still + self.tremor(s, c);
                let t = m.get(c);
                if at != still && matches!(t, Tile::Stone | Tile::Brick) {
                    // 떨리는 칸 사이로 하늘이 비치지 않게 제자리에도 한 장 깐다.
                    let p = if t == Tile::Brick {
                        sheet::BRICK
                    } else {
                        sheet::STONE
                    };
                    self.cell(p, c, still, color_u8!(150, 160, 170, 255));
                }
                let near = |dx: i32, dy: i32| m.get(Cell(x + dx, y + dy));
                match t {
                    Tile::Air => {}
                    Tile::Plank => {
                        let mut p = sheet::PLANK;
                        p.x += x.rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        if !self.props.bent() {
                            self.part(p, at, 0., false, vec2(1., 1.), WHITE);
                            continue;
                        }
                        // 밟힌 자리가 휜다. 네 쪽으로 나눠 조금씩 내려 그린다.
                        p.w = 24.;
                        for i in 0..4 {
                            let q = at + vec2(i as f32 * 10., 0.);
                            let sag = self.props.sag(q + vec2(5., 0.), alpha);
                            self.part(p, q + vec2(0., sag), 0., false, Vec2::ONE, WHITE);
                            p.x += 24.;
                        }
                    }
                    Tile::Crack => {
                        let mut p = sheet::PILLAR;
                        p.x += (x + y).rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        // 걸려서 뜯기는 동안 바늘이 박힌 곳부터 떨고 금이 벌어진다.
                        let k = self.crumble(s, c);
                        let off = k.as_ref().map_or(Vec2::ZERO, |k| k.off);
                        self.part(p, at + off, 0., false, Vec2::ONE, WHITE);
                        if let Some(k) = k.filter(|k| k.open > 0.) {
                            split(at + off, c, k.open);
                        }
                    }
                    Tile::Slab => {
                        self.cell(sheet::STONE, c, at, color_u8!(255, 244, 214, 255));
                    }
                    Tile::Stone => {
                        let (off, tone) = self.worn(s, c);
                        self.cell(sheet::STONE, c, at + off, tone);
                    }
                    Tile::Brick => self.cell(sheet::BRICK, c, at, color_u8!(214, 206, 206, 255)),
                }
                if !t.blocks() {
                    continue;
                }
                // 드러난 모서리만 어둡게 두르고, 윗면에는 밝은 돌을 얹는다.
                let open = |t: Tile| !t.blocks();
                let e = 3.;
                if open(near(-1, 0)) && x > 0 {
                    draw_rectangle(at.x - 1., at.y, e, TILE, INK);
                }
                if open(near(1, 0)) && x < m.w - 1 {
                    draw_rectangle(at.x + TILE - e + 1., at.y, e, TILE, INK);
                }
                if open(near(0, 1)) {
                    draw_rectangle(at.x, at.y + TILE - 11., TILE, 11., fade(INK, 0.42));
                    draw_rectangle(at.x, at.y + TILE - e, TILE, e, INK);
                }
                if open(near(0, -1)) {
                    let cap = if t == Tile::Brick {
                        sheet::CAP_BRICK
                    } else {
                        sheet::CAP_STONE
                    };
                    // 땅 밑의 윗면은 풀이 없고 차갑다. 그래도 벽보다는 훨씬 밝아 딛는 자리가 보인다.
                    let low = city::buried(s, c);
                    let tint = if low {
                        color_u8!(176, 196, 226, 255)
                    } else {
                        WHITE
                    };
                    self.cap(cap, c, at, tint);
                    if air::LIVELY && t == Tile::Stone && !low {
                        grass.add(c, self.time as f32 + alpha);
                    }
                }
                if t == Tile::Slab {
                    draw_circle(at.x + 20., at.y + 20., 6., INK);
                    draw_circle(at.x + 20., at.y + 20., 4.4, BRASS);
                }
            }
        }
        grass.draw();
    }
    fn slab(&self, at: Vec2, size: Vec2) {
        for y in 0..(size.y / TILE) as i32 {
            for x in 0..(size.x / TILE) as i32 {
                let p = at + vec2(x as f32, y as f32) * TILE;
                self.cell(sheet::STONE, Cell(x, y), p, color_u8!(255, 244, 214, 255));
                draw_circle(p.x + 20., p.y + 20., 6., INK);
                draw_circle(p.x + 20., p.y + 20., 4.4, BRASS);
            }
        }
        draw_rectangle_lines(at.x, at.y, size.x, size.y, 6., INK);
        for i in 0..6 {
            let x = at.x + size.x * (i as f32 + 0.5) / 6.;
            draw_line(x, at.y - 12., x, at.y - 70., 3., fade(PALE, 0.4));
        }
    }
    /// 종의 고리가 놓이는 자리와, 줄이 매인 천장. 위가 하늘이면 발밑에 세운 종틀의 바닥이다.
    fn peg(s: &Stage, b: &super::Bell) -> (Vec2, Result<Vec2, f32>) {
        let top = b.at - vec2(0., 24.);
        if let Some((up, _)) = s.map.ray(top, vec2(0., -1.), 360.) {
            return (top, Ok(vec2(top.x, up.y)));
        }
        let foot = s.map.ray(b.at, vec2(0., 1.), 200.);
        let foot = foot.map_or(b.at.y + 20., |r| r.0.y);
        (vec2(top.x, foot - kit::FRAME.drop()), Err(foot))
    }
    fn bell(&self, s: &Stage, i: usize, b: &super::Bell, alpha: f32) {
        let turn = self.props.turn(i, alpha);
        let (top, hung) = Self::peg(s, b);
        let time = self.time as f32 + alpha;
        if !b.rung {
            kit::call(top, time);
        }
        let Ok(hook) = hung else {
            kit::FRAME.draw(top, 0., Vec2::ONE, WHITE);
            kit::bell(top, turn, b.rung, time);
            return;
        };
        // 줄도 함께 기운다. 긴 줄에서도 종이 제자리에서 멀리 벗어나지는 않는다.
        let long = top.y - hook.y;
        let lean = (turn * 0.45).clamp(-12. / long.max(12.), 12. / long.max(12.));
        let top = hook + Vec2::from_angle(lean).rotate(vec2(0., long));
        // 바닥에 닿는 종은 테두리와 추가 돌에 묻히지 않을 만큼 들린다.
        let (sin, cos) = (turn.sin().abs(), turn.cos());
        let deep = (kit::BELL.drop() * cos).max(52. * cos + 29. * sin);
        let lift = s
            .map
            .ray(b.at, vec2(0., 1.), 90.)
            .map_or(0., |r| (top.y + deep - r.0.y).max(0.));
        let top = top - vec2(0., lift);
        // 줄은 고리의 윗변을 감아 묶인다.
        let up = Vec2::from_angle(turn).rotate(vec2(0., -kit::LOOP));
        let tie = top + up * 0.6;
        let wood = color_u8!(186, 142, 74, 255);
        for (w, c) in [(7., INK), (3., wood)] {
            draw_line(hook.x, hook.y, tie.x, tie.y, w, c);
        }
        kit::bell(top, turn, b.rung, time);
        let knot = top + up * 1.45;
        for (w, c) in [(8., INK), (4.6, wood)] {
            draw_line(knot.x, knot.y, tie.x, tie.y, w, c);
        }
    }
    fn foe(&self, f: &Foe, i: usize, alpha: f32) {
        let falling = f.kind == Kind::Guard && f.age as f32 <= guard::GONE;
        if f.mood == Mood::Held || f.mood == Mood::Dead && !falling {
            return;
        }
        let size = f.size();
        let at = mix(f.was, f.at, alpha);
        let foot = at + vec2(size.x * 0.5, size.y);
        let right = f.face > 0.;
        let tint = if f.flash > 0 {
            color_u8!(255, 150, 120, 255)
        } else {
            WHITE
        };
        let age = f.age as f32;
        match f.kind {
            Kind::Crab => {
                if let Some(crab) = self.crabs.get(i) {
                    crab.draw(&self.clamp, alpha, tint);
                }
                if f.mood == Mood::Stunned {
                    self.stars(foot - vec2(0., 52.));
                }
                if f.mood == Mood::Tell {
                    self.alarm(foot - vec2(0., 66.), age, f.tell() as f32);
                }
            }
            Kind::Guard => {
                let tell = f.tell() as f32;
                let p = foot;
                if let Some(guard) = self.guards.get(i) {
                    let (art, k) = self.sheet();
                    guard.draw(art, &self.guard_art, k == 1., alpha, tint);
                }
                // 찍는 공격은 느낌표 대신 가위표가 뜬다(cue.rs).
                if f.mood == Mood::Tell && f.way != Way::Drop {
                    self.alarm(p + vec2(f.face * 40., -158.), age, tell);
                }
                if f.mood == Mood::Tell && f.way == Way::Smash {
                    // 바닥을 타고 닿을 자리.
                    let x = if right {
                        at.x + size.x * 0.6
                    } else {
                        at.x + size.x * 0.4 - 150.
                    };
                    let k = (age / tell).min(1.);
                    draw_rectangle(x, foot.y - 7., 150., 7., Color::new(1., 0.9, 0.7, 0.35));
                    let w = 150. * k;
                    draw_rectangle(
                        if right { x } else { x + 150. - w },
                        foot.y - 7.,
                        w,
                        7.,
                        HOT,
                    );
                }
                if f.mood == Mood::Stunned {
                    let top = self.guards.get(i).map(|g| g.crown(alpha));
                    self.stars(top.unwrap_or(p - vec2(0., 158.)));
                }
                if f.hp < f.full() && f.alive() {
                    let w = 84.;
                    let q = foot - vec2(w * 0.5, 178.);
                    draw_rectangle(q.x - 2., q.y - 2., w + 4., 11., INK);
                    draw_rectangle(q.x, q.y, w * f.hp as f32 / f.full() as f32, 7., HOT);
                }
            }
        }
    }
    /// 그림자는 몸이 아니라 바닥에 붙는다. 높이 뜰수록 작고 옅다.
    fn shadow(&self, s: &Stage, foot: Vec2, ground: bool, r: f32) {
        let c = Cell::at(foot + vec2(0., 1.));
        let floor = |y: &i32| {
            let at = Cell(c.0, *y);
            let t = s.map.get(at);
            // 지나가는 널빤지는 발이 그 위에 있을 때만 그림자를 받는다. 가로줄은 받지 못한다.
            let board = t == Tile::Plank && cable::strung(s, at).is_none();
            t.blocks() || board && *y as f32 * TILE >= foot.y - 3.
        };
        let tile = (c.1..c.1 + 6).find(floor).map(|y| y as f32 * TILE);
        // 탐험의 발판은 칸에 맞지 않아 지도에 없다.
        let over =
            |b: &crate::collision::Aabb| b.y >= foot.y - 3. && (b.x..b.right()).contains(&foot.x);
        let ledge = s.ledge.filter(over).map(|b| b.y);
        let y = match tile.into_iter().chain(ledge).reduce(f32::min) {
            _ if ground => foot.y,
            Some(y) => y.max(foot.y),
            None => return,
        };
        let k = 1. - (y - foot.y) / 240.;
        if k > 0. {
            draw_ellipse(
                foot.x,
                y,
                r * k,
                4.5 * k,
                0.,
                Color::new(0., 0., 0., 0.36 * k),
            );
        }
    }
    /// 적이 곧 친다는 표시. 톡 튀어나와 커지다가, 치기 직전에는 빠르게 떨며 번쩍인다.
    /// 보이는 틱은 규칙의 알림과 처음부터 끝까지 같다.
    fn alarm(&self, at: Vec2, age: f32, tell: f32) {
        let k = age / tell;
        let last = (1. - (tell - age) / 9.).max(0.);
        let pop = match age as u8 {
            0 => 0.65,
            1 => 1.15,
            2 => 1.4,
            3 => 1.2,
            4 => 1.05,
            _ => 1. + 0.25 * k + 0.22 * last * (age * 1.6).sin().abs(),
        };
        let s = pop;
        let at = at - vec2(0., 5. * last);
        // 흰빛은 쳐낼 때를 알리는 별(cue.rs)만 쓴다. 느낌표는 커지고 떨기만 한다.
        let hot = HOT;
        draw_triangle(
            at + vec2(-9., -17.) * s,
            at + vec2(9., -17.) * s,
            at + vec2(0., 7.) * s,
            INK,
        );
        draw_triangle(
            at + vec2(-5.5, -15.) * s,
            at + vec2(5.5, -15.) * s,
            at + vec2(0., 2.) * s,
            hot,
        );
        draw_circle(at.x, at.y + 13. * s, 5. * s, INK);
        draw_circle(at.x, at.y + 13. * s, 3. * s, hot);
    }
    fn stars(&self, at: Vec2) {
        for i in 0..3 {
            let a = self.time as f32 * 0.11 + i as f32 * TAU / 3.;
            let p = at + vec2(a.cos() * 28., a.sin() * 7.);
            draw_poly(p.x, p.y, 4, 8., 0., INK);
            draw_poly(p.x, p.y, 4, 5.5, 0., HOT);
        }
    }
    /// 갈고리를 누르는 동안 무엇이 걸리는지 보인다. 모양이 저마다 다르다.
    pub fn sight(&self, s: &Stage, alpha: f32, (left, size): (Vec2, Vec2)) {
        self.refilled(s, alpha);
        if !s.sighted() {
            self.linger(s, alpha);
            return;
        }
        let aim = s.aim();
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 26.);
        // 길과 자리는 몸이 그려지는 곳에서 다시 잰다. 그러지 않으면 느려진 동안 틱마다 끊겨 뛴다.
        let near = s.aim_at(from);
        let same = std::mem::discriminant(&near.mark) == std::mem::discriminant(&aim.mark);
        let way = if same { near } else { aim };
        let to = match aim.mark {
            Mark::Crab(i) | Mark::Guard(i) => self.drawn(s, i, alpha),
            // 벽의 고리는 화면 끝에서 잘리지 않게 조금 안에 둔다.
            _ => {
                let edge = Vec2::splat(18.).min(size * 0.5);
                let shown = way.at.clamp(left + edge, left + size - edge);
                if (shown - way.at).length() < edge.x {
                    shown
                } else {
                    way.at
                }
            }
        };
        let d = to - from;
        let far = d.length().max(1.);
        let n = d / far;
        // A short gold notch shows manual aim when assistance bends the dotted line.
        let (intent, _) = s.heading();
        if intent.dot(way.shot.v.normalize_or(n)) < 0.99 {
            let u = vec2(-intent.y, intent.x);
            let tip = from + intent * 49.;
            for side in [-1., 1.] {
                let end = tip - intent * 8. + u * side * 5.;
                draw_line(tip.x, tip.y, end.x, end.y, 5., INK);
                draw_line(tip.x, tip.y, end.x, end.y, 2., BRASS);
            }
        }
        // 갈고리가 실제로 날아갈 휜 길을 점으로 긋는다.
        let mut next = 44. + (self.time % 24) as f32;
        // 줄처럼 점도 내밀 손의 높이에서 시작한다.
        let rise = if s.hanging() {
            Vec2::ZERO
        } else {
            let hand = vec2(0., BODY.y - 26.) + cel::REACH * vec2(s.hero.face, 1.);
            lift(s, &way, hand)
        };
        let (mut gone, mut last) = (0., way.shot.at(0.) + rise);
        let steps = (way.time * 8.).ceil();
        for i in 1..=steps as u32 {
            let k = i as f32 / steps;
            // 적이 틱 사이를 움직인 만큼도 길에 나눠 얹는다.
            let p = way.shot.at(way.time * k)
                + (to - way.shot.at(way.time)) * k * k
                + rise * ebb(&way, way.time * k);
            gone += (p - last).length();
            last = p;
            if gone >= next && (to - p).length() > 16. {
                // 흰 구름과 어두운 밤 어디서나 보이게 어두운 테를 두른다.
                draw_circle(p.x, p.y, 3.8, fade(INK, 0.88));
                draw_circle(p.x, p.y, 2., PALE);
                next += 24.;
            }
        }
        if let Mark::Crab(_) | Mark::Guard(_) = aim.mark {
            // 끌려오는 쪽을 화살표로: 작은 적은 나에게, 큰 적은 내가 간다.
            if s.hero.holding.is_none() {
                let k = if matches!(aim.mark, Mark::Crab(_)) {
                    -1.
                } else {
                    1.
                };
                let c = from + n * (far * 0.5 + self.beat() * 10. * k);
                let side = vec2(-n.y, n.x) * 9.;
                rimmed(c + n * 8. * k, c - n * 5. * k + side, HOT, 1.);
                rimmed(c + n * 8. * k, c - n * 5. * k - side, HOT, 1.);
            }
        }
        // 누른 순간과 새로 겨눈 자리에서 표시가 짧게 조여든다.
        let wide = self.focus.wide(alpha) + self.nip(alpha);
        self.sign(s, aim.mark, to, wide, 1.);
        let open = s.focus.shown();
        if open > 0. {
            let r = match aim.mark {
                Mark::Wall | Mark::Empty => 31.,
                Mark::Crack => 46.,
                Mark::Crab(i) | Mark::Guard(i) => s.foes[i].size().max_element() * 0.72 + 24.,
                Mark::Bell(_) => 60.,
            };
            // 화면 밖을 겨눠도 고리는 보이는 데에 남는다.
            // 위쪽에는 안내 글과 버튼이 있어 그 밑에 둔다.
            let edge = Vec2::splat(r + 8.).min(size * 0.5);
            let top = vec2(0., self.sign - 1.).min(size * 0.5 - edge);
            let mut at = to.clamp(left + edge + top, left + size - edge);
            if aim.mark == Mark::Empty {
                // 걸린 자리의 고리는 표시에서 떼지 않고, 빈 곳의 고리만 버튼을 비켜 내려온다.
                let ui = left - vec2(0., (540. - size.y) * 0.5);
                at = ui + crate::interface::below_corner(at - ui, r + 6., size.x);
            }
            dial::draw(at, r, s.focus.share(alpha), open);
        }
    }
    /// 적이 그려지는 자리의 한가운데. 막 맞은 적은 규칙의 자리를 둔 채 그림만 밀린다.
    fn drawn(&self, s: &Stage, i: usize, alpha: f32) -> Vec2 {
        let f = &s.foes[i];
        let shoved = match f.kind {
            Kind::Crab if f.wings => None,
            Kind::Crab => self.crabs.get(i).map(|c| c.shoved(alpha)),
            Kind::Guard => self.guards.get(i).map(|g| g.shoved(alpha)),
        };
        mix(f.was, f.at, alpha) + f.size() * 0.5 + shoved.unwrap_or_default()
    }
    /// 땅에 내려서지 않고 이어 걸어 집중이 더 차면, 줄을 쥔 손끝에서 고리가 한 번 차오른다.
    fn refilled(&self, s: &Stage, alpha: f32) {
        if let Some((share, open)) = self.refill.now(alpha).filter(|_| !s.focus.aiming()) {
            dial::draw(self.point(s, alpha).0, 19., share, open);
        }
    }
    /// 걸릴 자리의 표시. `a`는 짙기.
    fn sign(&self, s: &Stage, mark: Mark, to: Vec2, wide: f32, a: f32) {
        let beat = self.beat();
        let both = |p: Vec2, q: Vec2| rimmed(p, q, HOT, a);
        match mark {
            Mark::Wall => {
                draw_circle_lines(to.x, to.y, 11. + wide, 7., fade(INK, a));
                draw_circle_lines(to.x, to.y, 10. + wide, 3., fade(PALE, a));
                draw_circle(to.x, to.y, 3., fade(PALE, a));
            }
            Mark::Crack => {
                // 뜯어진다: 톱니 고리.
                for i in 0..8 {
                    let t = i as f32 * TAU / 8.;
                    let (u, v) = (Vec2::from_angle(t), Vec2::from_angle(t + TAU / 16.));
                    let (r, k) = (17. + 4. * beat + wide, 27. + 5. * beat + wide);
                    both(to + u * r, to + v * k);
                    both(to + v * k, to + Vec2::from_angle(t + TAU / 8.) * r);
                }
            }
            Mark::Crab(i) | Mark::Guard(i) => {
                let half = s.foes[i].size() * 0.5 + Vec2::splat(11. + 4. * beat + wide);
                for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let c = to + half * vec2(x, y);
                    both(c, c - vec2(x * 15., 0.));
                    both(c, c - vec2(0., y * 15.));
                }
            }
            Mark::Bell(i) => {
                // 종틀에 건 종은 규칙의 자리보다 높이 걸린다. 표시는 보이는 종을 두른다.
                let c = Self::peg(s, &s.bells[i]).0 + vec2(0., kit::BODY);
                draw_circle_lines(c.x, c.y, 40. + 5. * beat + wide, 4., fade(HOT, a));
            }
            Mark::Empty => {
                // 빈손이 될 길의 끝. 밝은 하늘에서도 보이게 어두운 테를 두른다.
                for (w, c) in [(8., INK), (3.6, PALE)] {
                    for k in [-1., 1.] {
                        let v = vec2(9.5, 9.5 * k) * (1. + wide * 0.06);
                        let (p, q) = (to - v, to + v);
                        draw_line(p.x, p.y, q.x, q.y, w, fade(c, a));
                    }
                }
            }
        }
    }
    /// 메뉴를 열면 틱이 멈춘다. 옅어지던 표시가 그 뒤에 남지 않게 지운다.
    pub fn unsight(&mut self) {
        self.trace.2 = 0;
    }
    /// 떼거나 거둔 뒤 표시가 뚝 끊기지 않고 옅어진다. 길과 화살표는 날아가는 바늘이 이어받는다.
    fn linger(&self, s: &Stage, alpha: f32) {
        let (mark, at, left) = self.trace;
        // 걸린 적은 곧바로 끌려오거나 쓰러진다. 그 뒤를 표시가 따라다니지 않는다.
        let foe = |i: usize| s.foes.get(i).is_some_and(Foe::alive);
        let to = match mark {
            Mark::Crab(i) | Mark::Guard(i) => foe(i).then(|| self.drawn(s, i, alpha)),
            _ => Some(at),
        };
        let pulled = matches!(s.rope, Rope::Yank { .. });
        if let Some(to) = to.filter(|_| left > 0 && !pulled && s.hero.down == 0) {
            let a = (f32::from(left) - alpha) / f32::from(LINGER);
            self.sign(s, mark, to, 0., a.clamp(0., 1.));
        }
    }
    fn beat(&self) -> f32 {
        0.5 + 0.5 * (self.time as f32 * 0.16).sin()
    }
    /// 갈고리를 누른 순간 조준점이 벌어졌다 조여든다. 쏘는 것은 뗄 때라, 눌린 것을 먼저 알린다.
    fn nip(&self, alpha: f32) -> f32 {
        let left = 1. - self.answered(alpha);
        13. * left * left
    }
    /// 누른 대답이 지나간 몫. 다 지났으면 1.
    fn answered(&self, alpha: f32) -> f32 {
        if self.ready < READY {
            ((f32::from(self.ready) - 1. + alpha) / f32::from(READY)).clamp(0., 1.)
        } else {
            1.
        }
    }
    /// 겨누는 동안 손에 든 고리.
    fn held(&self, s: &Stage, alpha: f32) -> Option<ready::Held> {
        let (spot, belt) = cel::lead(s, &self.stance(s, alpha));
        self.aims.held(spot, belt, alpha)
    }
    /// 손과 허리 사이에 늘어진 줄. 몸 뒤에 그린다.
    fn coil(&self, h: &ready::Held) {
        let low = mix(h.hand, h.belt, 0.45) + vec2(0., h.sag * 2.);
        let at = |k: f32| mix(mix(h.hand, low, k), mix(low, h.belt, k), k);
        for (w, c) in [(6.5, INK), (3.4, THREAD)] {
            for i in 0..10 {
                let (a, b) = (at(i as f32 / 10.), at((i + 1) as f32 / 10.));
                draw_line(a.x, a.y, b.x, b.y, w, c);
            }
        }
    }
    /// 손에 든 바늘. 몸 앞에 그린다.
    fn hook(&self, h: &ready::Held) {
        self.part(
            sheet::NEEDLE,
            h.tip,
            h.turn,
            false,
            Vec2::splat(1.1 * h.size),
            WHITE,
        );
    }
    /// 누른 순간 손끝에서 바늘이 번쩍인다. 던질 것을 든 손에는 두지 않는다.
    fn glint(&self, s: &Stage, alpha: f32) {
        let k = self.answered(alpha);
        if k >= 1. || s.hero.holding.is_some() || s.hero.swing.is_some() || s.hero.hurt > 0 {
            return;
        }
        let hand = if matches!(s.rope, Rope::Idle) {
            // 줄이 없으면 앞으로 내밀 손의 자리다.
            let at = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, BODY.y);
            at + cel::REACH * vec2(s.hero.face, 1.)
        } else {
            self.point(s, alpha).0
        };
        let dir = (s.aim_at(s.hero.chest()).at - s.hero.chest()).normalize_or(Vec2::X);
        let at = hand + dir * (10. + 14. * k);
        let long = 21. * (1. - k) * (0.4 + k).min(1.);
        for (u, n) in [(dir, 1.), (dir.perp(), 0.45)] {
            let v = u * long * n;
            draw_line(at.x - v.x, at.y - v.y, at.x + v.x, at.y + v.y, 5., INK);
        }
        for (u, n) in [(dir, 1.), (dir.perp(), 0.45)] {
            let v = u * long * n;
            draw_line(at.x - v.x, at.y - v.y, at.x + v.x, at.y + v.y, 2.4, WHITE);
        }
    }
    /// 줄의 두 끝과 바늘의 각도, 늘어진 길이.
    fn point(&self, s: &Stage, alpha: f32) -> (Vec2, Vec2, f32, f32) {
        let mut hand = cel::hand(s, &self.footing, self.lean(alpha));
        if cel::aloft(s, &self.footing) {
            hand = self.ease.carry(hand, alpha);
        }
        let grip = vec2(0., BODY.y) + hand;
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 0.) + grip;
        let (tip, slack) = match s.rope {
            Rope::Idle => return (from, from, self.needle, 0.),
            Rope::Fly { tip, aim, age } => {
                let tip =
                    tip + lift(s, &aim, from - at_chest(s, alpha)) * ebb(&aim, f32::from(age));
                // 규칙의 바늘은 가슴에서 나간다. 첫 틱에 아직 손보다 뒤에 있으면 손끝에 던진 쪽으로 놓는다.
                let d = aim.shot.v.normalize_or_zero();
                let at = mix(s.hero.was, s.hero.at, alpha);
                let tip = match self.aims.loosed() {
                    // 매달린 채 던지면 바늘은 줄을 쥔 손이 아니라 내밀던 손에서 떠난다.
                    Some(hand) => at + hand + d * 34.,
                    None if (tip - from).dot(d) < 34. => from + d * 34.,
                    None => tip,
                };
                (tip, 0.)
            }
            Rope::Back { tip } => (tip, 0.),
            Rope::Yank { foe, .. } => {
                let f = &s.foes[foe];
                (mix(f.was, f.at, alpha) + f.size() * 0.5, 0.)
            }
            Rope::Stuck { at, len, foe, .. } => {
                let at = foe.map_or(at, |i| {
                    let f = &s.foes[i];
                    mix(f.was, f.at, alpha) + f.size() * 0.5
                });
                // 널빤지는 칸의 위쪽에만 그려져 있다. 바늘은 허공이 아니라 나무에 박힌다.
                let over = Cell::at(at - vec2(0., 1.));
                let cable = foe.is_none().then(|| cable::caught(s, at)).flatten();
                let at = if let Some(at) = cable {
                    at + vec2(0., self.cable.sag(at.x, alpha))
                } else if foe.is_none() && s.map.get(over) == Tile::Plank {
                    vec2(at.x, at.y.min(over.1 as f32 * TILE + 8.))
                } else {
                    at
                };
                // 줄 길이는 손이 아니라 가슴에서 잰 규칙의 값이다.
                let chest = mix(s.hero.was, s.hero.at, alpha) + s.hero.chest() - s.hero.at;
                (at, (len - (at - chest).length()).max(0.))
            }
        };
        // 날아가는 바늘은 제가 가는 쪽을 본다.
        let d = match &s.rope {
            Rope::Fly { aim, age, .. } if *age > 0 => aim.shot.speed(f32::from(*age)),
            _ => tip - from,
        };
        let turn = if d.length() < 8. {
            self.needle
        } else {
            d.y.atan2(d.x)
        };
        (from, tip, turn, slack)
    }
    /// 줄을 따라 기운 만큼. 시간이 느려져도 몸이 끊겨 돌지 않게 틱 사이를 채운다.
    fn lean(&self, alpha: f32) -> f32 {
        self.sway_was + (self.sway - self.sway_was) * alpha
    }
    fn braces(&self) -> bool {
        cel::wall_cell(&self.footing).is_some()
    }
    fn rope(&self, s: &Stage, alpha: f32) {
        if let (Rope::Idle, Some(l)) = (&s.rope, self.line.loose()) {
            // 몸이 줄 앞에 그려져 뿌리가 허공에 뜨지 않는다.
            let at = mix(s.hero.was, s.hero.at, alpha);
            let back = cel::collar(s, &self.stance(s, alpha)).0 + vec2(-9. * s.hero.face, 13.);
            // 매달려 뻗었던 몸이 바닥에 서거나 줄을 놓고 적을 치면 옛 주먹 자리는 허공이다.
            let moved = s.hero.ground || s.hero.feat.is_some();
            let hand = l.root(at, back, moved, alpha);
            let tip = l.tip(hand, alpha);
            let d = tip - hand;
            // 고리가 앞서 끌려오므로 바늘 끝은 늘 손의 반대쪽을 본다.
            let turn = l.turn + ease_turn(d.to_angle() - l.turn);
            self.strand(s, hand, tip, (turn, 0., false), |k, far| {
                l.bow(k, far, alpha)
            });
            return;
        }
        if matches!(s.rope, Rope::Idle) {
            return;
        }
        let (from, tip, turn, slack) = self.point(s, alpha);
        // 몸 앞을 지나는 줄은 주먹을 덮지 않고 그 밑에서 나온다.
        let grip = if cel::crosses(s, &self.footing) {
            7.
        } else {
            0.
        };
        let from = from + (tip - from).clamp_length_max(grip);
        let turn = if self.reeling { self.needle } else { turn };
        let sag = (slack * 0.4).min(60.);
        // 풀려 나간 줄은 갈고리가 지나온 휜 길에 놓인다.
        let arch = match &s.rope {
            Rope::Fly { aim, age, .. } => {
                let (t, up) = (f32::from(*age), lift(s, aim, from - at_chest(s, alpha)).y);
                0.5 * aim.shot.drop * t * t - up * (1. - ebb(aim, t))
            }
            _ => 0.,
        };
        // 앞으로 쏜 줄은 거의 물결치지 않고 곧게 뻗는다.
        let wave = match &s.rope {
            Rope::Fly { aim, .. } if aim.shot.grab > 0. => 0.15,
            _ => 1.,
        };
        // 손이 바늘에 바짝 붙으면 바늘은 돌 속으로 더 깊이 박힌다. 고리가 얼굴 앞에 늘어지지 않는다.
        let deep = match s.rope {
            Rope::Stuck { foe: None, .. } => (30. - (tip - from).length()).clamp(0., 19.),
            _ => 0.,
        };
        // 벽을 짚은 동안에는 박힌 바늘의 고리가 벽 밖에 나와 있고, 줄은 거기서 주먹까지 곧다.
        let wall = matches!(s.rope, Rope::Stuck { .. }) && self.braces();
        let (turn, deep) = if wall {
            (if s.hero.face < 0. { PI } else { 0. }, 15.)
        } else {
            (turn, deep)
        };
        self.strand(s, from, tip, (turn, deep, wall), |k, far| {
            // 짧은 줄은 물결치거나 처질 길이가 없다. 손에 뭉쳐 보이지 않게 곧게 편다.
            let calm = ((far - 14.) / 46.).clamp(0., 1.);
            let bow = self.line.bow(k, far, alpha);
            (
                bow * calm * wave,
                sag * calm * (k * PI).sin() - arch * k * (1. - k),
            )
        });
    }
    /// 손에서 바늘까지 한 가닥. `bow`는 그 자리가 옆과 아래로 벗어난 만큼이다.
    fn strand(
        &self,
        s: &Stage,
        from: Vec2,
        tip: Vec2,
        (turn, deep, tied): (f32, f32, bool),
        bow: impl Fn(f32, f32) -> (f32, f32),
    ) {
        // 줄은 바늘 끝이 아니라 그 뒤의 고리에 묶여 있다.
        let ring = tip + Vec2::from_angle(turn).rotate(RING + vec2(deep, 0.));
        let near = if tied {
            1.
        } else {
            (tip - from).length() / RING.length()
        };
        let d = mix(tip, ring, near.min(1.)) - from;
        let (far, across) = (d.length(), d.normalize_or_zero().perp());
        let n = 24;
        let path: Vec<Vec2> = (0..=n)
            .map(|i| {
                let k = i as f32 / n as f32;
                let (side, sag) = bow(k, far);
                let p = from + d * k;
                // 벽에 붙은 자리에서는 물결이 돌 속으로 들어가지 않는다.
                let q = p + across * side;
                let p = if s.map.get(Cell::at(q)).blocks() {
                    p
                } else {
                    q
                };
                // 처진 줄은 바닥 속으로 들어가지 않고 그 위에 눕는다.
                let (top, low) = (Cell::at(p), p.y + sag);
                let floor = (top.1 + 1..=Cell::at(vec2(p.x, low)).1)
                    .find(|y| !s.map.get(top).blocks() && s.map.get(Cell(top.0, *y)).blocks())
                    .map_or(low, |y| y as f32 * TILE - 4.);
                vec2(p.x, low.min(floor.max(p.y)))
            })
            .collect();
        for (w, c) in [(8., INK), (4.4, THREAD)] {
            for (i, l) in path.windows(2).enumerate() {
                draw_line(l[0].x, l[0].y, l[1].x, l[1].y, w, c);
                if i > 0 {
                    // 꺾인 자리가 벌어지지 않는다.
                    draw_circle(l[0].x, l[0].y, w * 0.5, c);
                }
            }
        }
        // 실의 꼬임. 붉은색이 안 보여도 줄이 읽힌다.
        let twists = (far / 22.).clamp(3., 24.);
        let along = |k: f32| {
            let x = k.clamp(0., 1.) * n as f32;
            let i = (x as usize).min(n - 1);
            mix(path[i], path[i + 1], x - i as f32)
        };
        for i in 0..twists as usize {
            let (a, b) = (
                along((i as f32 + 0.35) / twists),
                along((i as f32 + 0.65) / twists),
            );
            draw_line(a.x, a.y, b.x, b.y, 1.8, PALE);
        }
        let mut needle = sheet::NEEDLE;
        let hidden = deep * DENSE / 1.1;
        needle.w -= hidden;
        needle.px -= hidden;
        needle.py += hidden * 0.12;
        self.part(needle, tip, turn, false, Vec2::splat(1.1), WHITE);
    }
    /// 16 columns of 128 px cells. Pose interpolation is baked in tools/hero_motion.
    /// 공중에서 다 벤 뒤에 내려앉는 중이다. 맞는 네모가 이미 없으니 벌떡 서지 않고
    /// 웅크려 받는다. 벨 수 있는 동안에는 규칙을 따라 땅에서 베는 그림이 된다.
    fn lands_after(&self, s: &Stage, age: u8) -> bool {
        s.hero.ground && age >= s.hero.windup() + T.active
    }
    /// 베는 그림을 그릴 틱. 다 휘두르고 딴 몸짓으로 넘어간 뒤에는 없다.
    fn cuts(&self, s: &Stage) -> Option<u8> {
        s.hero.swing.filter(|_| !self.settled && !cel::spent(s))
    }
    /// 첫 타를 다 휘두른 뒤 계속 달린다. 검이 이미 뒤에 있으니 멈춘 채 미끄러지지 않고
    /// 거두는 동안 다리가 먼저 달려 나간다.
    fn departs(&self, s: &Stage, age: u8) -> bool {
        let h = &s.hero;
        let level = h.ground && h.swing_dir.y == 0. && h.tier() < 2;
        level && age >= FIRST && h.v.x * h.face > 0.8
    }
    pub fn pose(&self, s: &Stage, alpha: f32) -> usize {
        let h = &s.hero;
        let t = self.time as usize;
        if h.down > 0 {
            212
        } else if let Some(held) = h.holding {
            if self.grabbing > 0 && h.ground {
                160 + (11 - self.grabbing as usize) * 15 / 11
            } else if !h.ground {
                288 + (self.air(s) - 67) * 15 / 22
            } else if h.v.x.abs() > 0.8 {
                256 + self.stride_frame(s, alpha, STRIDE)
            } else {
                let age = s.foes[held].age as usize;
                176 + (age / 2 + age * age / 160) % 16
            }
        } else if h.thrown > 0 {
            // The simulation owns the projectile from the first tick of release.
            200 + (14 - h.thrown as usize) * 8 / 14
        } else if self.tossed > 0 && h.hurt > 40 && h.swing.is_none() {
            // 맞은 손은 줄을 놓친다.
            self.air(s)
        } else if cel::hangs(s, &self.footing)
            // 매달리지 않았으면 줄이 있어도 베는 몸짓이 먼저다.
            || !matches!(s.rope, Rope::Idle)
                && self.footing.cuts(s).is_none()
                && !cel::trails(s, &self.footing)
        {
            96 + t * 32 / 40 % 32
        } else if let Some(age) = self.cuts(s).or(self.footing.coast()) {
            128 + age as usize * 32 / h.duration() as usize
        } else if self.recoil > 0 && h.ground {
            208 + 11_usize.saturating_sub(self.recoil.into()) * 15 / 11
        } else if !h.ground {
            self.air(s)
        } else if h.v.x.abs() > 0.8 {
            32 + self.stride_frame(s, alpha, STRIDE)
        } else if self.landing > 0 {
            // Compress into the last jump pose, then extend from the crouch.
            64 + [31, 31, 30, 30, 29, 28, 27, 26][self.landing as usize - 1]
        } else {
            (self.idle * 32 / BREATH) as usize
        }
    }
    /// 솟을 때부터 떨어질 때까지. 67에서 89까지.
    fn air(&self, s: &Stage) -> usize {
        let v = s.hero.v.y;
        let k = v.min(0.) / T.jump + v.max(0.) / T.fall;
        64 + (14. + k * 11.).clamp(3., 25.).round() as usize
    }
    fn stride_frame(&self, s: &Stage, alpha: f32, cycle: f32) -> usize {
        let distance = self.travel - (1. - alpha) * (s.hero.at.x - s.hero.was.x).abs();
        (distance.rem_euclid(cycle) * 32. / cycle).round() as usize % 32
    }
    fn hero(&self, s: &Stage, alpha: f32) {
        let h = &s.hero;
        let at = mix(h.was, h.at, alpha);
        let at = at + vec2(self.heft_was + (self.heft - self.heft_was) * alpha, 0.);
        let foot = at + vec2(BODY.x * 0.5, BODY.y);
        if h.down == 0 {
            self.shadow(s, foot, h.ground, 25.);
        }
        self.slash(s, at + BODY * 0.5, foot, alpha);
        if let Some(b) = &self.blaze {
            b.under();
        }
        let pose = self.stance(s, alpha);
        if h.down > 0 {
            // 큰 적 앞에 누워도 몸이 갈려 보이게, 등이 닿은 뒤부터 뒤가 은은히 밝다.
            let rests = self.fall.as_ref().map_or(0., cel::Fall::rests);
            let at = pose.foot - vec2(0., 20.);
            for i in 1..=18 {
                let r = vec2(4.6, 1.7) * i as f32;
                let light = 0.032 * rests * pose.tint.a;
                draw_ellipse(at.x, at.y, r.x, r.y, 0., fade(PALE, light));
            }
        }
        let neck = cel::collar(s, &pose).0;
        self.cloth.draw(pose.foot, neck, alpha, pose.tint);
        let chest = pose.foot - vec2(0., 46.);
        self.parry.draw(chest, cel::point(s, &pose), h.face, |p| {
            above(s, chest.y, p)
        });
        self.cel.draw(s, &self.clamp, pose);
        self.near(s, foot);
        if self.wake > 0 {
            self.gathers(foot, alpha);
        }
    }
    /// 맞은 표시. 어두운 테를 두른 흰 가시별이 터진다. 붉은빛이 보이지 않는
    /// 눈에도 밝기와 뾰족한 모양으로 읽힌다.
    fn scar((at, side, age): (Vec2, f32, u8), alpha: f32) {
        let k = ((f32::from(age) + alpha) / f32::from(SCAR + 1)).clamp(0., 1.);
        let left = 1. - k;
        let r = 14. + 30. * (1. - left * left);
        // 조준 표시의 고리와 헷갈리지 않게, 둥근 고리 대신 조각난 획이 밖으로 튀어 나간다.
        for (w, more, c) in [(7., 1.6, INK), (3.2, 0., PALE)] {
            for i in 0..7 {
                let turn = Vec2::from_angle((i as f32 + 0.5) * TAU / 7. - 0.2);
                let dir = vec2(turn.x * side, turn.y);
                let (a, b) = (at + dir * (r - more), at + dir * (r + 11. * left + more));
                draw_line(a.x, a.y, b.x, b.y, w * left, c);
            }
        }
        // 처음 여섯 틱 동안 크게 벌어졌다가 가늘게 오므라든다.
        let burst = (1. - (k - 0.18).abs() / 0.5).clamp(0., 1.);
        if burst <= 0. {
            return;
        }
        let tip = |i: usize, grow: f32| {
            // 맞은 쪽으로 길고 몸 쪽으로 짧다.
            let long = [27., 17., 22., 13., 15., 21., 18.][i];
            let turn = Vec2::from_angle(i as f32 * TAU / 7. - 0.2);
            at + vec2(turn.x * side, turn.y) * (long * burst + grow)
        };
        let notch = |i: usize, grow: f32| {
            let turn = Vec2::from_angle((i as f32 + 0.5) * TAU / 7. - 0.2);
            at + vec2(turn.x * side, turn.y) * (7. * burst + grow)
        };
        for (grow, c) in [(3.4, INK), (0., WHITE)] {
            for i in 0..7 {
                let (a, b) = (notch((i + 6) % 7, grow * 0.7), notch(i, grow * 0.7));
                draw_triangle(a, tip(i, grow * 1.6), b, c);
                draw_triangle(at, a, b, c);
            }
        }
        draw_circle(at.x, at.y, 4.2 * burst, THREAD);
    }
    /// 쓰러진 동안 몸 뒤의 세상을 덮는 어둠.
    pub fn dusk(&self, area: Rect) {
        if self.dusk > 0. {
            let shade = Color::new(0.01, 0.03, 0.07, 0.55 * self.dusk);
            draw_rectangle(area.x, area.y, area.w, area.h, shade);
        }
    }
    /// 다시 나온 몸이 다 모인 몫.
    fn waking(&self, alpha: f32) -> f32 {
        let k = ((WAKE - self.wake) as f32 + alpha) / WAKE as f32;
        k.clamp(0., 1.)
    }
    /// 사방에서 휘어 들어오는 실. 머리부터 발까지 저마다 제자리로 간다.
    fn gathers(&self, foot: Vec2, alpha: f32) {
        let k = self.waking(alpha);
        for i in 0..11 {
            let n = i as f32;
            let home = foot + vec2((n * 2.3).sin() * 8., -6. - n * 5.2);
            let far = |k: f32| {
                let turn = Vec2::from_angle(n * 2.4 + (1. - k) * 1.3);
                let p = home + turn * (1. - k) * (44. + (n * 1.7).sin() * 12.);
                vec2(p.x, p.y.min(foot.y - 2.))
            };
            let (a, b) = (far(k), far((k - 0.16).max(0.)));
            // 몸에 닿은 실은 몸이 되어 보이지 않는다.
            let wide = ((1. - k) * 5.).min(1.);
            draw_line(a.x, a.y, b.x, b.y, 5.5 * wide, fade(INK, wide));
            draw_line(a.x, a.y, b.x, b.y, 3. * wide, THREAD);
        }
    }
    /// 시간이 느려지면 몸의 자리는 틱 사이를 이어 가는데 자세만 틱마다 바뀌어 끊겨 보인다.
    /// 새 틱의 자세를 앞 틱에 그린 목과 기울기에서 시작하게 한다.
    fn bridge(&mut self, s: &Stage) {
        let spot = |me: &Self, alpha: f32, at: Vec2| {
            let pose = me.joined(s, alpha);
            let (neck, lean) = cel::collar(s, &pose);
            (neck - at, lean * pose.face)
        };
        let h = &s.hero;
        let air = cel::aloft(s, &self.footing);
        self.ease.slip_turn(0.);
        if let Some((neck, lean, was)) = self.worn.filter(|_| self.fall.is_none()) {
            self.ease.slip_turn(lean - spot(self, 0., h.was).1);
            // 막 뛰어오른 몸은 틱 사이에 아직 바닥을 딛고 있다.
            let room = match (was, air) {
                (false, true) => 0.,
                (_, true) => cel::clearance(s),
                _ => 80.,
            };
            let gap = neck - spot(self, 0., h.was).0;
            self.ease.slip_neck(gap, room, was && !air);
        }
        let (neck, lean) = spot(self, 1., h.at);
        self.worn = Some((neck, lean, air));
    }
    /// 앞 몸짓과 앞 틱에 이은 자세.
    fn joined(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let mut pose = self.bare(s, alpha);
        pose.pass = self.wield.pass().or(pose.pass);
        let hung = cel::hangs(s, &self.footing) && s.hero.swing.is_none();
        self.ease
            .apply(&mut pose, cel::aloft(s, &self.footing), hung, alpha);
        pose
    }
    /// 지금 몸을 어떤 자세로 어디에 그릴지.
    fn stance(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let mut pose = self.joined(s, alpha);
        pose.stretch *= Vec2::ONE + vec2(0.08, -0.12) * self.flinch.press(alpha);
        if self.wake > 0 {
            // 가늘고 길게 나타나 제 몸이 된다.
            let k = self.waking(alpha);
            pose.stretch *= Vec2::ONE + vec2(-0.34, 0.12) * (1. - k);
            pose.tint = fade(WHITE, 0.25 + 0.75 * k);
        }
        pose
    }
    /// 앞에 든 무기가 한 장에 등 뒤로 가거나 그 반대로 오지 않게, 사이의 칸을 한두 틱 지난다.
    /// 손에 줄이나 고리를 든 동안에는 손의 자리가 먼저다.
    fn crosses(&mut self, s: &Stage, hurt: bool) {
        if s.freeze > 0 {
            return;
        }
        let h = &s.hero;
        let first = self.wield.draws(h.swing == Some(0));
        let bare = self.bare(s, 1.);
        let free = matches!(s.rope, Rope::Idle)
            && !cel::hangs(s, &self.footing)
            && self.tossed == 0
            && (self.recoil == 0 || !h.ground)
            && h.holding.is_none()
            && h.thrown == 0
            && h.down == 0;
        let (goal, cell) = cel::wielded(s, &bare);
        let start = h.swing.filter(|t| *t < 2 && !hurt && h.chain < 2);
        let cells = match cell {
            // 줄을 쥐고 달리다 베면 달리는 다리 그대로 검부터 뒤로 넘긴다.
            None if start.is_some() && h.ground && !matches!(s.rope, Rope::Idle) => cel::PULLS,
            // 달리다 고리를 들면 등 뒤의 검이 허리를 지나 앞으로 온다.
            Some(c @ 106..=112) if self.wield.ran() => &cel::TAKES[c - 106..=c - 106],
            // 위로 벤 채 고리를 던지면 치켜든 무기부터 내린다.
            Some(100..=116)
                if h.ground && !hurt && self.wield.high() && !matches!(s.rope, Rope::Idle) =>
            {
                cel::LETS_DOWN
            }
            // 줄을 쥐고 달리다 서면 한두 걸음을 더 디디며 검을 앞에 세운다.
            Some(100) if self.wield.slung() => &[cel::TRAILED],
            Some(100) if self.aims.on() || !matches!(s.rope, Rope::Idle) => {
                let cycle = if self.wield.ran() { STRIDE } else { HAUL };
                cel::HALTS[usize::from(self.travel.rem_euclid(cycle) > cycle * 0.5)]
            }
            // 어깨 너머까지 후려친 무기는 그대로 등 뒤로 내린다.
            Some(8..=23 | 101..=116)
                if h.ground && self.wield.slung() && self.parry.cell().is_none() =>
            {
                &[247]
            }
            // 앞에 겨누거나 치켜든 검은 달리기 전에 앞의 아래를 지난다.
            Some(8..=23 | 101..=116) if h.ground && self.wield.levels() => cel::LOWERS,
            // 끌려온 적을 치려고 기다리거나 막 붙잡는 몸은 앞의 검을 허리로 지나 당긴다.
            None if s.meet && matches!(s.rope, Rope::Yank { .. }) => cel::HALTS[1],
            Some(cel::TRAILED | 38..=61) if h.ground => cel::HALTS[1],
            // 뒤에 있던 검은 웅크려 멈추는 몸의 허리를 지나 앞으로 온다.
            Some(30 | 31) if h.ground && !hurt && self.wield.high() => &[239],
            Some(30 | 31) if h.ground && !hurt && h.holding.is_none() => cel::STOOPS,
            // 줄에 끌려 뛰던 몸이 앞에 든 검은 달리는 다리 그대로 뒤로 넘긴다.
            Some(101..=116) if !self.wield.behind() => cel::PULLS,
            Some(8..=23) if h.ground && !self.wield.behind() => cel::PULLS,
            // 돌아서며 피하기를 마치거나 뒤늦게 피하는 몸도 검을 아래로 넘긴다.
            Some(71..=77) => &[248, 255, 260, 291],
            Some(172..=174) => &[185, 174],
            // 공중에서 피하다 겨누는 검은 앞의 아래를 지난다.
            Some(246) if self.wield.behind() => &[289, 288],
            // 치켜든 무기를 든 채 서는 몸은 머리 위를 지나 앞으로 내린다.
            Some(0..=7 | 117..=140 | 183..=186)
                if free && (self.wield.high() || self.wield.slung()) =>
            {
                &[240, 241, 243]
            }
            _ if !free || self.parry.cell().is_some() => &[],
            // 어깨 너머에 있던 검은 등 뒤로 내려온다. 앞을 돌아오지 않는다.
            Some(24..=29 | 187..=191 | 232..=233) if self.wield.slung() => cel::SLINGS,
            // 앞 위로 치켜든 검은 앞으로 내린다.
            Some(24..=29 | 187..=191 | 232..=233) if self.wield.high() => &[29, 191],
            // 고리를 들었거나 줄을 놓고 내려오는 손은 제자리를 지킨다.
            Some(32..=37) if self.wield.turning() => &[214, 215, 217],
            Some(187 | 188)
                if !self.wield.turning()
                    && (self.aims.on() || cel::letting_go(&self.footing).is_some()) =>
            {
                &[]
            }
            Some(c) if self.cuts(s).is_none() => cel::between(c),
            None if h.aloft() && h.flurry > 0 => {
                cel::joins(h.flurry * u8::from(h.swing.is_some_and(|t| t < 2)))
            }
            // 치켜든 검으로 위를 베면 앞으로 내렸다가 올린다.
            None if start.is_some() && h.ground && h.swing_dir.y < 0. && self.wield.high() => {
                &[240, 243]
            }
            None if start.is_some() && !h.ground && self.wield.high() => &[234],
            // 앞에 치켜든 검은 머리 위로 넘겨 당긴다.
            None if start.is_some() && h.ground && self.wield.high() => &[241, 242],
            None if first && (h.chain < 2 || self.linked == 0) => cel::draws(h.ground),
            None if start.is_some() && !h.ground => cel::draws(false),
            _ => &[],
        };
        self.wield.cross(goal, cells);
    }
    /// 피하는 동안의 칸.
    fn slides(&self, s: &Stage) -> Option<usize> {
        let ((age, left), h) = (self.dash, &s.hero);
        let cell = match (self.retreat, h.ground) {
            // 일어서는 동안에는 새로 달리거나 겨누는 몸짓이 먼저다.
            (true, _) if left == 0 && age > 0 => {
                let still = h.ground && h.v.x * h.face < 0.8 && !self.aims.on();
                cel::RISES
                    .get(usize::from(self.rest))
                    .copied()
                    .filter(|_| still)
            }
            (true, true) if (1..=2).contains(&age) => Some(self.draws[usize::from(age) - 1]),
            (true, ground) => cel::retreat(ground, age, left),
            (false, true) if (1..=2).contains(&age) && (left > 2 || age == 1) => {
                Some(self.draws[usize::from(age) - 1])
            }
            (false, ground) => cel::dodge(ground, age, left),
        };
        cell.filter(|_| h.hurt <= 40 && matches!(s.rope, Rope::Idle))
    }
    /// 앞 몸짓과 잇기 전의 자세.
    fn bare(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let h = &s.hero;
        let at = mix(h.was, h.at, alpha);
        let back = mix(vec2(self.heft_was, 0.), vec2(self.heft, 0.), alpha);
        let mut foot = at + back + vec2(BODY.x * 0.5 + self.flinch.buzz(), BODY.y);
        if h.ground && matches!(s.rope, Rope::Idle) {
            // 휜 널빤지를 딛고 함께 내려간다.
            foot.y += self.props.sag(foot, alpha).max(0.);
        }
        let index = self.pose(s, alpha);
        if !h.ground && matches!(index, 64..=95 | 128..=159) {
            foot += self.footing.settle();
        }
        if h.rolls() {
            // 머리가 바닥에 묻히지 않게 조금 떠서 돈다.
            foot.y -= 10.;
        }
        let tint = if self.flinch.press(0.) >= 1. {
            // 맞은 순간의 몸짓은 옅어지지 않고 또렷이 보인다.
            color_u8!(255, 170, 150, 255)
        } else if h.hurt > 0 && h.hurt % 10 < 5 {
            Color::new(1., 0.75, 0.7, 0.6)
        } else {
            WHITE
        };
        let scale = 1. / 1.2;
        // Rotate around the gripping hand. Rope and sprite share the same pivot.
        // Keep soles planted on acceleration, and compress without stopping the stride.
        let free = matches!(index, 0..=95 | 256..=303);
        let pivot = if free {
            foot
        } else {
            foot + vec2(25. * h.face, -47.)
        };
        let load = if free {
            self.squash.clamp(-0.15, 0.32) * 0.36
        } else {
            0.
        };
        let size = vec2(1. + load * 0.45, 1. - load) * scale;

        let swing = if free {
            let drive = h.v.x * 0.018;
            ((drive - self.lean) * 0.55 + self.lean * 0.24).clamp(-0.13, 0.13)
        } else {
            0.
        };
        // 보는 쪽과 반대로 끌려가거나, 달리기보다 빠르게 앞으로 끌려가는 동안에는 뛰지 않고 버틴다.
        let runs = h.v.x * h.face > 0.8 && self.drag == 0;
        let stride = runs.then(|| self.stride_frame(s, alpha, HAUL));
        // 던진 두 틱 동안은 무기가 돌아오는 칸을 지난다.
        let passing = self.wield.cell();
        let stride = stride.or(passing.filter(|c| *c < 117).map(|c| (c - 101) * 2));
        let (foot, pivot, swing) = if (96..128).contains(&index) {
            // 매달린 몸은 가운데를 축으로 줄을 따라 기운다. 디딘 발은 돌리지 않는다.
            let foot = foot + cel::sink(s, &self.footing);
            (foot, foot + cel::CORE, self.lean(alpha))
        } else if (64..96).contains(&index) && !h.ground {
            // 크게 기운 채 줄을 놓으면 몇 틱에 걸쳐 바로 선다.
            (foot, foot + cel::CORE, swing + self.lean(alpha))
        } else {
            (foot, pivot, swing)
        };
        let fall = self.fall.as_ref();
        let skid = match index {
            32..=63 if cel::skid(s).is_some() => cel::skid(s),
            // 멈춰 서는 한두 틱에 벌떡 섰다가 다시 달리지 않는다.
            0..=31 if self.skid > 0 => Some(174),
            0..=95 if self.falls.is_some() => self.falls,
            0..=63 if self.halt > 0 => cel::halt(self.halt),
            32..=63 if self.gather > 0 => {
                Some([115, 114, 113, 112, 31, 239][self.gather as usize - 1])
            }
            // 다 벤 몸이 뒤로 밀리며 내려앉으면 뛰지 않고 웅크린 채 미끄러진다.
            32..=63 if h.swing.is_some() && h.v.x * h.face < -0.8 => Some(31),
            _ => None,
        };
        let soar = self.soar.filter(|_| (64..96).contains(&index));
        let dodge = self.slides(s).filter(|_| index < 96);
        let ready = (index < 96)
            .then(|| self.aims.cell(s, self.legs.frame, stride))
            .flatten()
            .map(|c| passing.filter(|p| matches!(p, 214..=219)).unwrap_or(c));
        let blow = self.blow.cell(self.tossed, self.righting, index);
        let foot = match blow {
            Some(_) if h.ground => foot + vec2(0., self.blow.sink()),
            _ => foot,
        };
        let own = fall
            .map(cel::Fall::cell)
            .or(blow)
            .or(dodge)
            // 꿰뚫고 돌아서는 몸은 미끄러지며 선 뒤에 고리를 든다.
            .or(ready.filter(|_| !cel::spent(s) || skid.is_none()))
            .or(skid)
            .or(cel::hurl(s, index))
            .or(soar.map(|f| self.wield.arm(f.cell(), false)))
            .or(cel::letting_go(&self.footing).filter(|_| (64..96).contains(&index)))
            // 앞에 든 검은 뛰어오르는 팔과 함께 넘기지 않고 아래로 내린다.
            .or((64..96)
                .contains(&index)
                .then(|| self.wield.leap(cel::painted_cell(index, 0))));
        let swing = if skid.or(dodge).is_some() { 0. } else { swing };
        let swing = soar.map_or(swing, |f| swing + f.tilt * h.face);
        // 누운 몸은 잠깐 남았다가 실이 풀리듯 옅어진다.
        let (foot, pivot, swing, tint) = fall.map_or((foot, pivot, swing, tint), |f| {
            // 달리던 기울기는 두고, 등이 땅에 묻히지 않게 놓는다.
            let foot = mix(f.was, f.at, alpha) + vec2(BODY.x * 0.5, BODY.y - f.bed());
            (foot, foot, 0., fade(WHITE, (h.down as f32 / FADE).min(1.)))
        });
        let hold = cel::hold(s, &self.footing);
        // 달리다 던지고 선 몸은 고리가 걸릴 때까지 검을 뒤에 둔다. 끌려가거나 적을 붙잡는 몸도
        // 검을 뒤에 둔다.
        let waits = self.trails && stride.is_none() && h.ground && hold == cel::Hold::Tow;
        let (pivot, swing) = match cel::trick_cell(s) {
            Some(_) => (foot + cel::CORE, cel::trick_turn(s)),
            None => (pivot, swing),
        };
        cel::Pose {
            index,
            legs: self.legs.frame,
            turn: None,
            pass: self.parry.cell(),
            hold,
            held: cel::held_cell(&self.footing)
                .map(|c| self.wield.arm(c, hold == cel::Hold::Hang))
                .or(cel::drag_cell(self.drag).filter(|_| hold == cel::Hold::Tow))
                .or(self.aims.hung().or(passing).filter(|c| match c {
                    101..=116 => false,
                    214..=217 => hold == cel::Hold::Reach,
                    _ => cel::hangs(s, &self.footing),
                }))
                .or(cel::on_toes(&self.footing)),
            stride,
            face: match cel::feat(s) {
                Some(f) if f.dir.x.abs() > 0.2 && !cel::spent(s) => f.dir.x.signum(),
                _ => fall.map_or(h.face, |f| f.face),
            },
            own: own.or(waits.then_some(cel::TRAILED)),
            coast: self.footing.coast(),
            rewind: h.swing.and_then(|t| cel::rewind(h.chain, t, self.linked)),
            foot,
            pivot,
            size,
            lift: if h.ground {
                cel::lift(self.grabbing)
            } else {
                7
            },
            clasp: self.clasp,
            grip: h
                .holding
                .and_then(|i| self.crabs.get(i))
                .map_or((0., false, Vec2::splat(0.75)), crab::Crab::held),
            stretch: vec2(1., self.aims.breath(h.ground, alpha)),
            swing,
            tint,
        }
    }
    fn slash(&self, s: &Stage, mid: Vec2, foot: Vec2, alpha: f32) {
        let h = &s.hero;
        if let Some((glow, age)) = self.ember.filter(|(_, age)| *age > 0) {
            let dim = 1. - age as f32 / EMBER as f32;
            match glow {
                Glow::Ring(ring) => ring.draw(dim, Some(s)),
                Glow::Path(t, foot) => Trail {
                    light: t.light * dim,
                    ..t
                }
                .draw(foot, false, Some(s)),
            }
        }
        let Some(age) = h.swing.filter(|_| cel::feat(s).is_none()) else {
            return;
        };
        // 내려앉으며 마저 도는 동안에는 공중에서 남긴 빛만 잦아든다.
        if age < h.windup() || h.rolls() {
            return;
        }
        let k = ((age - h.windup()) as f32 / (T.active + 4) as f32).min(1.);
        if k >= 1. {
            return;
        }
        if let Some(light) = Trail::of(s) {
            light.draw(foot, false, Some(s));
            return;
        }
        // 돌다가 막 내려앉은 몸의 빛도 바닥에서 잘린다.
        let cut = (!h.ground || self.landing > 0).then_some(s);
        self.crescent(s, mid, age, (k, alpha)).draw(1., cut);
    }
    /// 가로 베기의 빛에서 몸 앞을 지나는 쪽. 몸을 그린 다음에 얹는다.
    fn near(&self, s: &Stage, foot: Vec2) {
        if let Some(light) = Trail::of(s).filter(|t| cel::feat(s).is_none() && t.wraps()) {
            light.draw(foot, true, Some(s));
        }
    }
    /// 위, 아래, 공중, 매달린 베기의 휜 빛.
    fn crescent(&self, s: &Stage, mid: Vec2, age: u8, (k, alpha): (f32, f32)) -> Crescent {
        let h = &s.hero;
        let light = (1. - k * k).max(0.);
        let of = |r: Vec2, from: f32, to: f32, peak: f32| Crescent {
            mid,
            face: h.face,
            r,
            from,
            to,
            peak,
            light,
            rush: h.v.length() > T.rush,
        };
        if !h.ground {
            // 빛의 머리는 그 틱의 검끝이고, 꼬리는 칼을 들어 올린 자리에서 뒤따라온다.
            let hanging = cel::hangs(s, &self.footing);
            // 날리는 베기는 더 크고 뜨겁게 돈다.
            let hurls = h.flurry == crate::tuning::AIR_HITS && !hanging;
            let edge = |age: u8| match hurls {
                true => cel::wheel(
                    (age + T.windup)
                        .saturating_sub(h.windup())
                        .min(T.windup + 6),
                ),
                false => cel::edge(false, h.swing_dir.y, hanging, age),
            };
            let (start, end) = (edge(h.windup() - 1), edge(h.windup() + 5));
            // 느려진 동안 몸이 틱 사이를 돌면 빛의 머리도 검끝을 따라간다.
            let last = edge(age - 1);
            let head = last + (edge(age) - last) * alpha;
            let from = start + (end - start) * k * k;
            if hurls {
                return Crescent {
                    rush: true,
                    ..of(vec2(94., 94.), from, head, 0.62)
                };
            }
            return of(vec2(82., 82.), from, head, 0.5);
        }
        let (start, head) = cel::sweep(h.swing_dir.y, age);
        if h.swing_dir.y > 0. {
            // 땅에 꽂은 검끝에서 가장 밝고, 바닥을 훑으며 앞뒤로 번졌다가 검끝으로 잦아든다.
            let tip = cel::edge(true, 1., false, h.windup() + 5);
            let (from, to) = (start + (tip - start) * k * k, head + (tip - head) * k * k);
            let peak = ((tip - from) / (to - from).max(0.01)).clamp(0.1, 0.85);
            let floor = |x: f32| {
                let foot = h.at + vec2(BODY.x * 0.5, BODY.y + 4.);
                s.map.get(Cell::at(foot + vec2(x, 0.))).blocks()
            };
            // 검끝은 바닥 높이에 있다.
            let deep = BODY.y * 0.5;
            let point = mid + vec2((deep / tip.tan() + 9.) * h.face, deep);
            if floor(point.x - mid.x) {
                return of(vec2(78., 45.), from, to, peak);
            }
            // 검끝 아래가 비었거나 널빤지면 그 아래까지 맞는다. 빛은 검끝에서 시작해
            // 빈 쪽으로 휘어 내려가고, 막힌 칸 위에는 그리지 않는다.
            let out = if floor(0.) { -h.face } else { h.face };
            // 벼랑에서는 맞는 네모가 몸 앞에서 끝나므로, 빛도 거의 곧게 내려간다.
            let size = if floor(0.) {
                vec2(HOOK.x * 0.35, HOOK.y)
            } else {
                HOOK
            };
            let hook = Crescent {
                mid: point - vec2(size.x * out, 0.),
                face: out,
                ..of(size, 0., 0., 0.4)
            };
            let past = f32::from(age - h.windup() + 1).min(3.) / 3.;
            let far = 1.75 * past * (1. - 0.7 * k * k);
            let clear = |a: f32| {
                let q = hook.mid + vec2(a.cos() * size.x * out, a.sin() * size.y);
                !s.map.get(Cell::at(q)).blocks()
            };
            let to = (1..=12)
                .map(|i| far * i as f32 / 12.)
                .take_while(|a| clear(*a))
                .last()
                .unwrap_or(0.);
            return Crescent { to, ..hook };
        }
        // 위로 벨 때 맞는 네모는 몸 앞뒤로 같은 폭이다. 검끝이 멈춘 뒤에도 빛은 그 폭의
        // 뒤쪽 끝까지 미끄러져 나간다.
        let end = cel::sweep(h.swing_dir.y, h.windup() + 5).1;
        of(vec2(78., 78.), start + (end - start) * k * k, head, 0.5)
    }
}

#[cfg(test)]
mod touch_tests {
    use super::*;
    /// 닿기 앞 세 틱만 지금의 자세로 선다. 그동안 몸은 천천히 움직여 미끄러져 보이지 않는다.
    #[test]
    fn the_body_stands_up_just_before_the_rewind_lands() {
        use crate::{echo::DELAY, input::Actions, scene::Scene, tuning::Tuning, world::World};
        let (mut w, t) = (World::new(Scene::Footwork), Tuning::default());
        let run = Actions {
            axis: 1.,
            ..Default::default()
        };
        for _ in 0..DELAY {
            w.step(run, t);
        }
        let far = w.player.body.x - w.echo.anchor().unwrap().body.x;
        let press = Actions {
            echo: true,
            ..Default::default()
        };
        w.step(press, t);
        let mut stood = 0;
        while let Some(back) = w.echo.rewind() {
            let (up, was) = (upright(back), w.player.body.x);
            w.step(Actions::default(), t);
            stood += i32::from(up);
            assert!(!up || was - w.player.body.x < far * 0.04);
        }
        assert_eq!(stood, 3);
    }
    /// 줄을 탄 공격 뒤의 베기. 앞 공격의 기록은 새로 베는 첫 틱까지 남지만, 새 베기는 첫 틱부터
    /// 끝까지 보인다. 거꾸로 기록이 먼저 끝난 공격의 남은 베기는 땅에서 베는 그림이 되지 않는다.
    #[test]
    fn a_cut_after_a_tow_strike_is_drawn_from_its_first_tick() {
        use crate::tow::{Feat, Trick};
        for trick in [Trick::Pierce, Trick::Swat] {
            let mut s = Stage::with("######\n#.P..#\n######");
            let (mut last, mut tricked, mut settled) = (16, false, false);
            let mut seen = |swing: u8, age: Option<u8>, through| {
                (s.hero.swing, s.hero.through) = (Some(swing), through);
                s.hero.feat = age.map(|age| Feat {
                    trick,
                    age,
                    clean: false,
                    dir: vec2(1., 0.),
                    at: Vec2::ZERO,
                    id: 1,
                });
                let tricks = cel::feat(&s).is_some();
                let leaves = outlasts(tricked, tricks, s.hero.swing) || cel::spent(&s);
                settled = settles(settled.then_some(last), s.hero.swing, leaves);
                (last, tricked) = (swing, tricks);
                !settled
            };
            for age in 0..10 {
                let shown = seen(4 + age, Some(age), age < 6);
                assert_eq!(shown, trick == Trick::Swat || age < 6);
            }
            assert!(seen(0, Some(10), false), "{trick:?}");
            assert!((1..=16).all(|t| seen(t, None, false)), "{trick:?}");
            // 무거운 무기는 기록이 끝난 뒤에도 베기가 두 틱 남는다.
            seen(14, Some(17), false);
            assert!(!seen(15, None, false) && !seen(16, None, false));
        }
    }
    /// 내려앉거나 달려 나가며 거둔 베기의 그림은 한두 장 뒤에 되돌아오지 않는다.
    #[test]
    fn a_settled_cut_never_comes_back() {
        let mut was = None;
        // 열 틱째에 내려앉고, 그 뒤로 끝까지 간 다음 새로 벤다.
        let ages = (0..=16).chain(0..3).map(Some).chain([None]);
        let seen: Vec<_> = ages
            .enumerate()
            .map(|(t, age)| {
                let now = settles(was, age, t == 10);
                was = now.then_some(age).flatten();
                now
            })
            .collect();
        assert!(!seen[9] && seen[10..=16].iter().all(|s| *s));
        assert!(seen[17..].iter().all(|s| !*s), "{seen:?}");
    }
    /// 낮은 데서 돈 빛은 바닥에서 잘리고, 벼랑 너머와 벽 속에서는 그대로다.
    #[test]
    fn the_light_of_a_low_cut_stops_at_the_floor() {
        let mut s = Stage::with("#.....#\n#.P...#\n#####.#\n#.....#\n#######");
        // 얇은 발판에서도 그 폭만큼만 잘린다.
        let shelf = crate::collision::Aabb::new(TILE, TILE * 1.5, TILE, 10.);
        s.ledge = Some(shelf);
        let on = |x: f32| above(&s, 1.2 * TILE, vec2(x, 1.9) * TILE).y / TILE;
        assert_eq!((on(1.5), on(2.5)), (1.5, 1.9));
        // 발판 밑에서 돈 빛은 발판에 걸리지 않는다.
        assert_eq!(above(&s, 1.6 * TILE, vec2(1.5, 1.9) * TILE).y, 1.9 * TILE);
        s.ledge = None;
        let at = |x: f32, y: f32| above(&s, 1.2 * TILE, vec2(x, y) * TILE) / TILE;
        assert_eq!(at(2.5, 2.7), vec2(2.5, 2.));
        assert_eq!(at(2.5, 1.7), vec2(2.5, 1.7));
        assert_eq!(at(5.5, 2.7), vec2(5.5, 2.7));
        assert_eq!(at(0.5, 2.7), vec2(0.5, 2.7));
    }
    #[test]
    fn wall_grip_and_carried_hands_clear_the_stick() {
        let mut s = Stage::with("#P...#\n#....#\n#....#\n#....#\n#....#\n######");
        s.hero.ground = false;
        let core = s.hero.at + BODY * 0.5;
        let feet = cel::Footing::default();
        let x = core.x - crate::interface::hook_shift(core.x, 960.);
        for face in [-1., 1.] {
            s.hero.face = face;
            s.rope = Rope::Stuck {
                at: core + vec2(-20., -130.),
                len: 132.,
                foe: None,
                crack: false,
                age: 9,
            };
            for angle in -12..=12 {
                let hand = cel::hand(&s, &feet, angle as f32 / 10.);
                assert!(x + hand.x - 15. > 216.);
            }
            for [gx, gy] in crate::hook::cel_map::GRASP {
                let grip = vec2(face * gx as f32, -(gy as f32));
                for angle in [-0.13, 0.13] {
                    let hand = grip.rotate(Vec2::from_angle(angle));
                    assert!(x + hand.x - 15. > 216.);
                }
            }
        }
    }
}

#[cfg(test)]
mod cel_tests {
    use super::*;
    /// 지상 세 타의 첫 판정 틱부터 빛이 꺼질 때까지.
    fn cuts() -> impl Iterator<Item = (Stage, Trail, Trail)> {
        (1..=3).flat_map(|chain| {
            (0..T.active + 4).map(move |live| {
                let trail = |face: f32| {
                    let mut s = Stage::with("######\n#....#\n#..P.#\n######");
                    s.hero.ground = true;
                    (s.hero.chain, s.hero.face) = (chain, face);
                    s.hero.swing_dir = vec2(face, 0.);
                    s.hero.swing = Some(s.hero.windup() + live);
                    let t = Trail::of(&s).unwrap();
                    (s, t)
                };
                let (s, right) = trail(1.);
                (s, right, trail(-1.).1)
            })
        })
    }
    #[test]
    fn grounded_light_mirrors_and_crosses_the_struck_box_on_the_first_live_tick() {
        for (s, a, b) in cuts() {
            // 꺼진 뒤에도 땅의 길을 지킨다. 다른 베기의 휜 빛으로 바뀌지 않는다.
            assert_eq!(a.tail < a.head, a.light > 0.);
            for i in 0..=20 {
                let t = a.tail + (a.head - a.tail) * i as f32 / 20.;
                let ((p, z), (q, y)) = (a.at(t), b.at(t));
                assert_eq!((q, y), (vec2(-p.x, p.y), z));
                assert!(p.y < 0., "{p}");
            }
            if s.hero.swing == Some(s.hero.windup()) {
                // 네모의 가운데를 넘어 앞쪽 끝까지 닿고, 위아래로도 네모 안이다.
                let (corner, size) = s.strike().unwrap();
                let foot = s.hero.at + vec2(BODY.x * 0.5, BODY.y);
                let tip = foot + a.at(a.head).0;
                assert!(tip.x > corner.x + size.x * 0.5, "{} {tip}", a.chain);
                assert!(
                    tip.y > corner.y && tip.y < corner.y + size.y,
                    "{} {tip}",
                    a.chain
                );
            }
        }
    }
    /// 공중의 앞 두 타도 빛의 머리는 그 틱에 그린 검끝 쪽이다.
    #[test]
    fn air_light_leads_with_the_painted_tip() {
        for flurry in [1, 2] {
            let mut s = Stage::with("######\n#....#\n#..P.#\n######");
            (s.hero.ground, s.hero.flurry) = (false, flurry);
            for age in T.windup..T.windup + 4 {
                s.hero.swing = Some(age);
                let t = Trail::of(&s).unwrap();
                let cell = 51 + 17 * (usize::from(flurry) - 1) + usize::from(age);
                let [.., x, y] = crate::hook::cel_map::CUTGRIP[cell];
                let tip = vec2(x.into(), y.into()) * 0.42 - t.hub();
                let head = t.at(t.head).0 - t.hub();
                let gap = head.angle_between(tip).abs();
                assert!(gap < 0.5, "{flurry} {age} {gap}");
            }
            // 매달리거나 땅에 서면 다른 빛이다.
            s.hero.ground = true;
            s.hero.chain = 1;
            assert_eq!(Trail::of(&s).unwrap().chain, 1);
        }
    }
    /// 올려 벤 빛의 배는 맞는 네모의 앞 끝까지 닿고, 크게 넘지 않는다.
    #[test]
    fn the_rising_light_reaches_what_it_hits() {
        use crate::{combat::Weapon, tuning::Tuning};
        for weapon in [Weapon::Sword, Weapon::Spear, Weapon::Hammer] {
            let mut s = Stage::with("######\n#....#\n#..P.#\n######");
            (s.weapon, s.hero.ground, s.hero.flurry) = (weapon, false, 2);
            s.hero.swing = Some(s.hero.windup());
            let t = Trail::of(&s).unwrap();
            let far = (0..=40)
                .map(|i| t.at(t.tail + (t.head - t.tail) * i as f32 / 40.).0.x * t.face)
                .fold(0., f32::max);
            let edge = BODY.x * 0.5 + weapon.tune(Tuning::default()).reach;
            assert!(
                (-4. ..18.).contains(&(far - edge)),
                "{weapon:?} {far} {edge}"
            );
        }
    }
    #[test]
    fn the_flat_cut_runs_in_front_of_the_body_and_back_behind_it() {
        let depth = |t: f32| {
            let (_, a, _) = cuts().next().unwrap();
            a.at(t).1
        };
        assert!(depth(-1.) < -30. && depth(1.5) > 30.);
    }
}
/// 그려지는 가슴의 자리. 규칙의 갈고리는 여기서 나간다.
fn at_chest(s: &Stage, alpha: f32) -> Vec2 {
    mix(s.hero.was, s.hero.at, alpha) + s.hero.chest() - s.hero.at
}
/// 손은 가슴보다 조금 높다. 줄과 점선을 손에서 시작하도록 길의 옆으로 옮길 만큼이다. `hand`는 가슴에서 잰다.
fn lift(s: &Stage, aim: &super::Aim, hand: Vec2) -> Vec2 {
    let n = aim.shot.v.normalize_or_zero();
    if s.hero.holding.is_some() || n == Vec2::ZERO {
        return Vec2::ZERO;
    }
    hand - n * hand.dot(n)
}
/// 던진 지 `t`틱에 그 가운데 남은 몫. 걸리는 자리에서는 규칙의 길과 하나가 된다.
fn ebb(aim: &super::Aim, t: f32) -> f32 {
    1. - (t / aim.time.max(1.)).min(1.).powi(2)
}
