//! 첫 화면의 장면. 원화를 겹으로 나눠 따로 움직이고, 길잡이가 등 걸이에 매달려 기다린다.
//! 시작하면 줄을 놓고, 화면이 길잡이를 따라 도시로 떨어진다.
use super::{
    cover,
    paint::{circle, line},
    Panel,
};
use crate::{
    hook::{Play, Show, Stage},
    input::Actions,
    scene::Scene as Place,
    tuning::Tuning,
    world::World,
};
use macroquad::prelude::*;

/// 원화의 크기. 겹은 모두 이 좌표를 쓴다.
const ART: Vec2 = vec2(1672., 941.);
/// 등 걸이의 끝. 길잡이의 줄이 여기 걸린다.
const PEG: Vec2 = vec2(1548., 122.);
/// 떠 있는 탑. 원화에서의 자리. tools/menu_art/layers.py의 표와 같다.
const DRIFT: [Rect; 3] = [
    Rect::new(1480., 172., 122., 168.),
    Rect::new(1364., 282., 106., 146.),
    Rect::new(1044., 264., 36., 78.),
];
/// 등불의 자리와 빛의 크기.
const LAMPS: [(f32, f32, f32); 3] = [(48., 164., 74.), (328., 521., 56.), (1611., 200., 62.)];
/// 구운 제목의 크기. tools/menu_art/name.py와 같다.
pub const NAME: Vec2 = vec2(470., 150.);
/// 제목의 왼쪽 위. 로딩 화면(web/index.html의 #stage)과 같은 자리여야 글자가 움직이지 않는다.
pub const NAME_AT: Vec2 = vec2(54., 92.);
/// 제목이 차지하는 자리.
pub fn place(left: f32) -> Rect {
    Rect::new(left, NAME_AT.y, NAME.x, NAME.y)
}
/// 줄을 놓고 화면이 안개에 덮이기까지.
pub const FALL: f32 = 0.95;
/// 길잡이를 그리는 배율. 좁은 화면에서는 목도리가 가장자리에 잘리지 않게 줄인다.
fn scale(width: f32) -> f32 {
    1.24 + 0.2 * ((width - 960.) / 210.).clamp(0., 1.)
}
/// 화면의 세로 길이. 16:9보다 세로가 길면 540을 넘는다.
fn tall(width: f32) -> f32 {
    screen_height() * width / screen_width().max(1.)
}
/// 오른쪽 기둥을 키우는 배율.
const GROW: f32 = 1.3;
const DEEP: Color = color_u8!(0, 36, 73, 255);
const MURK: Color = color_u8!(10, 38, 56, 255);

