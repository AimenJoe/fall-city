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
/// 발이 둘 다 바닥을 지나는 걸음은 보폭이 절반이다. 주기 위상은 이어 간다.
fn keep_walk(speed: f32, was_walking: bool) -> bool {
    // 스틱 한 픽셀의 흔들림으로 두 자세를 왕복하지 않는다.
    speed < if was_walking { 2.9 } else { 2.3 }
}
fn striding(vx: f32, walk: bool) -> bool {
    vx.abs() > 0.8 || (walk && vx.abs() > 0.08)
}
// 착지 후 보폭이 한 번이라도 나오면 정지할 때 뒤늦게 웅크리지 않는다.
fn recover(left: u8, unarmed: bool, vx: f32, walk: bool) -> u8 {
    if unarmed && striding(vx, walk) {
        0
    } else {
        left
    }
}
// 점프의 이륙 시점만 기록한다. 걸어 떨어지거나 안개에서 내려올 때는 이륙을 재생하지 않는다.
fn jump_flight(s: &Stage, unarmed: bool, started: bool) -> bool {
    let h = &s.hero;
    unarmed && !h.ground && (started || (h.v.y < 0. && h.hurt == 0 && h.down == 0))
}
fn walking(s: &Stage, was_walking: bool) -> bool {
    let h = &s.hero;
    h.ground
        && h.holding.is_none()
        && h.swing.is_none()
        && matches!(s.rope, Rope::Idle)
        && keep_walk(h.v.x.abs(), was_walking)
}
fn ground_distance(s: &Stage, walk: bool) -> f32 {
    (s.hero.at.x - s.hero.was.x).abs() * if walk { 2. } else { 1. }
}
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
// One sampled pose per simulation tick. A hit stop repeats the same
// cell, and a buffered link replaces the recovery immediately.
pub(crate) mod air;
mod bits;
pub(crate) use bits::cloud;
mod cel;
#[cfg(feature = "concourse")]
pub(crate) mod concourse;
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
mod light;
mod line;
mod parry;
mod prop;
mod ready;
mod wield;
use light::{Crescent, Trail};
mod body;
mod feel;
mod ground;
mod masonry;
mod sight;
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
    walk: bool,
    legs: SwingLegs,
    footing: cel::Footing,
    cloth: cloth::Cloth,
    /// 목도리를 아직 돌려받지 못했다.
    pub bare: bool,
    pub hauling: Option<f32>,
    /// 아직 칼을 쥐지 않았다.
    unarmed: bool,
    flight: cel::Flight,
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
    station_tiles: std::cell::OnceCell<Texture2D>,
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
// 렌즈는 한쪽 발만 걸쳐도 내려다본다. 몸은 양발을 받칠 수 있을 때만
// 착지를 준비한다. 모서리에서 뒤늦게 방향을 틀면 하강 자세를 유지한다.
fn brace(s: &Stage, below: Option<(f32, f32)>) -> u8 {
    let Some((floor, t)) = below else {
        return u8::MAX;
    };
    let h = &s.hero;
    if t > 7. || h.v.y <= 0. || h.at.y + BODY.y > floor {
        return u8::MAX;
    }
    let x = h.at.x + BODY.x * 0.5 + h.v.x * t;
    let supported = [-0.4, 0.4].into_iter().all(|side| {
        let tile = s.map.get(Cell::at(vec2(x + side * BODY.x, floor)));
        tile.blocks() || tile == Tile::Plank
    });
    if supported {
        t as u8
    } else {
        u8::MAX
    }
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
            walk: true,
            legs: SwingLegs::default(),
            footing: cel::Footing::default(),
            cloth: cloth::Cloth::new(),
            bare: false,
            hauling: None,
            unarmed: false,
            flight: cel::Flight::default(),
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
            station_tiles: Default::default(),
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
        self.walk = true;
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
        self.flight = cel::Flight::default();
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
        self.walk = walking(s, self.walk);
        self.landing = recover(self.landing, self.unarmed, h.v.x, self.walk);
        if h.ground {
            self.travel = (self.travel + ground_distance(s, self.walk)) % (HAUL * 3.);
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
        self.wield.remember(Imprint::new(s, &pose));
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
        // 렌즈가 이미 구한 예상 접지 틱을 재사용한다. 움직임이나 충돌에는 관여하지 않는다.
        self.flight.age = if jump_flight(s, self.unarmed, self.flight.age > 0) {
            self.flight.age.saturating_add(1)
        } else {
            0
        };
        self.flight.remaining = brace(s, below);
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
    fn cell(&self, p: Part, c: Cell, at: Vec2, tint: Color) {
        self.surface(false).cell(p, c, at, tint)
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
        self.tiles(s, Cell(0, 12), Cell(23, 12), alpha, false);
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
                _ if back && s.hero.ground => self.wield.retreat(),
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
}

#[cfg(test)]
mod touch_tests {
    use super::*;
    #[test]
    fn brace_requires_a_stable_landing_not_just_one_toe() {
        let mut s = Stage::with("######\n#.P..#\n######");
        s.hero.at = vec2(94., 0.);
        s.hero.v = vec2(0., 7.);
        let floor = Some((80., 4.));
        assert_eq!(brace(&s, floor), 4);
        s.map.set(Cell(3, 2), Tile::Air);
        s.hero.v.x = 2.;
        assert_eq!(brace(&s, floor), u8::MAX);
        s.map.set(Cell(3, 2), Tile::Plank);
        assert_eq!(brace(&s, floor), 4);
        s.hero.at.y = 80. - BODY.y + 1.;
        assert_eq!(brace(&s, floor), u8::MAX);
    }
    #[test]
    fn jump_flight_ignores_sideways_speed_and_does_not_replace_an_entry_fall() {
        let mut s = Stage::with("######\n#.P..#\n######");
        s.hero.ground = false;
        s.hero.v = vec2(0., 6.);
        assert!(!jump_flight(&s, true, false));
        for vx in [0., 0.5, -4.5, 4.5] {
            s.hero.v = vec2(vx, -12.);
            let mut started = jump_flight(&s, true, false);
            assert!(started);
            assert!(!jump_flight(&s, false, started));
            for vy in [-2., 0., 4., 11.] {
                s.hero.face = -s.hero.face;
                s.hero.v = vec2(-vx, vy);
                started = jump_flight(&s, true, started);
                assert!(started);
            }
            s.hero.ground = true;
            assert!(!jump_flight(&s, true, started));
            s.hero.ground = false;
        }
        s.hero.hurt = 50;
        s.hero.v.y = -5.;
        assert!(!jump_flight(&s, true, false));
    }

    #[test]
    fn a_running_landing_cannot_crouch_again_after_stopping() {
        for vx in [-4.5, 4.5, 0.3] {
            let consumed = recover(8, true, vx, true);
            assert_eq!(recover(consumed, true, 0., true), 0);
            assert_eq!(recover(8, false, vx, true), 8);
        }
        assert_eq!(recover(8, true, 0., true), 8);
    }

    #[test]
    fn analog_jitter_keeps_the_last_gait_until_a_deliberate_change() {
        let mut walk = true;
        for v in [1.81, 2.77, 2.53, 2.77, 2.53] {
            walk = keep_walk(v, walk);
            assert!(walk);
        }
        for v in [4.5, 2.53, 2.77, 2.53] {
            walk = keep_walk(v, walk);
            assert!(!walk);
        }
        assert!(keep_walk(2.05, walk));
    }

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
        let (_, trail, _) = cuts().next().unwrap();
        assert!(trail.at(-1.).1 < -30.);
        // 도시의 네 판정 틱. 검은 P4와 P6 사이에서 몸 뒤로 넘어간다.
        // 궤적은 42px/m, 손과 검끝은 1/100m 단위로 따로 반올림한 값이다.
        for palm in [3, 4, 6, 7] {
            let (point, depth) = trail.at((palm - 3) as f32);
            let [_, _, x, y] = crate::hook::cel_map::COMBOGRIP[palm];
            let dip = 0.24 * depth.min(0.).powi(2) / 42.;
            let tip = vec2(f32::from(x), f32::from(y)) * 0.42 + vec2(0., dip);
            assert!(point.distance(tip) < 0.5, "P{palm}: {point} vs {tip}");
            assert!(if palm < 6 { depth < -8. } else { depth > 10. });
        }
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
