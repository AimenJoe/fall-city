//! 갈고리 구간을 그린다. 규칙은 바꾸지 않고 읽기만 한다.
use super::{
    foe::{Foe, Kind, Mood},
    map::{Cell, Tile, TILE},
    sheet, Event, Mark, Rope, Stage, BODY, HP, T,
};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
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
/// 건물 안쪽 벽이 보이는 칸(왼쪽, 위, 오른쪽, 아래).
const INSIDE: [(i32, i32, i32, i32); 2] = [(31, 22, 56, 32), (19, 12, 38, 18)];
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Chunk,
    Spark,
    Dust,
    Ring,
}
#[derive(Clone, Copy)]
struct Bit {
    at: Vec2,
    v: Vec2,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
    look: Look,
    turn: f32,
}
const STRIDE: f32 = 88.;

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
// Quadratic blade paths in hero-local coordinates. The horizontal strike
// crosses the first contact pose 35 units above the planted soles.
fn edge(chain: u8, face: f32, t: f32) -> Vec2 {
    let (start, control, end) = match chain {
        2 => (vec2(22., 26.), vec2(91., 24.), vec2(66., -64.)),
        3 => (vec2(0., -76.), vec2(92., -59.), vec2(76., 30.)),
        _ => (vec2(-32., -4.), vec2(32., -4.), vec2(87., -4.)),
    };
    let point = start.lerp(control, t).lerp(control.lerp(end, t), t);
    vec2(point.x * face, point.y)
}

fn ground_cut(mid: Vec2, chain: u8, face: f32, k: f32, rush: bool) {
    let (contact, width) = match chain {
        2 => (0.48, 10.),
        3 => (0.84, 14.),
        _ => (1., 6.),
    };
    let head = contact + (1. - contact) * (k * 3.).min(1.);
    let tail = if chain <= 1 { k } else { k * k };
    let light = 1. - k * k;
    let color = if rush { HOT } else { PALE };
    // Shared cross sections keep the white edge and ember trail joined.
    let section = |u: f32| {
        let t = tail + (head - tail) * u;
        let p = mid + edge(chain, face, t);
        let tangent = edge(chain, face, t + 0.01) - edge(chain, face, t - 0.01);
        let normal = tangent.normalize_or_zero().perp() * face;
        let half = normal * (width * (4. * u * (1. - u)).sqrt() * light);
        [p - half, p + half, p + half * 1.7]
    };
    let mut a = section(0.);
    for i in 1..=24 {
        let b = section(i as f32 / 24.);
        for (j, c) in [fade(color, 0.95 * light), fade(THREAD, 0.72 * light)]
            .into_iter()
            .enumerate()
        {
            draw_triangle(a[j], b[j], a[j + 1], c);
            draw_triangle(a[j + 1], b[j], b[j + 1], c);
        }
        draw_line(a[0].x, a[0].y, b[0].x, b[0].y, 2., fade(WHITE, light));
        a = b;
    }
}

// One sampled pose per simulation tick. A hit stop repeats the same
// cell, and a buffered link replaces the recovery immediately.
fn palm_frame(chain: u8, age: u8) -> Option<usize> {
    (chain == 1 && age < 17).then_some(age as usize)
}

fn followup_frame(chain: u8, age: u8) -> Option<usize> {
    match chain {
        2 if age < 17 => Some(age as usize),
        3 if age < 24 => Some(17 + age as usize),
        _ => None,
    }
}

fn slash_cell(age: u8) -> usize {
    if age < T.windup {
        24 + age as usize * 3 / T.windup as usize
    } else if age < T.windup + T.active {
        27
    } else {
        28 + usize::from(age - T.windup - T.active >= 3)
    }
}
fn chain_cell(chain: u8, age: u8) -> usize {
    match chain {
        2 => {
            30 + match age {
                0 => 0,
                1 => 1,
                2..=3 => 2,
                4..=6 => 3,
                7..=9 => 4,
                _ => 5,
            }
        }
        3 => {
            36 + match age {
                0..=2 => 0,
                3..=5 => 1,
                6..=7 => 2,
                8..=13 => 3,
                14..=18 => 4,
                _ => 5,
            }
        }
        _ => slash_cell(age),
    }
}
fn painted_cell(index: usize, legs: u8) -> usize {
    match index {
        0..=31 => 12,
        32..=63 => (index - 32) * 12 / 32,
        64..=77 => 14,
        78..=89 => 15,
        90..=93 => 13,
        94..=95 => 12,
        _ => 18 + legs as usize,
    }
}

pub struct Show {
    // Keep one costume resident. The original hero remains a control for comparison.
    costume: usize,
    clamp: Texture2D,
    cels: Texture2D,
    palm: Texture2D,
    followups: Texture2D,
    impact: Option<(Vec2, u8)>,
    sprite: Option<(Texture2D, Texture2D)>,
    travel: f32,
    legs: SwingLegs,
    idle: u32,
    landing: u8,
    grabbing: u8,
    recoil: u8,