pub struct Scene {
    back: Texture2D,
    near: Texture2D,
    drift: Texture2D,
    name: Texture2D,
    puff: Texture2D,
    /// 매달린 길잡이만 있는 작은 세계.
    stage: World,
    /// 줄이 걸린 자리. 놓은 뒤에도 화면은 여기서 떨어지기 시작한다.
    hold: Vec2,
    released: Option<Vec2>,
    part: f32,
    time: f32,
}
fn hung() -> World {
    let mut w = World::new(Place::Explore);
    w.line = Stage::sky();
    w
}
fn load(bytes: &[u8]) -> Texture2D {
    Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))
}
/// 가운데가 짙고 가장자리로 사라지는 둥근 얼룩. 안개와 등불의 빛에 쓴다.
fn puff() -> Texture2D {
    const N: u16 = 64;
    let mut im = Image::gen_image_color(N, N, Color::new(1., 1., 1., 0.));
    for y in 0..N as u32 {
        for x in 0..N as u32 {
            let d = (vec2(x as f32, y as f32) + 0.5) / N as f32 * 2. - 1.;
            let k = (1. - d.length()).max(0.);
            im.set_pixel(x, y, Color::new(1., 1., 1., k * k * (3. - 2. * k)));
        }
    }
    let t = Texture2D::from_image(&im);
    t.set_filter(FilterMode::Linear);
    t
}
fn tint(c: Color, a: f32) -> Color {
    Color { a, ..c }
}
impl Scene {
    pub fn new() -> Self {
        Self {
            back: load(include_bytes!("../../assets/title/back.png")),
            near: load(include_bytes!("../../assets/title/near.png")),
            drift: load(include_bytes!("../../assets/title/drift.png")),
            name: load(include_bytes!("../../assets/title/name.png")),
            puff: puff(),
            stage: hung(),
            hold: vec2(480., 200.),
            released: None,
            part: 0.,
            time: 0.,
        }
    }
    /// 처음으로 돌아가 다시 매달린다.
    pub fn reset(&mut self) {
        self.stage = hung();
        self.released = None;
        self.part = 0.;
    }
    /// 매달린 몸은 게임과 같은 틱으로 움직인다. `fall`은 놓은 뒤 흐른 시간이다.
    pub fn advance(&mut self, play: &mut Play, dt: f32, fall: Option<f32>, calm: bool) {
        if !calm {
            self.time += dt;
        }
        // 처음 몇 틱에 줄을 걸고 흔들림이 자리 잡게 한다.
        while self.stage.ticks < 150 {
            self.tick(play, None, calm);
        }
        if calm {
            return;
        }
        self.part = (self.part + dt * 60.).min(6.);
        while self.part >= 1. {
            self.part -= 1.;
            self.tick(play, fall, calm);
        }
    }
    fn tick(&mut self, play: &mut Play, fall: Option<f32>, calm: bool) {
        let w = &mut self.stage;
        let n = w.ticks;
        // 바람에 밀리는 만큼만 천천히 흔들린다.
        let sway = if calm { 0. } else { (n as f32 * 0.024).sin() };
        let a = Actions {
            hook_held: (4..8).contains(&n),
            hook: n == 4,
            lean: if n < 9 { vec2(0., -1.) } else { Vec2::ZERO },
            axis: if n > 60 && fall.is_none() {
                sway * 0.16
            } else {
                0.
            },
            ..Default::default()
        };
        // 타이틀에서는 뛰어오르지 않고 손만 놓는다. 마지막 흔들림 위치를 보존한다.
        if fall.is_some() && self.released.is_none() {
            self.released = Some(w.line.hero.at - self.hold);
            w.line.rope = crate::hook::Rope::Idle;
            w.player.vy = w.player.vy.max(0.);
        }
        let facing = w.line.hero.face;
        w.step(a, Tuning::default());
        // 늘 도시 쪽을 바라본다. 흔들릴 때마다 돌아서면 부산하다.
        w.player.face = if fall.is_some() { facing } else { -1. };
        if fall.is_some() {
            w.line.hero.face = facing;
            // 방의 바닥은 여기서는 없다. 화면이 따라 내려가므로 몸은 그 자리에서 계속 떨어진다.
            w.player.body.y = w.player.body.y.min(300.);
        }
        if let Some(at) = w.line.anchor() {
            self.hold = at;
        }
        w.events.clear();
        let seen = play.tick(w, true);
        w.echo.paint(seen);
    }
    /// 제목과 단추 뒤의 모든 것. `fall`은 0에서 1.
    pub fn draw(&self, panel: &Panel, show: &Show, fall: f32) {
        let width = panel.width;
        let tall = tall(width);
        let sky = cover(vec2(width, tall), ART);
        let (k, top) = (sky.w / ART.x, sky.y);
        // 떨어질수록 빨라진다. 가까운 것이 먼저 위로 사라진다.
        let drop = fall * fall;
        let (far, mid, close) = (-470. * drop, -700. * drop, -1500. * drop);
        let t = self.time;
        let at = |p: Vec2, lift: f32| p * k + vec2(sky.x, top + lift);
        let paint = |tex: &Texture2D, from: Rect, p: Vec2, c: Color, turn: f32, pivot: Vec2| {
            draw_texture_ex(
                tex,
                p.x,
                p.y,
                c,
                DrawTextureParams {
                    dest_size: Some(from.size() * k),
                    source: Some(from),
                    rotation: turn,
                    pivot: Some(pivot),
                    ..Default::default()
                },
            );
        };
        draw_rectangle(-20., -400., width + 40., 1400., DEEP);
        let all = Rect::new(0., 0., ART.x, ART.y);
        paint(&self.back, all, at(Vec2::ZERO, far), WHITE, 0., Vec2::ZERO);
        let blob = |p: Vec2, size: Vec2, c: Color| {
            draw_texture_ex(
                &self.puff,
                p.x - size.x * 0.5,
                p.y - size.y * 0.5,
                c,
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        };
        // 도시에서 떨어져 나온 탑들. 가라앉다가 줄에 채이듯 멈칫하고, 밑에서 돌이 흐른다.
        let mut x = 0.;
        for (i, r) in DRIFT.into_iter().enumerate() {
            let beat = t * 0.32 + i as f32 * 2.1;
            let sink = beat.sin() * 5. + (beat * 2.7).sin() * 1.3;
            let p = at(r.point(), mid + sink * (0.6 + 0.2 * i as f32));
            let turn = (beat * 0.7).sin() * 0.012;
            let from = Rect::new(x, 0., r.w, r.h);
            paint(&self.drift, from, p, WHITE, turn, p + r.size() * k * 0.5);
            x += r.w + 4.;
            for j in 0..7 {
                let life = (t * 0.16 + j as f32 * 0.143 + i as f32 * 0.37).fract();
                let side = ((j * 37 + i * 11) % 17) as f32 / 17.;
                let q = p + vec2(r.w * (0.12 + 0.36 * side), r.h * 0.86) * k;
                let q = q + vec2(4. * side * life, life * life * 120.);
                let size = 1.2 + ((j * 7 + i) % 3) as f32 * 0.7;
                let c = Color::new(0.1, 0.36, 0.5, (1. - life) * (life * 8.).min(1.) * 0.9);
                draw_poly(q.x, q.y, 4, size, life * 300., c);
            }
        }
        // 도시 사이를 흐르는 안개.
        for i in 0..7 {
            let n = i as f32;
            let wide = width * (0.34 + 0.06 * (n * 1.7).sin());
            let span = width + wide * 2.;
            let x = (n * 0.37 * span + t * (5. + 2.4 * (n % 3.))).rem_euclid(span) - wide;
            let y = 372. + 26. * (n % 3.) + 8. * (t * 0.11 + n).sin();
            let c = Color::new(0.36, 0.72, 0.78, 0.13);
            blob(vec2(x, y + mid), vec2(wide * 1.7, 96. + 14. * (n % 2.)), c);
        }
        // 기운 시계탑은 눈에 겨우 보일 만큼 삐걱인다.
        let creak = ((t * 0.55).sin() + (t * 1.31).sin() * 0.35) * 0.0022 + 0.16 * drop;
        let split = 760.;
        // 기운 만큼 왼쪽으로 밀어 화면 끝에 틈이 나지 않게 한다.
        let foot = at(vec2(90., ART.y), close);
        let slip = vec2(-(4. + 0.16 * drop * ART.y) * k, 0.);
        paint(
            &self.near,
            Rect::new(0., 0., split, ART.y),
            at(Vec2::ZERO, close) + slip,
            WHITE,
            creak,
            foot + slip,
        );
        // 오른쪽 기둥은 눈앞에 있다. 키우고 노치만큼 들여 길잡이가 화면 끝에 닿지 않게 한다.
        let inlet = (panel.notch() / (k * GROW)).min(110.);
        let post = |p: Vec2| {
            let x = ART.x - (ART.x + inlet - p.x) * GROW;
            // 세로가 긴 화면에서는 그림의 양 끝이 잘린다. 기둥은 잘리지 않게 화면 끝에 세운다.
            at(vec2(x, p.y * GROW), close) + vec2(sky.x, 0.)
        };
        // 들인 자리는 기둥을 거울로 이어 메운다.
        for (from, flip) in [(split, false), (ART.x - inlet, true)] {
            let wide = ART.x - from;
            if wide < 0.5 {
                continue;
            }
            let p = post(vec2(if flip { ART.x } else { from }, 0.));
            draw_texture_ex(
                &self.near,
                p.x,
                p.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(wide, ART.y) * GROW * k),
                    source: Some(Rect::new(from, 0., wide, ART.y)),
                    flip_x: flip,
                    ..Default::default()
                },
            );
        }
        for (i, (x, y, r)) in LAMPS.into_iter().enumerate() {
            let mut p = at(vec2(x, y), close);
            if x > split {
                p = post(vec2(x, y));
            } else {
                p = foot + slip + Vec2::from_angle(creak).rotate(p - foot);
            }
            let n = i as f32 * 1.9;
            let flame = 0.8 + 0.12 * (t * 3.1 + n).sin() + 0.08 * (t * 7.7 + n * 3.).sin();
            for (grow, a) in [(2.2, 0.26), (0.9, 0.5)] {
                blob(
                    p,
                    Vec2::splat(r * k * 2. * grow),
                    Color::new(1., 0.72, 0.36, a * flame),
                );
            }
        }
        self.hero(panel, show, post(PEG) - vec2(0., close), fall);
        // 위로 흐르는 불티. 떨어지는 쪽이 도시라는 것을 가장 조용히 말한다.
        for i in 0..46 {
            let n = i as f32;
            let depth = 0.5 + (i * 29 % 50) as f32 / 50.;
            let x = (n * 173.3 + 16. * (t * 0.5 + n).sin()).rem_euclid(width);
            let low = 270. + tall * 0.5 + 20.;
            let y = low - (n * 97.7 + t * 17. * depth + drop * 900. * depth).rem_euclid(tall + 60.);
            let glow = 0.35 + 0.3 * (t * 1.7 + n * 2.3).sin();
            circle(vec2(x, y), depth * 1.5, Color::new(1., 0.84, 0.56, glow));
            if drop > 0.05 {
                let tail = vec2(x, y + 210. * drop * depth);
                line(
                    vec2(x, y),
                    tail,
                    depth * 1.6,
                    Color::new(1., 0.9, 0.74, 0.4 * drop),
                );
            }
        }
        if fall > 0. {
            self.plunge(width, fall);
        }
    }
    /// 게임의 몸과 천과 줄을 그대로 쓴다. 세계의 줄 걸린 자리를 화면의 등 걸이에 맞춘다.
    fn hero(&self, panel: &Panel, show: &Show, peg: Vec2, fall: f32) {
        let line = &self.stage.line;
        let tall = tall(panel.width);
        let size = vec2(panel.width, tall);
        let edge = vec2(0., (540. - tall) * 0.5);
        // 기둥은 위로 지나가지만 몸은 놓은 자리에서 안개 속으로 내려간다.
        let scale = scale(panel.width);
        let shift = match self.released {
            Some(offset) => drop_position(peg + offset * scale, fall) - line.hero.at * scale,
            None => peg - self.hold * scale,
        };
        let from = (edge - shift) / scale;
        let view = Rect::new(from.x, from.y, size.x / scale, size.y / scale);
        let mut camera = Camera2D::from_display_rect(view);
        camera.zoom.y *= -1.;
        set_camera(&camera);
        show.figure(line, 1.);
        let mut screen = Camera2D::from_display_rect(Rect::new(edge.x, edge.y, size.x, size.y));
        screen.zoom.y *= -1.;
        set_camera(&screen);
    }
    /// 떨어지는 동안의 구름과 마지막에 화면을 덮는 안개.
    fn plunge(&self, width: f32, fall: f32) {
        for i in 0..16 {
            let n = i as f32;
            let start = 0.1 + 0.045 * n;
            let k = ((fall - start) / 0.3).clamp(0., 1.);
            if k <= 0. || k >= 1. {
                continue;
            }
            let x = (n * 0.618).fract() * width;
            let size = vec2(width * (0.5 + 0.2 * (n % 3.)), 170. + 60. * (n % 2.));
            let y = 700. - k * 980.;
            draw_texture_ex(
                &self.puff,
                x - size.x * 0.5,
                y - size.y * 0.5,
                Color::new(0.5, 0.78, 0.84, 0.5 * fall),
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }
        let veil = ((fall - 0.26) / 0.50).clamp(0., 1.);
        draw_rectangle(
            -20.,
            -400.,
            width + 40.,
            1400.,
            tint(MURK, veil * veil * (3. - 2. * veil)),
        );
    }
    /// 첫 화면의 제목. `lift`만큼 위로, `alpha`로 흐리게.
    pub fn name(&self, left: f32, lift: f32, alpha: f32) {
        draw_texture_ex(
            &self.name,
            left,
            NAME_AT.y - lift,
            tint(WHITE, alpha),
            DrawTextureParams {
                dest_size: Some(NAME),
                ..Default::default()
            },
        );
    }
    /// 들어선 직후 걷히는 안개. `left`는 1에서 0.
    pub fn clear(&self, width: f32, left: f32) {
        // 같은 구름이 착지 쪽에서도 위로 지나간다. 화면 전환 경계는 완전히 가린다.
        for n in [0., 1., 2., 3.] {
            let size = vec2(width * 0.84, 220. + n * 35.);
            draw_texture_ex(
                &self.puff,
                width * (n * 0.31 - 0.39),
                left * 780. - 420. + n * 78.,
                Color::new(0.52, 0.74, 0.81, 0.36 * left),
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }
        draw_rectangle(
            -20.,
            -400.,
            width + 40.,
            1400.,
            tint(MURK, left * left * (3. - 2. * left)),
        );
    }
}

fn drop_position(start: Vec2, fall: f32) -> Vec2 {
    start + vec2(-95., 520.) * fall.powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_preserves_swing_position_and_descends_into_fog() {
        for start in [vec2(720., 116.), vec2(930., 240.)] {
            let mut last = drop_position(start, 0.);
            assert_eq!(last, start);
            for tick in 1..=43 {
                let at = drop_position(start, tick as f32 / (60. * FALL));
                assert!(at.y > last.y && at.x <= last.x);
                last = at;
            }
            assert!(last.y > start.y + 280.);
        }
    }
}
