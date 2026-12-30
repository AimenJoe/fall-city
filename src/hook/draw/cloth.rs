//! 목도리의 두 자락. 그림에 굽지 않고 목 뒤에 매달아 틱마다 움직인다.
//!
//! 모양은 리그의 `scarf.py`와 같다. 여덟 마디가 목에서 끝으로 굽이치고, 그 천을 같은
//! 빛과 색으로 점을 찍어 그린다. 다른 것은 처지는 각과 뻗는 쪽이 몸짓이 아니라 움직임을
//! 따라 이어진다는 것뿐이다. 규칙은 읽지도 바꾸지도 않는다.
use super::super::map::{Cell, Map, TILE};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

/// 그림의 1미터.
const METRE: f32 = 42.;
const JOINTS: usize = 8;
const ROWS: usize = JOINTS + 1;
/// 자락의 너비를 나누는 네 줄. 처음 띠는 접힌 곳, 끝 띠는 단이다.
const LANES: [f32; 4] = [-1., -0.78, 0.8, 1.];
/// 끝마디가 목의 움직임을 뒤늦게 따라오는 틱.
const LATE: usize = 7;
/// 천이 등에서 떨어져 있으려는 각.
const CLEAR: f32 = 0.7;
/// 돌아선 첫 틱에 천이 가 있는 각과, 넘어가는 동안 목 높이에 머무는 각.
const WHIP: f32 = 0.8;
const LEVEL: f32 = 0.22;
/// 등 뒤를 도는 동안 두 자락이 서로 벌어지는 각. 하나가 몸에 가릴 때 다른 하나는 옆에
/// 보여, 목도리가 통째로 사라지는 틱이 없다.
const APART: f32 = 0.5;
/// 얼굴 앞에 남은 끝이 처지는 각.
const DIP: f32 = 1.;
/// 되짚어 온 뒤 돌아설 때 천이 처지는 각과, 등 뒤로 미리 넘어가 있는 각.
const HUSH: f32 = 0.3;
const ROUND: f32 = 1.3;
/// 목에서 뒤로 뻗은 천의 길이.
const REACH: f32 = 50.;
/// 물러나는 동안 천이 뻗는 쪽. 몸 뒤를 돌아 가슴 앞으로 나온다.
const AHEAD: f32 = 0.4;
/// 그림 한 장의 한 변. 가장 긴 자락이 어느 쪽으로 뻗어도 들어온다.
const PAGE: usize = 136;
const INK: Vec3 = vec3(10., 18., 36.);
const LAMP: Vec3 = vec3(0.48, -0.38, 0.79);
const RED: [u32; 4] = [0x771528, 0xc92526, 0xff4825, 0xff8540];
const FOLD: [[u32; 4]; 2] = [[0x441628, 0x831629, 0xb51627, 0xef4231]; 2];
const HEM: [u32; 4] = [0x885134, 0xd39355, 0xffdc92, 0xffefc2];

type Sheet = [[Vec3; 4]; ROWS];

pub(super) struct Cloth {
    tails: Tails,
    page: Texture2D,
    loom: RefCell<Loom>,
}

/// 천이 매달린 자리와 둘레의 사정.
pub(super) struct Pull<'a> {
    pub neck: Vec2,
    pub face: f32,
    /// 몸통이 앞으로 기운 각. 뒤로 젖히면 음수다.
    pub lean: f32,
    pub map: &'a Map,
    pub still: bool,
    /// 보는 쪽을 둔 채 뒤로 빠르게 물러나는가. 천은 떠나온 앞쪽에 남는다.
    pub back: bool,
}

/// 보는 쪽을 오른쪽으로 놓고 잰 천. x는 앞, y는 화면 안쪽, z는 위다.
#[derive(Clone, Copy)]
pub(super) struct Tails {
    was: [Sheet; 2],
    now: [Sheet; 2],
    neck: Vec2,
    face: f32,
    hung: bool,
    /// 목에서 뻗는 쪽(위에서 본 각)과 처지는 각. 앞이 이번 틱이다.
    trail: [(f32, f32); LATE + 1],
    swing: f32,
    /// 목에서 엉덩이로 가는 각. 처지는 각과 같은 자로 잰다.
    spine: f32,
    wind: Vec2,
    wave: f32,
    /// 등 뒤가 좁으면 천이 화면 안쪽으로 돌아 접힌다.
    room: f32,
    /// 등 뒤가 막혀 아래로 늘어진 만큼.
    droop: f32,
    /// 막 돌아선 정도. 첫 틱에 1이고 곧 준다.
    horn: f32,
}