    /// 원본과 반으로 줄인 것. 화면이 성기면 줄인 쪽이 덜 지글거린다.
    art: [Texture2D; 2],
    bits: Vec<Bit>,
    cam: Vec2,
    cam_was: Vec2,
    zoom: f32,
    shake: f32,
    stride: f32,
    squash: f32,
    lean: f32,
    pub time: u32,
    pub cheer: u16,
    seed: u32,
    pub touch: bool,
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
fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}
fn mix(a: Vec2, b: Vec2, k: f32) -> Vec2 {
    a + (b - a) * k
}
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
        let cam = s.hero.at + BODY * 0.5;
        Self {
            costume: 5,
            followups: Texture2D::from_file_with_format(
                include_bytes!("../../assets/hook/followups.png"),
                Some(ImageFormat::Png),
            ),
            palm: Texture2D::from_file_with_format(
                include_bytes!("../../assets/hook/palm.png"),
                Some(ImageFormat::Png),
            ),
            cels: Texture2D::from_file_with_format(
                include_bytes!("../../assets/hook/cels.png"),
                Some(ImageFormat::Png),
            ),
            clamp: Texture2D::from_file_with_format(
                include_bytes!("../../assets/hook/clamp.png"),
                Some(ImageFormat::Png),
            ),
            impact: None,
            sprite: None,
            travel: 0.,
            legs: SwingLegs::default(),
            idle: 0,
            landing: 0,
            grabbing: 0,
            recoil: 0,
            art,
            bits: vec![],
            cam,
            cam_was: cam,
            zoom: 1.,
            shake: 0.,
            stride: 0.,
            squash: 0.,
            lean: 0.,
            time: 0,
            cheer: 0,
            seed: 1,
            touch: false,
        }
    }
    pub fn select(&mut self, index: usize) {
        if self.costume == index {
            return;
        }
        let reuse = self.costume <= 1 && index <= 1;
        self.costume = index;
        if reuse {
            return;
        }
        let index = index.saturating_sub(1);
        let sheets: [&[u8]; 4] = [
            include_bytes!("../../assets/hook/action.png"),
            include_bytes!("../../assets/hook/guide.png"),
            include_bytes!("../../assets/hook/lamp.png"),
            include_bytes!("../../assets/hook/sail.png"),
        ];
        let carry: [&[u8]; 4] = [
            include_bytes!("../../assets/hook/action-carry.png"),
            include_bytes!("../../assets/hook/guide-carry.png"),
            include_bytes!("../../assets/hook/lamp-carry.png"),
            include_bytes!("../../assets/hook/sail-carry.png"),
        ];
        let load = |png: &[u8]| {
            let tex = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
            tex.set_filter(FilterMode::Linear);
            tex
        };
        self.sprite = sheets.get(index).map(|png| (load(png), load(carry[index])));
    }
    pub fn reset(&mut self, s: &Stage) {
        self.travel = 0.;
        self.legs = SwingLegs::default();
        self.idle = 0;
        self.time = 0;
        self.lean = 0.;
        self.squash = 0.;
        self.landing = 0;
        self.grabbing = 0;
        self.recoil = 0;
        self.bits.clear();
        self.impact = None;
        self.cam = s.hero.at + BODY * 0.5;
        self.cam_was = self.cam;
        self.zoom = 1.;
        self.shake = 0.;
        self.cheer = 0;
    }
    fn rnd(&mut self, a: f32, b: f32) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        a + (b - a) * (self.seed >> 8) as f32 / 16_777_216.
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
        for _ in 0..n {
            if self.bits.len() > 420 {
                self.bits.remove(0);
            }
            let d = Vec2::from_angle(self.rnd(0., TAU)) * self.rnd(0.25, 1.) * speed;
            let bit = Bit {
                at: at + d * 0.8,
                v: d + if look == Look::Chunk {
                    vec2(0., -speed * 0.35)
                } else {
                    Vec2::ZERO
                },
                age: 0.,
                life: life * self.rnd(0.7, 1.2),
                size: size * self.rnd(0.6, 1.25),
                color,
                look,
                turn: self.rnd(0., TAU),
            };
            self.bits.push(bit);
        }
    }
    fn ring(&mut self, at: Vec2, size: f32, color: Color, life: f32) {
        self.bits.push(Bit {
            at,
            v: Vec2::ZERO,
            age: 0.,
            life,
            size,
            color,
            look: Look::Ring,
            turn: 0.,
        });
    }
    fn jolt(&mut self, n: f32) {
        self.shake = (self.shake + n).min(1.);
    }
    pub fn feel(&mut self, e: Event) {
        let brick = color_u8!(186, 116, 84, 255);
        let stone = color_u8!(150, 170, 180, 255);
        match e {
            Event::Stick(p) => {
                self.spray(p, 7, 6., 9., HOT, Look::Spark, 14.);
                self.ring(p, 26., PALE, 12.);
                self.jolt(0.12);
            }
            Event::Miss(p) => self.spray(p, 3, 2.5, 7., stone, Look::Dust, 14.),
            Event::Release(p) => self.spray(p, 5, 3., 7., PALE, Look::Dust, 16.),
            Event::Jump(p) => {
                self.squash = -0.22;
                self.spray(p, 5, 2.4, 9., stone, Look::Dust, 18.);
            }
            Event::Land(p, v) => {
                self.landing = 9;
                self.squash = (v / 40.).min(0.34);
                let n = (v / 2.) as usize;
                self.spray(p, n, 3. + v * 0.16, 10., stone, Look::Dust, 22.);
                if v > 13. {
                    self.jolt(0.2);
                }
            }
            Event::Bump(p) => {
                self.spray(p, 6, 4., 9., stone, Look::Dust, 18.);
                self.jolt(0.14);
            }
            Event::Hit(p, hard) => {
                self.impact = Some((p, if hard { 8 } else { 6 }));
                let (n, s) = if hard { (16, 12.) } else { (8, 8.) };
                self.spray(p, n, s, 13., HOT, Look::Spark, 16.);
                self.ring(p, if hard { 64. } else { 38. }, PALE, 12.);
                self.jolt(if hard { 0.48 } else { 0.31 });
            }
            Event::Clang(p) => {
                self.spray(p, 14, 9., 14., PALE, Look::Spark, 14.);
                self.jolt(0.22);
            }
            Event::Grab(p) => {
                self.grabbing = 12;
                self.ring(p, 44., PALE, 12.);
                self.squash = 0.14;
            }
            Event::Throw(p) => {
                self.spray(p, 7, 5., 9., PALE, Look::Dust, 14.);
                self.jolt(0.16);
            }
            Event::Hurt(p) => {
                self.recoil = 12;
                self.spray(p, 14, 8., 12., THREAD, Look::Spark, 20.);
                self.ring(p, 60., THREAD, 16.);
                self.jolt(0.5);
            }
            Event::Slam(p) => {
                self.spray(p, 16, 9., 13., HOT, Look::Spark, 18.);
                self.spray(p, 12, 6., 14., stone, Look::Dust, 30.);
                self.ring(p, 120., HOT, 16.);
                self.jolt(0.45);
            }
            Event::Smash(p) => {
                self.spray(p, 18, 12., 15., HOT, Look::Spark, 18.);
                self.ring(p, 90., PALE, 14.);
                self.jolt(0.5);
            }
            Event::Burst(p, big) => {
                let n = if big { 3 } else { 1 };
                let wood = color_u8!(226, 190, 146, 255);
                self.spray(p, 8 * n, 9., 11., wood, Look::Chunk, 46.);
                self.spray(p, 8 * n, 8., 9., BRASS, Look::Chunk, 50.);
                self.spray(p, 8 * n, 5., 22., stone, Look::Dust, 30.);
                self.ring(p, 80. * n as f32, PALE, 18.);
                self.jolt(if big { 0.9 } else { 0.35 });
            }
            Event::Brick(p) => {
                self.spray(p, 6, 6., 13., brick, Look::Chunk, 44.);
                self.spray(p, 2, 3., 22., brick, Look::Dust, 26.);
                self.jolt(0.07);
            }
            Event::Crack(p) => {
                self.spray(p, 9, 7., 13., PALE, Look::Chunk, 50.);
                self.spray(p, 3, 3., 24., stone, Look::Dust, 34.);
                self.jolt(0.16);
            }
            Event::Crash(p, k) => {
                for x in [-150., -75., 0., 75., 150.] {
                    let q = p + vec2(x, 0.);
                    self.spray(q, (9. * k) as usize, 8., 15., stone, Look::Chunk, 50.);
                    self.spray(q, (9. * k) as usize, 7., 30., stone, Look::Dust, 44.);
                }
                self.jolt(k);
            }
            Event::Bell(p) => {
                for i in 0..3 {
                    self.ring(p, 110. + 90. * i as f32, HOT, 26. + 12. * i as f32);
                }
                self.spray(p, 22, 9., 14., HOT, Look::Spark, 34.);
                self.jolt(0.3);
            }
            Event::Wake(p) => self.ring(p, 80., PALE, 20.),
            Event::Win => self.cheer = 300,
            Event::Shoot | Event::Slash | Event::Tell(_) => {}
        }
    }
    /// 규칙의 틱마다 한 번. 멈춘 동안에도 흔들림과 조각은 흐른다.
    pub fn tick(&mut self, s: &Stage) {
        self.time = self.time.wrapping_add(1);
        self.impact = self
            .impact
            .and_then(|(at, n)| (n > 1).then_some((at, n - 1)));
        self.cheer = self.cheer.saturating_sub(1);
        self.shake = (self.shake - 0.035).max(0.);
        self.squash *= 0.82;
        self.grabbing = self.grabbing.saturating_sub(1);
        self.landing = if s.hero.ground {
            self.landing.saturating_sub(1)
        } else {
            0
        };
        self.recoil = self.recoil.saturating_sub(1);
        let h = &s.hero;
        if h.ground {
            self.travel = (self.travel + (h.at.x - h.was.x).abs()) % STRIDE;
            self.stride = (self.stride + h.v.x.abs()) % 148.;
        }
        self.idle = if h.ground
            && h.v.x.abs() <= 0.8
            && h.swing.is_none()
            && h.holding.is_none()
            && !s.hanging()
        {
            (self.idle + 1) % 72
        } else {
            0
        };
        self.legs.step(s.hanging(), h.v.x * h.face);
        self.lean += ((h.v.x * 0.018).clamp(-0.3, 0.3) - self.lean) * 0.25;
        self.cam_was = self.cam;
        let speed = h.v.length();
        let ahead = vec2(h.v.x * 13., h.v.y * 7.).clamp(vec2(-190., -90.), vec2(190., 120.));
        let goal = h.at + BODY * 0.5 + ahead;
        self.cam += (goal - self.cam) * 0.1;
        let wide = 1. - 0.13 * ((speed - 8.) / 10.).clamp(0., 1.);
        self.zoom += (wide - self.zoom) * 0.035;
        for b in &mut self.bits {
            b.age += 1.;
            b.at += b.v;
            b.v *= if b.look == Look::Chunk { 0.985 } else { 0.88 };
            if b.look == Look::Chunk {
                b.v.y += 0.42;
                b.turn += b.v.x * 0.04;
            }
        }
        self.bits.retain(|b| b.age < b.life);
        if speed > T.rush && self.time.is_multiple_of(2) {
            let at = h.at + BODY * vec2(0.5, self.rnd(0.1, 0.9));
            self.bits.push(Bit {
                at,
                v: h.v * 0.12,
                age: 0.,
                life: 13.,
                size: speed * 2.6,
                color: fade(PALE, 0.42),
                look: Look::Spark,
                turn: 0.,
            });
        }
        if let Some((l, r, top)) = s.map.wind {
            if self.time.is_multiple_of(3) {
                let at = vec2(self.rnd(l, r), self.rnd(top, top + 200.));
                let v = vec2(0., -self.rnd(5., 9.));
                self.bits.push(Bit {
                    at,
                    v,
                    age: 0.,
                    life: 40.,
                    size: 46.,
                    color: color_u8!(190, 240, 236, 120),
                    look: Look::Spark,
                    turn: 0.,
                });
            }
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
    fn cap(&self, p: Part, c: Cell, at: Vec2) {
        let u = c.0.rem_euclid(4) as f32 * 96.;
        let (art, k) = self.sheet();
        draw_texture_ex(
            art,
            at.x - 0.2,
            at.y - 4.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(TILE + 0.5, p.h / DENSE)),
                source: Some(Rect::new((p.x + u) * k, p.y * k, 96. * k, p.h * k)),
                ..Default::default()
            },
        );
    }
    /// 보이는 자리(가운데와 너비, 높이). 터치에서는 아래 버튼만큼 더 내려다본다.
    fn view(&self, s: &Stage, screen: Vec2, alpha: f32) -> (Vec2, Vec2) {
        let size = screen / self.zoom;
        let world = s.map.size();
        let mut c = mix(self.cam_was, self.cam, alpha);
        let low = if self.touch { 110. } else { 24. };
        let half = size * 0.5;
        // 오른쪽 끝에서는 주인공이 버튼 밑에 들어가지 않게 바깥 벽까지 비춘다.
        let side = if self.touch { 230. } else { 0. };
        c.x = c.x.clamp(half.x, (world.x + side - half.x).max(half.x));
        // 하늘로 솟구치면 주인공이 화면 위로 나가지 않을 만큼만 따라 올라간다.
        let hero = mix(s.hero.was, s.hero.at, alpha).y - 130.;
        let top = half.y + hero.min(-30.);
        c.y = c.y.clamp(top, (world.y + low - half.y).max(top));
        let k = self.shake * self.shake * 15.;
        let t = self.time as f32;
        c += vec2((t * 2.3).sin(), (t * 3.1).cos()) * k;
        (c, size)
    }
    /// 구간을 그리고 화면 좌표로 되돌릴 카메라는 부른 쪽이 다시 세운다.
    pub fn world(&self, s: &Stage, sky: &Texture2D, screen: Vec2, alpha: f32) {
        let (c, size) = self.view(s, screen, alpha);
        let left = c - size * 0.5;
        self.far(s, sky, c, size);
        let mut camera = Camera2D::from_display_rect(Rect::new(left.x, left.y, size.x, size.y));
        camera.zoom.y *= -1.;
        set_camera(&camera);
        let a = Cell::at(left - vec2(0., 20.));
        let b = Cell::at(left + size);
        self.behind(s, a, b);
        self.tiles(s, a, b);
        let visible = |p: Vec2| (p - c).abs().cmple(size * 0.5 + Vec2::splat(220.)).all();
        for b in s.bells.iter().filter(|b| visible(b.at)) {
            self.bell(s, b);
        }
        for q in s.slabs.iter().filter(|q| q.falling) {
            let at = mix(q.was, q.at, alpha);
            self.slab(at, q.size);
        }
        for f in s.foes.iter().filter(|f| visible(f.mid())) {
            self.foe(f, alpha);
        }
        self.sight(s, alpha);
        self.rope(s, alpha);
        self.hero(s, alpha);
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
        self.pieces();
        if let Some((at, n)) = self.impact.filter(|_| self.costume <= 1) {
            let length = 10. + n as f32 * 6.;
            for i in 0..6 {
                let dir = Vec2::from_angle(i as f32 * TAU / 6. - 0.48);
                let cross = dir.perp() * n as f32;
                draw_triangle(
                    at - cross,
                    at + cross,
                    at + dir * length * if i % 3 == 0 { 1. } else { 0.55 },
                    HOT,
                );
            }
            draw_circle(at.x, at.y, n as f32 * 1.5, WHITE);
        }
    }
    fn far(&self, s: &Stage, sky: &Texture2D, c: Vec2, size: Vec2) {
        let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., size.x, size.y));
        camera.zoom.y *= -1.;
        set_camera(&camera);
        let k = (c / s.map.size()).clamp(Vec2::ZERO, Vec2::ONE);
        // 왼쪽의 기운 탑은 가까운 물건이라 뺀다.
        let w = size.x * 1.72;
        let h = w * 9. / 16.;
        let x = -(w * 0.3 + k.x * (w * 0.7 - size.x));
        let y = -k.y * (h * 0.8 - size.y).max(0.);
        draw_texture_ex(
            sky,
            x,
            y,
            color_u8!(176, 196, 214, 255),
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        draw_rectangle(0., 0., size.x, size.y, color_u8!(8, 26, 48, 96));
    }
    fn behind(&self, s: &Stage, a: Cell, b: Cell) {
        for (x0, y0, x1, y1) in INSIDE {
            for y in y0.max(a.1)..y1.min(b.1 + 1) {
                for x in x0.max(a.0)..x1.min(b.0 + 1) {
                    if !s.map.get(Cell(x, y)).blocks() {
                        let at = vec2(x as f32, y as f32) * TILE;
                        self.cell(sheet::BACK, Cell(x, y), at, color_u8!(200, 210, 222, 236));
                    }
                }
            }
        }
    }
    fn tiles(&self, s: &Stage, a: Cell, b: Cell) {
        let m = &s.map;
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                let c = Cell(x, y);
                let at = vec2(x as f32, y as f32) * TILE;
                let t = m.get(c);
                let near = |dx: i32, dy: i32| m.get(Cell(x + dx, y + dy));
                match t {
                    Tile::Air => {}
                    Tile::Plank => {
                        let mut p = sheet::PLANK;
                        p.x += x.rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        self.part(p, at, 0., false, vec2(1., 1.), WHITE);
                    }
                    Tile::Crack => {
                        let mut p = sheet::PILLAR;
                        p.x += (x + y).rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        // 걸려서 뜯기는 동안 떤다.
                        let mut off = Vec2::ZERO;
                        if let Rope::Stuck {
                            at: q,
                            crack: true,
                            age,
                            ..
                        } = s.rope
                        {
                            if (q - c.mid()).length() < 260. {
                                off.x = (self.time as f32 * 2.7).sin() * (1. + age as f32 * 0.16);
                            }
                        }
                        self.part(p, at + off, 0., false, Vec2::ONE, WHITE);
                    }
                    Tile::Slab => {
                        self.cell(sheet::STONE, c, at, color_u8!(255, 244, 214, 255));
                    }
                    Tile::Stone => self.cell(sheet::STONE, c, at, color_u8!(196, 206, 216, 255)),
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
                    self.cap(cap, c, at);
                }
                if t == Tile::Slab {
                    draw_circle(at.x + 20., at.y + 20., 6., INK);
                    draw_circle(at.x + 20., at.y + 20., 4.4, BRASS);
                }
            }
        }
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
    fn bell(&self, s: &Stage, b: &super::Bell) {
        let sway = b.sway as f32 / 120.;
        let turn = (b.sway as f32 * 0.32).sin() * 0.5 * sway;
        let top = b.at - vec2(0., 24.);
        let wood = color_u8!(186, 142, 74, 255);
        let hung = s.map.ray(top, vec2(0., -1.), 360.);
        if hung.is_none() {
            // 위가 하늘이면 발밑에 종틀을 세워 건다.
            let foot = s
                .map
                .ray(b.at, vec2(0., 1.), 200.)
                .map_or(b.at.y + 20., |r| r.0.y);
            let (beam, half) = (top.y - 34., 50.);
            for (w, c) in [(12., INK), (6., wood)] {
                let over = half + w * 0.5 + 8.;
                draw_line(top.x - over, beam, top.x + over, beam, w, c);
                for side in [-1., 1.] {
                    let x = top.x + half * side;
                    draw_line(x, beam, x, foot, w, c);
                    draw_line(x, beam + 26., x - 24. * side, beam, w * 0.7, c);
                }
            }
        }
        let up = hung.map_or(top.y - 34., |r| r.0.y);
        draw_line(top.x, up, top.x, top.y, 7., INK);
        draw_line(top.x, up, top.x, top.y, 3., wood);
        if !b.rung {
            // 아직 울리지 않은 종은 숨 쉬듯 빛난다.
            let k = 0.5 + 0.5 * (self.time as f32 * 0.07).sin();
            draw_circle(
                b.at.x,
                b.at.y + 6.,
                44. + 7. * k,
                Color::new(1., 0.84, 0.45, 0.13),
            );
            draw_circle_lines(
                b.at.x,
                b.at.y + 6.,
                50. + 9. * k,
                2.5,
                Color::new(1., 0.9, 0.6, 0.55),
            );
        }
        let c = if b.rung {
            WHITE
        } else {
            color_u8!(214, 206, 214, 255)
        };
        self.part(sheet::BELL, top, turn, false, Vec2::splat(1.05), c);
    }
    fn foe(&self, f: &Foe, alpha: f32) {
        if matches!(f.mood, Mood::Dead | Mood::Held) {
            return;
        }
        let size = f.size();
        let at = mix(f.was, f.at, alpha);
        let foot = at + vec2(size.x * 0.5, size.y);
        let t = self.time as f32;
        let right = f.face > 0.;
        let side = if right { 1. } else { -1. };
        let tint = if f.flash > 0 {
            color_u8!(255, 150, 120, 255)
        } else {
            WHITE
        };
        let age = f.age as f32;
        match f.kind {
            Kind::Crab => {
                let (mut art, mut turn, mut grow) = (sheet::CRAB, 0., Vec2::ONE);
                let mut p = foot;
                match f.mood {
                    Mood::Walk => p.y -= (t * 0.45 + foot.x * 0.1).sin().abs() * 2.4,
                    Mood::Tell => {
                        // 입을 크게 벌리고 움츠린다. 색이 아니라 꼴로 읽힌다.
                        art = sheet::CRAB_OPEN;
                        let k = (age / f.tell() as f32).min(1.);
                        grow = vec2(1.16 - 0.1 * k, 1.16 + 0.12 * k);
                        turn = -side * 0.25 * k;
                        p.x += (t * 2.4).sin() * 2. * k;
                    }
                    Mood::Strike => {
                        art = sheet::CRAB_OPEN;
                        turn = side * 0.3;
                        grow = Vec2::splat(1.14);
                    }
                    Mood::Flung | Mood::Pulled => {
                        turn = age * 0.5 * side;
                        p.y -= size.y * 0.5;
                        if self.costume > 1 {
                            self.spin(sheet::CRAB, p, turn, right, tint);
                            return;
                        }
                    }
                    Mood::Stunned => turn = PI + (t * 0.2).sin() * 0.1,
                    _ => {}
                }
                if self.costume <= 1 {
                    let (frame, row) = match f.mood {
                        Mood::Tell => ((age / f.tell() as f32 * 7.).round().min(7.), 1.),
                        Mood::Strike => (7., 1.),
                        _ => (((self.time / 3) % 8) as f32, 0.),
                    };
                    let center = match f.mood {
                        Mood::Flung | Mood::Pulled => p,
                        Mood::Stunned => {
                            self.stars(foot - vec2(0., 52.));
                            foot - vec2(0., 21.)
                        }
                        _ => {
                            self.shadow(foot, 26.);
                            p - vec2(0., 19. * grow.y)
                        }
                    };
                    let dims = vec2(80., 64.) * grow;
                    draw_texture_ex(
                        &self.clamp,
                        center.x - dims.x / 2.,
                        center.y - dims.y / 2.,
                        tint,
                        DrawTextureParams {
                            source: Some(Rect::new(frame * 160., row * 128., 160., 128.)),
                            dest_size: Some(dims),
                            rotation: turn,
                            flip_x: right,
                            ..Default::default()
                        },
                    );
                    if f.mood == Mood::Tell {
                        self.alarm(p - vec2(0., 66.), age / f.tell() as f32);
                    }
                    return;
                }
                if f.mood == Mood::Stunned {
                    self.spin(art, foot - vec2(0., 20.), turn, right, tint);
                    self.stars(foot - vec2(0., 52.));
                    return;
                }
                self.shadow(foot, 26.);
                self.part(art, p, turn, right, grow, tint);
                if f.mood == Mood::Tell {
                    self.alarm(p - vec2(0., 66.), age / f.tell() as f32);
                }
            }
            Kind::Guard => {
                self.shadow(foot, 62.);
                let tell = f.tell() as f32;
                let (mut arm, mut dip, mut push) = (-0.95, 0., 0.);
                match f.mood {
                    Mood::Walk => {
                        dip = (t * 0.09).sin() * 1.5;
                        arm += (t * 0.06).sin() * 0.05;
                    }
                    Mood::Tell => {
                        let k = (age / tell).min(1.);
                        arm = -0.95 + 1.35 * (1. - (1. - k) * (1. - k));
                        push = -7. * k;
                    }
                    Mood::Strike => {
                        arm = -1.35;
                        push = 13.;
                        dip = 4.;
                    }
                    Mood::Rest => {
                        let k = (age / 46.).min(1.);
                        arm = -1.35 + 0.4 * k;
                        push = 13. * (1. - k);
                    }
                    Mood::Stunned => {
                        arm = -1.2 + (t * 0.3).sin() * 0.04;
                        dip = 7. + (t * 0.5).sin() * 1.5;
                    }
                    _ => {}
                }
                let p = foot + vec2(side * push, dip);
                let (sx, sy) = sheet::SHOULDER;
                let shoulder = p + vec2(-sx * side, sy) / DENSE;
                self.part(
                    sheet::GUARD_ARM,
                    shoulder,
                    -arm * side,
                    right,
                    Vec2::ONE,
                    tint,
                );
                self.part(sheet::GUARD, p, 0., right, Vec2::ONE, tint);
                if f.mood == Mood::Tell {
                    self.alarm(p - vec2(0., 166.), age / tell);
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
                    self.stars(p - vec2(0., 158.));
                }
                if f.hp < f.full() {
                    let w = 84.;
                    let q = foot - vec2(w * 0.5, 178.);
                    draw_rectangle(q.x - 2., q.y - 2., w + 4., 11., INK);
                    draw_rectangle(q.x, q.y, w * f.hp as f32 / f.full() as f32, 7., HOT);
                }
            }
        }
    }
    /// 가운데를 축으로 돈다.
    fn spin(&self, mut p: Part, at: Vec2, turn: f32, flip: bool, tint: Color) {
        p.px = p.w * 0.5;
        p.py = p.h * 0.5;
        self.part(p, at, turn, flip, Vec2::ONE, tint);
    }
    fn shadow(&self, foot: Vec2, r: f32) {
        draw_ellipse(foot.x, foot.y, r, 4.5, 0., Color::new(0., 0., 0., 0.36));
    }
    fn alarm(&self, at: Vec2, k: f32) {
        let s = 1. + 0.25 * k;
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
            HOT,
        );
        draw_circle(at.x, at.y + 13. * s, 5., INK);
        draw_circle(at.x, at.y + 13. * s, 3., HOT);
    }
    fn stars(&self, at: Vec2) {
        for i in 0..3 {
            let a = self.time as f32 * 0.11 + i as f32 * TAU / 3.;
            let p = at + vec2(a.cos() * 28., a.sin() * 7.);
            draw_poly(p.x, p.y, 4, 8., 0., INK);
            draw_poly(p.x, p.y, 4, 5.5, 0., HOT);
        }
    }
    /// 누르기 전에 무엇이 걸리는지 보인다. 모양이 저마다 다르다.
    fn sight(&self, s: &Stage, alpha: f32) {
        if s.hero.down > 0 || matches!(s.rope, Rope::Fly { .. } | Rope::Yank { .. }) {
            return;
        }
        let aim = s.aim();
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 26.);
        let to = match aim.mark {
            Mark::Crab(i) | Mark::Guard(i) => {
                let f = &s.foes[i];
                mix(f.was, f.at, alpha) + f.size() * 0.5
            }
            _ => aim.at,
        };
        let d = to - from;
        let far = d.length().max(1.);
        let n = d / far;
        // A short gold notch shows manual aim when assistance bends the dotted line.
        let (intent, loose) = s.heading();
        if !loose && intent.dot(n) < 0.99 {
            let u = vec2(-intent.y, intent.x);
            let tip = from + intent * 49.;
            for side in [-1., 1.] {
                let end = tip - intent * 8. + u * side * 5.;
                draw_line(tip.x, tip.y, end.x, end.y, 5., INK);
                draw_line(tip.x, tip.y, end.x, end.y, 2., BRASS);
            }
        }
        let mut q = 44. + (self.time % 24) as f32 / 24. * 24.;
        while q < far - 16. {
            let p = from + n * q;
            draw_circle(p.x, p.y, 3.1, fade(INK, 0.5));
            draw_circle(p.x, p.y, 2., fade(PALE, 0.8));
            q += 24.;
        }
        let beat = 0.5 + 0.5 * (self.time as f32 * 0.16).sin();
        let both = |a: Vec2, b: Vec2, w: f32, c: Color| {
            draw_line(a.x, a.y, b.x, b.y, w + 4., INK);
            draw_line(a.x, a.y, b.x, b.y, w, c);
        };
        match aim.mark {
            Mark::Wall => {
                draw_circle_lines(to.x, to.y, 11., 7., INK);
                draw_circle_lines(to.x, to.y, 10., 3., PALE);
                draw_circle(to.x, to.y, 3., PALE);
            }
            Mark::Crack => {
                // 뜯어진다: 톱니 고리.
                for i in 0..8 {
                    let a = i as f32 * TAU / 8.;
                    let (u, v) = (Vec2::from_angle(a), Vec2::from_angle(a + TAU / 16.));
                    let (r, k) = (17. + 4. * beat, 27. + 5. * beat);
                    both(to + u * r, to + v * k, 4., HOT);
                    both(to + v * k, to + Vec2::from_angle(a + TAU / 8.) * r, 4., HOT);
                }
            }
            Mark::Crab(i) | Mark::Guard(i) => {
                let half = s.foes[i].size() * 0.5 + Vec2::splat(11. + 4. * beat);
                for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let c = to + half * vec2(x, y);
                    both(c, c - vec2(x * 15., 0.), 4., HOT);
                    both(c, c - vec2(0., y * 15.), 4., HOT);
                }
                // 끌려오는 쪽을 화살표로: 작은 적은 나에게, 큰 적은 내가 간다.
                if s.hero.holding.is_none() {
                    let k = if matches!(aim.mark, Mark::Crab(_)) {
                        -1.
                    } else {
                        1.
                    };
                    let c = from + n * (far * 0.5 + beat * 10. * k);
                    let side = vec2(-n.y, n.x) * 9.;
                    both(c + n * 8. * k, c - n * 5. * k + side, 4., HOT);
                    both(c + n * 8. * k, c - n * 5. * k - side, 4., HOT);
                }
            }
            Mark::Bell(_) => draw_circle_lines(to.x, to.y, 40. + 5. * beat, 4., HOT),
            Mark::Empty => {
                for k in [-1., 1.] {
                    let v = vec2(7., 7. * k);
                    draw_line(
                        to.x - v.x,
                        to.y - v.y,
                        to.x + v.x,
                        to.y + v.y,
                        3.,
                        fade(PALE, 0.5),
                    );
                }
            }
        }
    }
    fn rope(&self, s: &Stage, alpha: f32) {
        let grip = if self.sprite.is_some() {
            vec2(s.hero.face * 25., BODY.y - 47.)
        } else {
            vec2(s.hero.face * 6., 10.)
        };
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 0.) + grip;
        let (tip, slack) = match s.rope {
            Rope::Idle => return,
            Rope::Fly { tip, .. } | Rope::Back { tip } => (tip, 0.),
            Rope::Yank { foe, .. } => {
                let f = &s.foes[foe];
                (mix(f.was, f.at, alpha) + f.size() * 0.5, 0.)
            }
            Rope::Stuck { at, len, foe, .. } => {
                let at = foe.map_or(at, |i| {
                    let f = &s.foes[i];
                    mix(f.was, f.at, alpha) + f.size() * 0.5
                });
                (at, (len - (at - from).length()).max(0.))
            }
        };
        let d = tip - from;
        let n = 14;
        let sag = (slack * 0.4).min(60.);
        let at = |i: i32| {
            let k = i as f32 / n as f32;
            from + d * k + vec2(0., sag * (k * PI).sin())
        };
        for (w, c) in [(8., INK), (4.4, THREAD)] {
            for i in 0..n {
                let (a, b) = (at(i), at(i + 1));
                draw_line(a.x, a.y, b.x, b.y, w, c);
            }
        }
        // 실의 꼬임. 붉은색이 안 보여도 줄이 읽힌다.
        for i in 0..n {
            let (a, b) = (at(i), at(i + 1));
            let m = mix(a, b, 0.35);
            let k = mix(a, b, 0.65);
            draw_line(m.x, m.y, k.x, k.y, 1.8, PALE);
        }
        let turn = d.y.atan2(d.x);
        self.part(sheet::NEEDLE, tip, turn, false, Vec2::splat(1.1), WHITE);
    }
    /// 16 columns of 128 px cells. Pose interpolation is baked in tools/hero_motion.
    pub fn pose(&self, s: &Stage, alpha: f32) -> usize {
        let h = &s.hero;
        let t = self.time as usize;
        if h.down > 0 {
            212
        } else if let Some(held) = h.holding {
            if self.grabbing > 0 {
                160 + (11 - self.grabbing as usize) * 15 / 11
            } else if !h.ground {
                288 + s.foes[held].age as usize % 16
            } else if h.v.x.abs() > 0.8 {
                256 + self.stride_frame(s, alpha)
            } else {
                let age = s.foes[held].age as usize;
                176 + (age / 2 + age * age / 160) % 16
            }
        } else if h.thrown > 0 {
            // The simulation owns the projectile from the first tick of release.
            200 + (14 - h.thrown as usize) * 8 / 14
        } else if matches!(
            s.rope,
            Rope::Stuck { .. } | Rope::Fly { .. } | Rope::Yank { .. }
        ) {
            96 + t * 32 / 40 % 32
        } else if let Some(age) = h.swing {
            128 + age as usize * 32 / h.duration() as usize
        } else if self.recoil > 0 {
            208 + (11 - self.recoil as usize) * 15 / 11
        } else if !h.ground {
            let rise = h.v.y.min(0.) / T.jump;
            let fall = h.v.y.max(0.) / T.fall;
            64 + (14. + rise * 11. + fall * 11.).clamp(3., 25.).round() as usize
        } else if h.v.x.abs() > 0.8 {
            32 + self.stride_frame(s, alpha)
        } else if self.landing > 0 {
            // Compress into the last jump pose, then extend from the crouch.
            64 + [31, 31, 30, 30, 29, 28, 27, 26][self.landing as usize - 1]
        } else {
            self.idle as usize * 32 / 72
        }
    }
    fn stride_frame(&self, s: &Stage, alpha: f32) -> usize {
        let distance = self.travel - (1. - alpha) * (s.hero.at.x - s.hero.was.x).abs();
        (distance.rem_euclid(STRIDE) * 32. / STRIDE).round() as usize % 32
    }
    fn hero(&self, s: &Stage, alpha: f32) {
        let h = &s.hero;
        let at = mix(h.was, h.at, alpha);
        let foot = at + vec2(BODY.x * 0.5, BODY.y);
        let mid = at + BODY * 0.5;
        if let Some((sprite, carry)) = &self.sprite {
            if h.ground {
                self.shadow(foot, 25.);
            }
            self.slash(s, mid);
            let index = self.pose(s, alpha);
            let (sprite, frame) = if index >= 256 {
                (carry, index - 256)
            } else {
                (sprite, index)
            };
            let tint = if h.hurt > 0 && h.hurt % 10 < 5 {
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

            let swing = match s.rope {
                Rope::Stuck { at, age, .. } if (96..128).contains(&frame) => {
                    let d = at - pivot;
                    let slope = (d.x * h.face).atan2((-d.y).max(12.));
                    let catch = (age as f32 / 9.).min(1.);
                    let trail = (h.v.x * 0.023).clamp(-0.31, 0.31);
                    (h.face * (slope - 0.63) * 0.52 - trail).clamp(-0.65, 0.65) * catch
                }
                _ if free => {
                    let drive = h.v.x * 0.018;
                    ((drive - self.lean) * 0.55 + self.lean * 0.24).clamp(-0.13, 0.13)
                }
                _ => 0.,
            };
            // Keep airborne and vertical attacks on the articulated sheet.
            let slash = h
                .swing
                .filter(|_| (128..160).contains(&index) && h.ground && h.swing_dir.y == 0.);
            if self.costume == 0 && (index < 128 || slash.is_some()) {
                let (sheet, cell, width, height, scale) =
                    if let Some(cell) = slash.and_then(|age| palm_frame(h.chain, age)) {
                        // 96 px standing height. The first live blade tip is
                        // (111, -48) from the foot, just inside the 87-unit reach.
                        (&self.palm, cell, 288., 192., Vec2::splat(0.76))
                    } else if let Some(cell) = slash.and_then(|age| followup_frame(h.chain, age)) {
                        // Extra headroom for the raised sword. The feet remain
                        // 41 px above the bottom on all three sheets.
                        (&self.followups, cell, 288., 224., Vec2::splat(0.76))
                    } else {
                        let cell = slash.map_or_else(
                            || painted_cell(index, self.legs.frame),
                            |age| chain_cell(h.chain, age),
                        );
                        (&self.cels, cell, 192., 192., size * (1.2 / 1.8))
                    };
                draw_texture_ex(
                    sheet,
                    foot.x - width * 0.5 * scale.x,
                    foot.y - (height - 41.) * scale.y,
                    tint,
                    DrawTextureParams {
                        source: Some(Rect::new(
                            (cell % 6) as f32 * width,
                            (cell / 6) as f32 * height,
                            width,
                            height,
                        )),
                        dest_size: Some(scale * vec2(width, height)),
                        rotation: swing,
                        pivot: Some(pivot),
                        flip_x: h.face < 0.,
                        ..Default::default()
                    },
                );
                return;
            }
            draw_texture_ex(
                sprite,
                foot.x - 64. * size.x,
                foot.y - 110. * size.y,
                tint,
                DrawTextureParams {
                    source: Some(Rect::new(
                        (frame % 16 * 128) as f32,
                        (frame / 16 * 128) as f32,
                        128.,
                        128.,
                    )),
                    dest_size: Some(size * 128.),
                    rotation: swing,
                    pivot: Some(pivot),
                    flip_x: h.face < 0.,
                    ..Default::default()
                },
            );
            return;
        }
        let flip = h.face < 0.;
        let side = h.face;
        let t = self.time as f32;
        if h.down > 0 {
            let k = h.down as f32 / 60.;
            self.part(
                sheet::RISE,
                mid,
                (1. - k) * 5. * side,
                flip,
                Vec2::splat(k.max(0.1)),
                fade(WHITE, k),
            );
            return;
        }
        // 다친 동안 깜빡이되 완전히 사라지지 않는다.
        let tint = if h.hurt > 0 && h.hurt % 10 < 5 {
            Color::new(1., 0.75, 0.7, 0.55)
        } else {
            WHITE
        };
        let q = self.squash;
        let grow = vec2(1. + q, 1. - q);
        if h.ground {
            self.shadow(foot, 25.);
        }
        self.slash(s, mid);
        let hanging = matches!(
            s.rope,
            Rope::Stuck { .. } | Rope::Fly { .. } | Rope::Yank { .. }
        );
        if h.holding.is_some() {
            let bob = if h.ground {
                (self.stride / 148. * TAU * 2.).sin().abs() * 2.
            } else {
                0.
            };
            self.part(
                sheet::HOLD,
                foot - vec2(0., bob),
                self.lean + (t * 0.42).sin() * 0.09,
                flip,
                grow,
                tint,
            );
        } else if h.thrown > 0 {
            self.part(sheet::THROW, foot, 0., flip, grow, tint);
        } else if let (Some(age), false) = (h.swing, h.ground) {
            let k = age as f32 / h.duration() as f32;
            let turn = side * TAU * (1. - (1. - k) * (1. - k));
            self.part(sheet::RISE, mid, turn, flip, grow, tint);
        } else if hanging {
            let tip = match s.rope {
                Rope::Fly { tip, .. } => tip,
                Rope::Yank { foe, .. } => s.foes[foe].mid(),
                Rope::Stuck { at, foe, .. } => foe.map_or(at, |i| s.foes[i].mid()),
                _ => mid,
            };
            let d = tip - mid;
            // 그림의 팔은 앞 위 46도로 뻗어 있다. 그 팔이 줄을 따라가게 몸을 돌린다.
            let flip = d.x < 0.;
            let turn = if flip {
                let a = d.y.atan2(-d.x);
                -(a + 0.8)
            } else {
                d.y.atan2(d.x) + 0.8
            };
            self.part(sheet::RISE, mid, turn.clamp(-1.5, 1.5), flip, grow, tint);
        } else if !h.ground {
            let turn = (h.v.y * 0.03).clamp(-0.3, 0.5) * side;
            let art = if h.v.y < 2. { sheet::RISE } else { sheet::RUN };
            if h.v.y < 2. {
                self.part(art, mid, turn, flip, grow, tint);
            } else {
                self.part(art, foot, turn, flip, grow, tint);
            }
        } else if let Some(age) = h.swing {
            let k = if age < h.windup() { -5. } else { 8. };
            self.part(
                sheet::RUN,
                foot + vec2(side * k, 0.),
                side * 0.12,
                flip,
                grow,
                tint,
            );
        } else if h.v.x.abs() > 0.8 {
            let k = self.stride / 148. * 4.;
            let step = k as i32 % 2 == 0;
            let bob = (k.fract() * PI).sin() * 4.;
            let (art, up) = if step {
                (sheet::RUN, bob)
            } else {
                (sheet::PASS, 1. + bob * 0.4)
            };
            self.part(art, foot - vec2(0., up), self.lean * 0.5, flip, grow, tint);
        } else {
            let k = (t * 0.06).sin() * 0.018;
            self.part(sheet::IDLE, foot, 0., flip, grow + vec2(-k, k), tint);
        }
    }
    fn slash(&self, s: &Stage, mid: Vec2) {
        let h = &s.hero;
        let Some(age) = h.swing else { return };
        if age < h.windup() {
            return;
        }
        let k = ((age - h.windup()) as f32 / (T.active + 4) as f32).min(1.);
        if k >= 1. {
            return;
        }
        let rush = h.v.length() > T.rush;
        if h.ground && h.swing_dir.y == 0. {
            ground_cut(mid, h.chain, h.swing_dir.x, k, rush || h.chain == 3);
            return;
        }
        let (r, from, arc) = if h.ground {
            let base = h.swing_dir.y.atan2(h.swing_dir.x);
            (78., base - 1.35 * h.face, 2.7 * h.face)
        } else {
            (82., -FRAC_PI_2 - 0.4 * h.face, TAU * h.face)
        };
        // The first live tick can freeze. The edge must already cross the target.
        let n = 36;
        let head = (0.56 + 0.44 * (1. - (1. - k * 2.5).max(0.).powi(2))).min(1.);
        let tail = k * k;
        let light = (1. - k * k).max(0.);
        for i in 0..n {
            let u = i as f32 / n as f32;
            if u > head {
                break;
            }
            let v = (i + 1) as f32 / n as f32;
            let phase = ((u - tail) / (head - tail)).clamp(0., 1.);
            let thick = (phase * (1. - phase) * 4.).sqrt() * light;
            if thick <= 0. {
                continue;
            }
            let (a, b) = (
                Vec2::from_angle(from + arc * u),
                Vec2::from_angle(from + arc * v),
            );
            let w = if rush { 29. } else { 19. } * thick;
            let c = if rush { HOT } else { PALE };
            let (p0, p1) = (mid + a * r, mid + b * r);
            let (q0, q1) = (mid + a * (r - w), mid + b * (r - w));
            let inner = mid + a * (r - w * 1.6);
            let next = mid + b * (r - w * 1.6);
            draw_triangle(q0, q1, inner, fade(THREAD, light * 0.62));
            draw_triangle(inner, q1, next, fade(THREAD, light * 0.62));
            draw_triangle(p0, p1, q0, fade(c, light * 0.95));
            draw_triangle(q0, p1, q1, fade(c, light * 0.95));
            draw_line(p0.x, p0.y, p1.x, p1.y, 3., fade(WHITE, light));
        }
    }
    fn pieces(&self) {
        for b in &self.bits {
            let k = 1. - b.age / b.life;
            match b.look {
                Look::Chunk => {
                    let r = b.size * 0.5 * (0.5 + 0.5 * k);
                    draw_poly(b.at.x, b.at.y, 4, r + 1.6, b.turn.to_degrees(), INK);
                    draw_poly(b.at.x, b.at.y, 4, r, b.turn.to_degrees(), b.color);
                }
                Look::Spark => {
                    let d = b.v.normalize_or_zero() * b.size * k;
                    draw_line(
                        b.at.x,
                        b.at.y,
                        b.at.x - d.x,
                        b.at.y - d.y,
                        1.4 + 2.4 * k,
                        fade(b.color, k),
                    );
                }
                Look::Dust => {
                    draw_circle(
                        b.at.x,
                        b.at.y,
                        b.size * (1.2 - 0.6 * k),
                        fade(b.color, 0.42 * k),
                    );
                }
                Look::Ring => {
                    let r = b.size * (1. - k * k);
                    draw_circle_lines(b.at.x, b.at.y, r, 1. + 5. * k, fade(b.color, k));
                }
            }
        }
    }
    /// 체력과 종. 글 대신 그림으로 센다.
    pub fn gauges(&self, s: &Stage) {
        let bg = fade(INK, 0.77);
        draw_rectangle(39., 20., 214., 42., bg);
        for x in [39., 253.] {
            draw_circle(x, 41., 21., bg);
        }
        draw_line(157., 29., 157., 53., 1., fade(PALE, 0.4));
        for i in 0..HP {
            let p = vec2(40. + i as f32 * 25., 41.);
            let on = i < s.hero.hp;
            for (g, c) in [
                (3., INK),
                (
                    0.,
                    if on {
                        THREAD
                    } else {
                        color_u8!(70, 78, 92, 255)
                    },
                ),
            ] {
                draw_circle(p.x - 5.6, p.y - 4., 6.6 + g, c);
                draw_circle(p.x + 5.6, p.y - 4., 6.6 + g, c);
                draw_triangle(
                    p + vec2(-12. - g * 1.3, -1.),
                    p + vec2(12. + g * 1.3, -1.),
                    p + vec2(0., 13. + g * 1.4),
                    c,
                );
            }
            if on {
                draw_circle(p.x - 5.5, p.y - 6., 2., PALE);
            }
        }
        for (i, b) in s.bells.iter().enumerate() {
            let p = vec2(179. + i as f32 * 32., 30.);
            let c = if b.rung {
                WHITE
            } else {
                color_u8!(122, 152, 182, 164)
            };
            if b.rung {
                draw_circle(p.x, 41., 14., fade(BRASS, 0.26));
            }
            self.part(sheet::BELL, p, 0., false, Vec2::splat(0.42), c);
        }
    }
}

#[cfg(test)]
mod cel_tests {
    use super::*;
    #[test]
    fn grounded_blade_paths_mirror_and_keep_separate_axes() {
        for i in 0..=24 {
            let t = i as f32 / 24.;
            for chain in 1..=3 {
                let p = edge(chain, 1., t);
                assert_eq!(edge(chain, -1., t), vec2(-p.x, p.y));
                assert!(p.y <= BODY.y / 2.);
                if chain == 1 {
                    assert_eq!(p.y, -4.);
                }
                if i > 0 {
                    let d = p - edge(chain, 1., (i - 1) as f32 / 24.);
                    assert!(match chain {
                        1 => d.x > 0.,
                        2 => d.y < 0.,
                        _ => d.y > 0.,
                    });
                }
            }
        }
    }
    #[test]
    fn followup_cells_cover_the_two_full_swings() {
        let duration = T.windup + T.active + T.recovery;
        let cells: Vec<_> = (0..duration)
            .map(|age| followup_frame(2, age).unwrap())
            .chain((0..duration + 7).map(|age| followup_frame(3, age).unwrap()))
            .collect();
        assert_eq!(cells, (0..41).collect::<Vec<_>>());
        assert_eq!(followup_frame(2, duration), None);
        assert_eq!(followup_frame(3, duration + 7), None);
        assert_eq!(followup_frame(0, 0), None);
        assert_eq!(followup_frame(1, 0), None);
        let strip = include_bytes!("../../assets/hook/followups.png");
        assert_eq!(&strip[16..20], &1728u32.to_be_bytes());
        assert_eq!(&strip[20..24], &1568u32.to_be_bytes());
    }
    #[test]
    fn palm_strip_is_locked_to_opener_age() {
        assert_eq!(T.windup, 3);
        assert_eq!(T.windup + T.active + T.recovery, 17);
        for age in 0..17 {
            assert_eq!(palm_frame(1, age), Some(age as usize));
            for other in [0, 2, 3] {
                assert_eq!(palm_frame(other, age), None);
            }
        }
        assert_eq!(palm_frame(1, 17), None);
        let strip = include_bytes!("../../assets/hook/palm.png");
        assert_eq!(&strip[16..20], &1728u32.to_be_bytes());
        assert_eq!(&strip[20..24], &576u32.to_be_bytes());
    }
    #[test]
    fn slash_reaches_forward_only_during_active_ticks() {
        assert_eq!(slash_cell(0), 24);
        assert_eq!(slash_cell(T.windup - 1), 26);
        assert_eq!(slash_cell(T.windup), 27);
        assert_eq!(slash_cell(T.windup + T.active - 1), 27);
        assert_eq!(slash_cell(T.windup + T.active), 28);
        assert_eq!(slash_cell(T.windup + T.active + T.recovery - 1), 29);
    }
    #[test]
    fn one_stride_covers_both_contacts_without_skipping_art() {
        let mut frames: Vec<_> = (32..64).map(|i| painted_cell(i, 0)).collect();
        frames.dedup();
        assert_eq!(frames, (0..12).collect::<Vec<_>>());
    }
    #[test]
    fn hanging_reverses_through_every_pose_and_ignores_jitter() {
        let mut legs = SwingLegs::default();
        let mut trace = vec![legs.frame];
        for speed in [18., -18.] {
            for _ in 0..12 {
                legs.step(true, speed);
                trace.push(legs.frame);
            }
        }
        trace.dedup();
        assert_eq!(trace, [0, 1, 2, 3, 4, 5, 4, 3, 2, 1, 0]);
        for _ in 0..10 {
            legs.step(true, 0.);
        }
        for speed in [1.8, 1.7, 1.9, -2.0] {
            legs.step(true, speed);
            assert_eq!(legs.frame, 2);
        }
        legs.step(false, 20.);
        assert_eq!(painted_cell(96, legs.frame), 18);
    }
}