impl Default for Tails {
    fn default() -> Self {
        let none = [[[Vec3::ZERO; 4]; ROWS]; 2];
        Self {
            was: none,
            now: none,
            neck: Vec2::ZERO,
            face: 1.,
            hung: false,
            trail: [(PI, 0.2); LATE + 1],
            swing: 0.,
            spine: PI * 0.5,
            wind: Vec2::ZERO,
            wave: 0.,
            room: 1.,
            droop: 0.,
            horn: 0.,
        }
    }
}

impl Cloth {
    pub(super) fn new() -> Self {
        let page = Texture2D::from_image(&Image::gen_image_color(PAGE as u16, PAGE as u16, BLANK));
        // 몸의 그림과 같이 부드럽게 늘린다. 점이 몸보다 굵어 보이지 않는다.
        page.set_filter(FilterMode::Linear);
        Self {
            tails: Tails::default(),
            page,
            loom: RefCell::default(),
        }
    }
    pub(super) fn drop(&mut self) {
        self.tails.hung = false;
    }
    pub(super) fn tick(&mut self, p: &Pull) {
        self.tails.tick(p);
    }
    /// 이 틱의 천. 되짚어 갈 때 그때 모습 그대로 다시 입는다.
    pub(super) fn worn(&self) -> Tails {
        self.tails
    }
    /// 지난 천을 입는다. 벗은 다음 틱부터 거기서 이어 흐른다.
    pub(super) fn wear(&mut self, old: Tails) {
        self.tails = Tails {
            was: old.now,
            ..old
        };
    }
    /// 되짚어 온 몸이 돌아서기 앞에 들린 천을 가라앉힌다. 얼굴 앞으로 곧게 뻗은 채 돌면 선
    /// 하나로 보인다.
    pub(super) fn settle(&mut self) {
        self.tails.swing = 0.;
        for t in &mut self.tails.trail {
            *t = (t.0.min(PI - ROUND), t.1.max(HUSH));
        }
    }
    pub(super) fn neck(&self) -> Vec2 {
        self.tails.neck
    }
    /// 점 격자를 몸의 점과 나란히 놓는다. `neck`은 이번 장에 그리는 몸의 목이다. 몸짓은
    /// 틱 사이에서도 곧바로 바뀌므로, 지난 틱의 목과 섞으면 천이 허공에 뜬다.
    pub(super) fn draw(&self, foot: Vec2, neck: Vec2, alpha: f32, tint: Color) {
        let t = &self.tails;
        let corner = foot + (neck - foot).round() - Vec2::splat(PAGE as f32 * 0.5);
        let mut sheets = t.now;
        for (sheet, was) in sheets
            .iter_mut()
            .flatten()
            .flatten()
            .zip(t.was.iter().flatten().flatten())
        {
            *sheet = was.lerp(*sheet, alpha);
        }
        let mut loom = self.loom.borrow_mut();
        if loom.weave(&sheets, neck - corner, t.face) {
            self.page.update(&loom.image);
        }
        let whole = DrawTextureParams::default();
        draw_texture_ex(&self.page, corner.x, corner.y, tint, whole);
    }
}

impl Tails {
    /// 규칙의 한 틱.
    fn tick(&mut self, p: &Pull) {
        self.was = self.now;
        if p.still && self.hung {
            // 멈춘 첫 틱에 몸 그림이 바뀐다. 천은 흐르지 않고 목과 등만 따라간다.
            let moved = self.neck != p.neck;
            self.neck = p.neck;
            if moved && p.face == self.face {
                self.clear(p.lean);
                self.now = self.shape(p);
            }
            return;
        }
        let step = p.neck - self.neck;
        if !self.hung || step.length() > 80. {
            *self = Self {
                neck: p.neck,
                face: p.face,
                wave: self.wave,
                hung: true,
                ..Self::default()
            };
            self.now = self.shape(p);
            self.was = self.now;
            return;
        }
        self.neck = p.neck;
        self.horn *= 0.4;
        if p.face != self.face {
            // 몸이 돌면 천은 첫 틱부터 얼굴 앞을 떠나, 목 뒤를 돌아 등으로 간다.
            self.face = p.face;
            self.horn = 1.;
            for t in &mut self.trail {
                t.0 = (PI - t.0).max(WHIP);
            }
            for v in self.was.iter_mut().flatten().flatten() {
                v.x = -v.x;
            }
        }
        self.wind += (step.clamp_length_max(16.) - self.wind) * 0.3;
        let rush = (self.wind.length() / 7.).min(1.4);
        // 가만히 서면 바람이 잦아들어 더 처지고 느리게 흔들린다.
        let calm = (1. - self.wind.length() / 2.5).max(0.);
        self.wave = (self.wave + 0.09 + 0.17 * rush - 0.02 * calm) % (TAU * 100.);
        // 서면 조금 처지고, 달리면 들리고, 솟으면 끌려 내려가고, 떨어지면 날아오른다.
        let run = (self.wind.x.abs() / 6.).min(1.);
        let goal = 13. + 14. * calm - 20. * run - 4.4 * self.wind.y;
        let (yaw, pitch) = self.trail[0];
        self.swing = (self.swing + (goal.clamp(-46., 36.).to_radians() - pitch) * 0.075) * 0.7;
        let rear = if p.back { AHEAD } else { PI };
        let turn = (rear - yaw) * 0.42;
        let mut next = (yaw + turn.clamp(-0.85, 0.85), pitch + self.swing);
        if p.back {
            // 몸 뒤를 도는 동안 처진 채면 통째로 가린다. 목 높이로 들려 빨리 나온다.
            next = (
                yaw + (turn * 1.5).clamp(-1.3, 0.85),
                pitch + (-0.12 - pitch) * 0.35,
            );
        }
        self.trail.rotate_right(1);
        self.trail[0] = next;
        self.clear(p.lean);
        self.now = self.shape(p);
    }
    /// 등과 다리에 가리지 않게 몸에서 비켜난다. 거꾸로 돌면 등을 따라 함께 돈다.
    fn clear(&mut self, lean: f32) {
        self.spine += (PI * 0.5 - lean - self.spine + PI).rem_euclid(TAU) - PI;
        if self.spine < -PI {
            self.spine += TAU;
            for t in &mut self.trail {
                t.1 += TAU;
            }
        }
        for t in &mut self.trail {
            let over = (t.1 - self.spine + CLEAR).max(0.);
            t.1 -= over * (0.4 + over).min(0.88);
        }
    }
    /// 여덟 마디를 목에서부터 잇는다. `scarf.py`의 `flutter`와 같은 굽이다.
    fn shape(&mut self, p: &Pull) -> [Sheet; 2] {
        // 등 뒤가 막히면 접히지 않고 아래로 늘어진다. 목에서 뒤로 빈 거리를 잰다.
        let free = (1..=8)
            .take_while(|i| {
                let x = -p.face * REACH * *i as f32 / 8.;
                !p.map.get(Cell::at(p.neck + vec2(x, 0.))).blocks()
            })
            .count() as f32
            / 8.;
        self.droop += (1. - free - self.droop) * 0.3;
        let mut out = [[[Vec3::ZERO; 4]; ROWS]; 2];
        for (k, sheet) in out.iter_mut().enumerate() {
            let c = k as f32;
            let len = 0.154 - 0.02 * c;
            let mut at = vec3(0., 0.045 * c, 0.);
            for (i, row) in sheet.iter_mut().enumerate() {
                let n = i.min(JOINTS - 1);
                let u = n as f32 / (JOINTS - 1) as f32;
                let past = |late: f32| {
                    let (a, b) = (self.trail[late as usize], self.trail[late.ceil() as usize]);
                    let t = late.fract();
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                };
                // 돌아설 때는 처질 때보다 빨리 따라온다. 얼굴 앞에 남지 않는다.
                let yaw = past(u * 2.5).0;
                let yaw = yaw + APART * (1. - 2. * c) * yaw.sin().max(0.);
                // 머리 위로 뜨면 투구 위에 뭉쳐 보인다. 목 높이에서 몸 뒤로 돈다.
                let pitch = past(u * LATE as f32).1;
                let deep = yaw.sin().max(0.);
                let pitch = pitch + (LEVEL - pitch) * 0.95 * deep;
                // 막 돌아선 첫 틱에 얼굴 앞에 남은 끝은 곧게 뻗지 않고 처진다.
                let pitch = pitch + DIP * u * self.horn * yaw.cos().max(0.);
                // 화면 안쪽을 지나는 마디는 굽이도 죽여, 끝이 직각으로 꺾여 보이지 않는다.
                let flat = 1. - 0.9 * deep;
                let down = (PI * 0.5 - pitch + PI).rem_euclid(TAU) - PI;
                let pitch = pitch + down * self.droop;
                let wave = self.wave - (4.3 - 0.62 * c) * u - 0.83 * c;
                let bend = 13. * c
                    + 12. * u
                    + 30. * (0.26 + 0.87 * u) * wave.sin() * (1. - 0.7 * self.droop)
                    + 8. * u * (2. * wave + 0.64 * c).sin();
                let turn =
                    Mat3::from_rotation_z(yaw - (2. + 11. * c - 6. * u * wave.cos()).to_radians())
                        * Mat3::from_rotation_y(pitch + bend.to_radians() * flat)
                        * Mat3::from_rotation_x((31. * u * (wave + 0.8).sin()).to_radians());
                // 안쪽을 지나는 마디는 좁아져, 막 돌아 나온 짧은 자락도 끝이 뾰족하다.
                let wide =
                    (0.068 - 0.024 * c) * (1. - 0.38 * (i as f32 / 8.).powi(3)) * (1. - 0.6 * deep);
                for (v, w) in row.iter_mut().zip(LANES) {
                    let x = if i == JOINTS { len + 0.053 * w } else { 0. };
                    *v = at + turn * vec3(x, 0.016 * w * w, wide * w);
                }
                at += turn * vec3(len, 0., 0.);
            }
        }
        self.fit(p, &mut out);
        out
    }
    /// 벽에 닿으면 등 뒤로 접히고, 바닥에는 얹힌다.
    fn fit(&mut self, p: &Pull, sheets: &mut [Sheet; 2]) {
        let blocked = |at: Vec2| p.map.get(Cell::at(at)).blocks();
        let place = |v: Vec3, room: f32| p.neck + vec2(v.x * p.face * room, -v.z) * METRE;
        let mut goal = 1f32;
        for v in sheets.iter().flatten().flatten() {
            // 목 높이에서 옆으로 막힌 만큼만 본다. 위아래로 막힌 것은 아래에서 다룬다.
            let far = v.x * p.face * METRE;
            let hit = (1..=8).find(|i| blocked(p.neck + vec2(far * *i as f32 / 8., 0.)));
            if let Some(i) = hit {
                goal = goal.min((i - 1) as f32 / 8.);
            }
        }
        self.room += (goal.max(0.12) - self.room) * if goal < self.room { 0.6 } else { 0.2 };
        for sheet in sheets.iter_mut() {
            self.rest(p, sheet);
        }
        for v in sheets.iter_mut().flatten().flatten() {
            let at = place(*v, self.room);
            v.x *= self.room;
            if blocked(at) {
                let top = Cell::at(at).1 as f32 * TILE;
                let y = if at.y > p.neck.y {
                    top - 0.5
                } else {
                    top + TILE + 0.5
                };
                if (y - at.y).abs() < TILE * 0.8 && !blocked(vec2(at.x, y)) {
                    v.z = (p.neck.y - y) / METRE;
                } else {
                    v.x *= 0.3;
                }
            }
        }
    }
    /// 턱에 걸친 자락은 마디째 얹힌다. 얹힌 마디까지는 목에서 곧게 이어져, 벽 앞의 틈으로
    /// 처지며 접히지 않는다.
    fn rest(&self, p: &Pull, sheet: &mut Sheet) {
        let blocked = |at: Vec2| p.map.get(Cell::at(at)).blocks();
        let spot = |v: &Vec3| p.neck + vec2(v.x * p.face * self.room, -v.z) * METRE;
        let low = |row: &[Vec3; 4]| row.iter().map(|v| spot(v).y).fold(f32::MIN, f32::max);
        // 이 마디가 얹힐 턱의 높이.
        let ledge = |row: &[Vec3; 4]| {
            row.iter()
                .map(spot)
                .filter(|at| at.y > p.neck.y && blocked(*at))
                .map(|at| (at, Cell::at(at).1 as f32 * TILE - 0.5))
                .filter(|(at, top)| at.y - top < TILE * 0.8 && !blocked(vec2(at.x, *top)))
                .map(|(_, top)| top)
                .reduce(f32::min)
        };
        let Some((first, top)) = (1..ROWS).find_map(|i| ledge(&sheet[i]).map(|y| (i, y))) else {
            return;
        };
        let start = low(&sheet[0]);
        for (i, row) in sheet.iter_mut().enumerate().skip(1) {
            let limit = if i < first {
                // 늘어진 천처럼 가운데가 조금 처진다.
                let k = i as f32 / first as f32;
                start + (top - start) * k + 3. * (k * PI).sin()
            } else {
                match ledge(row) {
                    Some(y) => y,
                    None => continue,
                }
            };
            let deep = low(row);
            if deep <= limit {
                continue;
            }
            for v in row.iter_mut() {
                // 누운 천은 옆에서 얇아 보이지만 실처럼 되지는 않는다.
                let y = limit - (deep - spot(v).y) * if i < first { 1. } else { 0.6 };
                v.z = (p.neck.y - y) / METRE;
            }
        }
    }
}

/// 천을 칠하는 자리. 장마다 새로 만들지 않고, 앞 장에서 칠한 네모만 지우고 다시 쓴다.
struct Loom {
    /// 두 배로 잘게 칠한 점의 깊이와 색.
    fine: Vec<(f32, u32)>,
    /// 줄인 점이 덮인 만큼과 색.
    cover: Vec<f32>,
    color: Vec<Vec3>,
    /// 외곽선을 만들 때 가로로 먼저 넓힌 것.
    wide: Vec<[f32; 2]>,
    image: Image,
    /// 앞 장에서 칠한 네모(왼쪽, 위, 오른쪽, 아래)와 그때의 천.
    dirty: Option<[usize; 4]>,
    last: Option<([Sheet; 2], Vec2, f32)>,
}
const FINE: usize = PAGE * 2;
const NONE: (f32, u32) = (f32::MAX, 0);
impl Default for Loom {
    fn default() -> Self {
        Self {
            fine: vec![NONE; FINE * FINE],
            cover: vec![0.; PAGE * PAGE],
            color: vec![Vec3::ZERO; PAGE * PAGE],
            wide: vec![[0.; 2]; PAGE * PAGE],
            image: Image::gen_image_color(PAGE as u16, PAGE as u16, BLANK),
            dirty: None,
            last: None,
        }
    }
}
/// 자락의 길이와 세 띠의 너비를 나누는 점의 수. 잘게 칠한 점이 비지 않는 만큼이다.
const LONG: usize = 200;
const WIDE: [usize; 3] = [2, 11, 2];

impl Loom {
    /// 천을 두 배로 잘게 칠했다가 줄이고, 몸 그림과 같은 외곽선을 두른다. 앞 장과
    /// 같은 천이면 손대지 않고 거짓을 낸다.
    fn weave(&mut self, sheets: &[Sheet; 2], neck: Vec2, face: f32) -> bool {
        let now = Some((*sheets, neck, face));
        if self.last == now {
            return false;
        }
        self.last = now;
        if let Some([x0, y0, x1, y1]) = self.dirty.take() {
            for y in y0..=y1 {
                let (a, b) = (y * PAGE + x0, y * PAGE + x1);
                self.cover[a..=b].fill(0.);
                self.image.bytes[a * 4..b * 4 + 4].fill(0);
                for y in [y * 2, y * 2 + 1] {
                    self.fine[y * FINE + x0 * 2..=y * FINE + x1 * 2 + 1].fill(NONE);
                }
            }
        }
        let (mut lo, mut hi) = (Vec2::splat(FINE as f32), Vec2::ZERO);
        for (k, sheet) in sheets.iter().enumerate() {
            self.dye(sheet, k, neck, face, &mut lo, &mut hi);
        }
        if lo.x > hi.x {
            return true;
        }
        let (x0, y0) = (lo.x as usize / 2 - 2, lo.y as usize / 2 - 2);
        let (x1, y1) = (hi.x as usize / 2 + 2, hi.y as usize / 2 + 2);
        self.dirty = Some([x0, y0, x1, y1]);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let mut sum = Vec3::ZERO;
                let mut cover = 0.;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = self.fine[(y * 2 + dy) * FINE + x * 2 + dx].1;
                    if c != 0 {
                        let part = |s: u32| (c >> s & 255) as f32;
                        sum += vec3(part(16), part(8), part(0));
                        cover += 0.25;
                    }
                }
                self.cover[y * PAGE + x] = cover;
                self.color[y * PAGE + x] = sum * 0.25;
            }
        }
        self.outline([x0, y0, x1, y1]);
        true
    }
    /// 한 자락을 두 배로 잘게 칠한다.
    fn dye(
        &mut self,
        sheet: &Sheet,
        k: usize,
        neck: Vec2,
        face: f32,
        lo: &mut Vec2,
        hi: &mut Vec2,
    ) {
        // 마디 사이는 매끈한 곡선이다.
        let row = |s: f32| -> [(Vec3, Vec3); 4] {
            let i = (s.floor() as i32).clamp(0, JOINTS as i32 - 1);
            let t = s - i as f32;
            let at = |j: i32, w: usize| -> Vec3 {
                match i + j {
                    -1 => sheet[0][w] * 2. - sheet[1][w],
                    9 => sheet[8][w] * 2. - sheet[7][w],
                    n => sheet[n as usize][w],
                }
            };
            let (r, t2, t3) = (1. - t, t * t, t * t * t);
            std::array::from_fn(|w| {
                let (a, b, c, d) = (at(-1, w), at(0, w), at(1, w), at(2, w));
                let p = (a * r * r * r
                    + b * (3. * t3 - 6. * t2 + 4.)
                    + c * (-3. * t3 + 3. * t2 + 3. * t + 1.)
                    + d * t3)
                    / 6.;
                // 이 곡선의 기울기.
                let v = -a * r * r + b * (3. * t2 - 4. * t) + c * (1. + 2. * t - 3. * t2) + d * t2;
                (p, v)
            })
        };
        for i in 0..=LONG {
            let s = i as f32 / LONG as f32 * JOINTS as f32;
            let lane = row(s);
            let across = (lane[3].0 - lane[0].0).normalize_or_zero();
            for j in 0..3 {
                let ramp = match j {
                    1 if k == 0 && (6.6..7.45).contains(&s) => &HEM,
                    0 => &FOLD[k],
                    2 if s >= 6.2 => &HEM,
                    _ => &RED,
                };
                let (a, b) = (lane[j], lane[j + 1]);
                let face_on = across.cross((a.1 + b.1) * 0.5).normalize_or_zero();
                for n in 0..WIDE[j] {
                    let t = (n as f32 + 0.5) / WIDE[j] as f32;
                    let p = a.0.lerp(b.0, t);
                    // 폭을 따라 조금 우묵해서 빛이 띠로 나뉜다.
                    let w = LANES[j] + (LANES[j + 1] - LANES[j]) * t;
                    let mut up = across * 0.47 * w - face_on;
                    if up.y > 0. {
                        up = -up;
                    }
                    let light = up.dot(LAMP) / (1. + 0.2209 * w * w).sqrt();
                    let shade = [0.12, 0.46, 0.84].iter().filter(|x| light >= **x).count();
                    let at = (neck + vec2(p.x * face, -p.z) * METRE) * 2.;
                    if at.min_element() < 10. || at.max_element() > FINE as f32 - 11. {
                        continue;
                    }
                    (*lo, *hi) = (lo.min(at), hi.max(at));
                    let slot = &mut self.fine[at.y as usize * FINE + at.x as usize];
                    if p.y < slot.0 {
                        *slot = (p.y, ramp[shade] | 0xff00_0000);
                    }
                }
            }
        }
    }
    /// `pack.py`의 `silhouette`과 같다. 한 점은 짙게, 그 밖의 한 점은 옅게.
    fn outline(&mut self, [x0, y0, x1, y1]: [usize; 4]) {
        for y in y0 - 2..=y1 + 2 {
            for x in x0..=x1 {
                let solid = |x: usize| {
                    let a = self.cover[y * PAGE + x];
                    if a < 0.19 {
                        0.
                    } else {
                        (a * 2.).min(1.)
                    }
                };
                let near = solid(x - 1).max(solid(x)).max(solid(x + 1));
                self.wide[y * PAGE + x] = [near, near.max(solid(x - 2)).max(solid(x + 2))];
            }
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let widest = |r: usize| {
                    (y - r..=y + r)
                        .map(|y| self.wide[y * PAGE + x][r - 1])
                        .fold(0f32, f32::max)
                };
                let ink = (widest(1) * 0.71 + widest(2) * 0.29) * 0.86;
                let a = self.cover[y * PAGE + x];
                let whole = a + ink * (1. - a);
                if whole < 0.01 {
                    continue;
                }
                let c = (self.color[y * PAGE + x] + INK * ink * (1. - a)) / whole;
                let i = (y * PAGE + x) * 4;
                self.image.bytes[i..i + 4].copy_from_slice(&[
                    c.x as u8,
                    c.y as u8,
                    c.z as u8,
                    (whole * 255.) as u8,
                ]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{Input, Stage, BODY};
    fn pull(s: &Stage) -> Pull<'_> {
        Pull {
            neck: s.hero.at + vec2(BODY.x * 0.5 - 6. * s.hero.face, 8.),
            face: s.hero.face,
            lean: 0.,
            map: &s.map,
            still: s.freeze > 0,
            back: false,
        }
    }
    fn knots(t: &Tails) -> impl Iterator<Item = Vec2> + '_ {
        t.now.iter().flatten().map(|row| {
            let v = (row[1] + row[2]) * 0.5;
            t.neck + vec2(v.x * t.face, -v.z) * METRE
        })
    }
    /// 실제 구간을 마구 누비며, 천이 튀거나 늘어나거나 벽을 뚫는지 본다.
    #[test]
    fn the_cloth_flows_behind_the_back_and_stays_out_of_walls() {
        let (mut s, mut cloth) = (Stage::new(), Tails::default());
        let mut seed = 7u32;
        let mut roll = move |n: u32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) % n
        };
        let (mut stick, mut held) = (Vec2::ZERO, 0);
        let (mut far, mut inside, mut all) = (0f32, 0, 0);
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
            let (before, hung, wave) = (cloth.now, cloth.neck, cloth.wave);
            cloth.tick(&pull(&s));
            // 멈춘 동안 천은 흐르지 않고, 목에서 떨어지지도 않는다.
            assert_eq!(cloth.neck, pull(&s).neck);
            if s.freeze > 0 {
                assert_eq!(wave, cloth.wave);
                assert!(hung != cloth.neck || before == cloth.now);
            }
            for at in knots(&cloth) {
                far = far.max((at - cloth.neck).length());
                inside += i32::from(s.map.get(Cell::at(at)).blocks());
                all += 1;
            }
        }
        assert!(far < 62., "{far}");
        assert!(inside * 200 < all, "{inside} / {all}");
    }
    #[test]
    fn the_painted_cloth_has_no_holes_and_repaints_only_when_it_moves() {
        // 넓은 곳에서 흔들릴 때와, 벽을 등지고 늘어질 때.
        for (room, sway, most) in [
            ("######\n#....#\n#....#\n#....#\n#..P.#\n######", 1., 60),
            ("######\n#....#\n#....#\n##...#\n##P..#\n######", 0., 24),
        ] {
            let s = Stage::with(room);
            let (mut cloth, mut loom) = (Tails::default(), Loom::default());
            let mut holes = 0;
            for t in 0..240 {
                let mut p = pull(&s);
                p.neck += vec2((t as f32 * 0.21).sin() * 9., (t as f32 * 0.13).cos() * 12.) * sway;
                if sway > 0. {
                    p.face = if t / 50 % 2 == 0 { 1. } else { -1. };
                }
                cloth.tick(&p);
                let mid = Vec2::splat(PAGE as f32 * 0.5);
                let anew = loom.weave(&cloth.now, mid, cloth.face);
                assert!(anew || sway == 0., "{t}");
                assert!(!loom.weave(&cloth.now, mid, cloth.face), "{t}");
                let at = |x: usize, y: usize| loom.cover[y * PAGE + x];
                for y in 1..PAGE - 1 {
                    for x in 1..PAGE - 1 {
                        let round = [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)];
                        holes += i32::from(at(x, y) < 0.9 && round.iter().all(|a| *a > 0.9));
                    }
                }
            }
            assert!(holes < most, "{holes} {sway}");
        }
    }
    #[test]
    fn the_cloth_hangs_down_when_a_wall_is_close_behind() {
        let s = Stage::with("######\n#....#\n#....#\n##...#\n##P..#\n######");
        let mut cloth = Tails::default();
        for _ in 0..60 {
            cloth.tick(&pull(&s));
        }
        let end = (cloth.now[0][7][1] + cloth.now[0][7][2]) * 0.5;
        assert!(-end.z > 0.7 && -end.z > end.x.abs() * 2., "{end}");
    }
    #[test]
    fn a_turn_carries_the_cloth_over_within_seven_ticks() {
        let mut s = Stage::with("######\n#....#\n#....#\n#..P.#\n######");
        let mut cloth = Tails::default();
        for _ in 0..40 {
            cloth.tick(&pull(&s));
        }
        let tip = |c: &Tails| (c.now[0][7][1].x + c.now[0][7][2].x) * 0.5;
        assert!(tip(&cloth) < -0.7);
        s.hero.face = -s.hero.face;
        let mut last = -tip(&cloth);
        for t in 1..=12 {
            cloth.tick(&pull(&s));
            assert!((tip(&cloth) - last).abs() < 0.8, "{t}");
            last = tip(&cloth);
            assert!(t < 7 || last < -0.4, "{t} {last}");
        }
    }
    #[test]
    fn a_turning_cloth_is_never_wholly_hidden_behind_the_body() {
        for fall in [0., 9.] {
            let s = Stage::with(
                &("####################\n".to_string()
                    + &"#..................#\n".repeat(30)
                    + "#.........P........#\n####################"),
            );
            let mut cloth = Tails::default();
            let mut p = pull(&s);
            p.neck.y -= 1000.;
            for t in 0..64 {
                p.neck.y += fall;
                if t >= 40 && t % 12 == 4 {
                    p.face = -p.face;
                }
                cloth.tick(&p);
                // 어깨 너비보다 바깥에 나온 가장 먼 마디.
                let out = cloth.now.iter().flatten().map(|r| r[1].x.abs());
                let out = out.fold(0f32, f32::max);
                assert!(t < 10 || out > 0.45, "{fall} {t} {out}");
            }
        }
    }
    #[test]
    fn a_somersault_carries_the_cloth_round_behind_the_back() {
        let s = Stage::with("######\n#....#\n#....#\n#....#\n#..P.#\n######");
        let mut cloth = Tails::default();
        for _ in 0..40 {
            cloth.tick(&pull(&s));
        }
        for t in 1..=30 {
            let mut p = pull(&s);
            p.neck.y -= 60.;
            p.lean = (t as f32 / 8.).min(1.) * TAU;
            cloth.tick(&p);
            let bare = cloth.spine - cloth.trail[2].1;
            assert!(bare > 0. && bare < PI * 1.2, "{t} {bare}");
        }
        assert!((cloth.trail[0].1 - 13f32.to_radians()).abs() < 0.4);
    }
}
