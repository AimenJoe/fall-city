use crate::{
    input::{Actions, Begin, Ui},
    route::Room,
    save::Settings as Choices,
    world::World,
};
use macroquad::prelude::*;
const INK: Color = color_u8!(7, 20, 34, 224);
const BRASS: Color = color_u8!(250, 211, 146, 255);
const ICE: Color = color_u8!(127, 250, 223, 255);
const LILAC: Color = color_u8!(207, 175, 255, 255);
/// 지도에 놓는 차례. 마지막 전망대만 윗줄이다.
const PLACES: [(Room, &str); 6] = [
    (Room::A, "회랑"),
    (Room::B, "시장"),
    (Room::C, "동력실"),
    (Room::F, "종탑"),
    (Room::D, "수직로"),
    (Room::E, "전망대"),
];
#[derive(Copy, Clone, PartialEq, Debug)]
#[repr(u32)]
pub enum Page {
    Play,
    Title,
    Pause,
    Map,
    Settings,
    Lab,
    Confirm,
    End,
}
use Page::*;
pub struct Panel {
    #[cfg(not(target_arch = "wasm32"))]
    fingers: std::collections::HashSet<u64>,
    pub page: Page,
    parent: Page,
    focus: usize,
    pub touch: bool,
    pad: bool,
    pub swapped: bool,
    pub large: bool,
    pub quiet: bool,
    /// 이어 할 탐험이 다시 서는 방. 없으면 첫 화면에 이어하기가 없다.
    pub resume: Option<Room>,
    /// 저장하지 않는 연습 중인가.
    pub practice: bool,
    /// 저장 실패 알림이 남은 시간(초).
    pub warning: f32,
    pub gaze: f32,
    stick: Option<(u64, Vec2, Vec2)>,
    held: Vec<(u64, usize)>,
    nav: bool,
    pub sky: Texture2D,
    serif: Font,
    body: Font,
    pub width: f32,
}
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn pointer_sample(k: u32) -> f32;
    fn has_touch() -> u32;
}
fn diamond(x: f32, y: f32, r: f32, c: Color) {
    draw_poly(x, y, 4, r, 0., c)
}
fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c)
}
fn circle(p: Vec2, r: f32, c: Color) {
    draw_circle(p.x, p.y, r, c)
}
fn ring(p: Vec2, r: f32, w: f32, c: Color) {
    draw_circle_lines(p.x, p.y, r, w, c)
}
fn axis(dx: f32) -> f32 {
    dx.signum() * ((dx.abs() - 8.) / 26.).clamp(0., 1.)
}
fn gaze(dy: f32) -> f32 {
    if dy.abs() >= 26. {
        dy.signum()
    } else {
        0.
    }
}
impl Panel {
    pub fn new() -> Self {
        #[cfg(target_arch = "wasm32")]
        let touch = unsafe { has_touch() != 0 };
        #[cfg(not(target_arch = "wasm32"))]
        let touch = cfg!(any(target_os = "android", target_os = "ios"));
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            fingers: Default::default(),
            page: Title,
            parent: Title,
            focus: 0,
            touch,
            pad: false,
            swapped: false,
            large: false,
            quiet: false,
            resume: None,
            practice: false,
            warning: 0.,
            gaze: 0.,
            stick: None,
            held: vec![],
            nav: false,
            width: 960.,
            sky: Texture2D::from_file_with_format(
                include_bytes!("../assets/descent.png"),
                Some(ImageFormat::Png),
            ),
            serif: load_ttf_font_from_bytes(include_bytes!("../assets/type/serif.ttf")).unwrap(),
            body: load_ttf_font_from_bytes(include_bytes!("../assets/type/body.ttf")).unwrap(),
        }
    }
    pub fn settings(&self) -> Choices {
        Choices {
            swapped: self.swapped,
            large: self.large,
            quiet: self.quiet,
        }
    }
    pub fn apply(&mut self, s: Choices) {
        self.swapped = s.swapped;
        self.large = s.large;
        self.quiet = s.quiet;
    }
    pub fn clear(&mut self) {
        self.held.clear();
        self.stick = None;
        self.gaze = 0.;
    }
    pub fn open(&mut self, page: Page) {
        self.clear();
        self.focus = 0;
        self.page = page;
    }
    fn choices(&self) -> &'static [&'static str] {
        match self.page {
            // 연습실은 늘 맨 뒤이고 개발판에만 있다.
            Title | Pause => {
                let all: &[&str] = match (self.page, self.resume) {
                    (Pause, _) => &["계속하기", "지도", "설정", "처음부터", "첫 화면", "연습실"],
                    (_, Some(_)) => &["이어하기", "처음부터", "설정", "연습실"],
                    _ => &["탐험 시작", "설정", "연습실"],
                };
                &all[..all.len() - !cfg!(feature = "dev") as usize]
            }
            Settings => &["공격과 점프 위치", "터치 버튼 크기", "효과음", "돌아가기"],
            Lab => &[
                "훈련 인형",
                "순찰자",
                "도약수",
                "감시자",
                "문지기",
                "혼합 전투",
                "탄성 바닥",
                "탐험",
                "이동 연습",
                "종탑",
                "이동 비교",
                "전투 비교",
                "돌아가기",
            ],
            Confirm => &["취소", "처음부터 시작"],
            Map => &["계속하기"],
            End => &["다시 시작", "첫 화면"],
            Play => &[],
        }
    }
    fn place(&self, i: usize) -> (Vec2, f32) {
        let cx = self.width * 0.5;
        match self.page {
            Title if self.choices().len() > 3 => (vec2(cx - 145., 288. + i as f32 * 57.), 270.),
            Title => (vec2(cx - 145., 304. + i as f32 * 66.), 270.),
            Pause => {
                let top = if cfg!(feature = "dev") { 140. } else { 152. };
                (vec2(cx, top + i as f32 * 60.), 390.)
            }
            Lab => (
                vec2(
                    cx + (i % 3) as f32 * 210. - 210.,
                    168. + (i / 3) as f32 * 68.,
                ),
                194.,
            ),
            Map => (vec2(cx, 463.), 245.),
            End | Confirm => (vec2(cx, 310. + i as f32 * 68.), 300.),
            _ => (vec2(cx, 165. + i as f32 * 66.), 390.),
        }
    }
    fn activate(&mut self, i: usize, ui: &mut Ui) {
        self.parent = if matches!(self.page, Settings | Lab | Confirm) {
            self.parent
        } else {
            self.page
        };
        match self.page {
            Title => match (i, self.resume) {
                (0, None) => {
                    ui.begin = Some(Begin::Fresh);
                    self.open(Play)
                }
                (0, _) => {
                    ui.begin = Some(Begin::Resume);
                    self.open(Play)
                }
                (1, Some(_)) => self.open(Confirm),
                (1, None) | (2, Some(_)) => self.open(Settings),
                _ => self.open(Lab),
            },
            Pause => self.open([Play, Map, Settings, Confirm, Title, Lab][i]),
            Settings => match i {
                0 => self.swapped = !self.swapped,
                1 => self.large = !self.large,
                2 => self.quiet = !self.quiet,
                _ => self.open(self.parent),
            },
            Confirm => {
                if i == 0 {
                    self.open(self.parent)
                } else {
                    ui.begin = Some(if self.parent == Title {
                        Begin::Fresh
                    } else {
                        Begin::Again
                    });
                    self.open(Play)
                }
            }
            End => {
                if i == 0 {
                    ui.begin = Some(Begin::Again);
                }
                self.open(if i == 0 { Play } else { Title })
            }
            Lab =>
            {
                #[cfg(feature = "dev")]
                match i {
                    0..=9 => {
                        ui.scenario = Some(i);
                        ui.reset = true;
                        self.open(Play)
                    }
                    10 => ui.motion = true,
                    11 => ui.toggle = true,
                    _ => self.open(self.parent),
                }
            }
            Map => self.open(Play),
            Play => {}
        }
    }
    fn key(&self, i: usize) -> (Vec2, f32) {
        let s = if self.large { 1.12 } else { 1. };
        let (x, y, r) = [
            (90., 96., 65.),
            (223., 76., 57.),
            (207., 204., 53.),
            (80., 233., 50.),
        ][i];
        (vec2(self.width - 32. - (x - 32.) * s, 540. - y * s), r * s)
    }
    fn action(&self, i: usize) -> usize {
        if self.swapped && i < 2 {
            1 - i
        } else {
            i
        }
    }
    fn pointer(&mut self, kind: u32, id: u64, p: Vec2, a: &mut Actions, ui: &mut Ui) {
        if kind == 5 {
            self.clear();
            return;
        }
        if kind > 2 {
            self.held.retain(|(k, _)| *k != id);
            if self.stick.is_some_and(|s| s.0 == id) {
                // A fast chord may end within one render frame. Keep its
                // direction for the action only, never for movement or look.
                if let Some((_, _, delta)) = self.stick {
                    let direction = gaze(delta.y) as i8;
                    if a.attack {
                        a.aim = direction;
                    }
                    if a.jump {
                        a.drop = direction > 0;
                    }
                }
                self.stick = None;
                self.gaze = 0.;
            }
            return;
        }
        if kind == 2 {
            // Slide out of dash once, without releasing the steering thumb.
            if let Some(j) = self
                .held
                .iter()
                .position(|&(k, i)| k == id && self.action(i) == 2)
            {
                for i in 0..2 {
                    let (c, r) = self.key(i);
                    if p.distance(c) < r {
                        self.held[j].1 = i;
                        if self.action(i) == 1 {
                            a.jump = true;
                        } else {
                            a.attack = true;
                        }
                        break;
                    }
                }
            }
            if let Some((k, o, delta)) = &mut self.stick {
                if *k == id {
                    *delta = p - *o;
                }
            }
            return;
        }
        if self.page != Play {
            for i in 0..self.choices().len() {
                let (q, w) = self.place(i);
                if (p.x - q.x).abs() <= w * 0.5 && (p.y - q.y).abs() < 31. {
                    self.focus = i;
                    self.activate(i, ui);
                    break;
                }
            }
            return;
        }
        if p.y < 105. && p.x > self.width - 193. {
            self.open(if p.x > self.width - 100. { Pause } else { Map });
            return;
        }
        // A replacement thumb can arrive before the old contact ends.
        if p.x < self.width * 0.5 {
            let origin = vec2(120., 441.);
            let o = if p.distance(origin) < 116. { origin } else { p };

            self.stick = Some((id, o, p - o));
            return;
        }
        for i in 0..4 {
            let (q, r) = self.key(i);
            if p.distance(q) <= r + 9. {
                self.held.push((id, i));
                match self.action(i) {
                    0 => a.attack = true,
                    1 => a.jump = true,
                    2 => a.dodge = true,
                    _ => a.echo = true,
                }
                break;
            }
        }
    }
    pub fn poll(&mut self, a: &mut Actions, ui: &mut Ui) {
        self.width = (540. * screen_width() / screen_height().max(1.)).max(960.);
        let scale = self.width / screen_width().max(1.);
        let height = screen_height() * scale;
        let from_screen = |p: Vec2| p * scale - vec2(0., (height - 540.) / 2.);
        if ui.pad || get_last_key_pressed().is_some() {
            self.touch = false;
            self.pad = ui.pad;
            self.clear();
        }
        let initial = self.page;
        #[cfg(target_arch = "wasm32")]
        unsafe {
            loop {
                let kind = pointer_sample(0) as u32;
                if kind == 0 {
                    break;
                }
                let id = pointer_sample(1) as u64;
                let pos = vec2(
                    pointer_sample(2) * screen_width(),
                    pointer_sample(3) * screen_height(),
                );
                pointer_sample(4);
                if kind == 1 {
                    self.touch = true;
                    self.pad = false
                }
                self.pointer(kind, id, from_screen(pos), a, ui)
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        for t in touches() {
            let k = match t.phase {
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    self.fingers.remove(&t.id);
                    4
                }
                _ if self.fingers.insert(t.id) => 1,
                _ => 2,
            };
            if k == 1 {
                self.touch = true;
                self.pad = false
            }
            self.pointer(k, t.id, from_screen(t.position / screen_dpi_scale()), a, ui);
        }
        if is_mouse_button_pressed(MouseButton::Left) && !self.touch {
            let p = from_screen(mouse_position().into());
            if self.page != Play || (p.y < 105. && p.x > self.width - 193.) {
                self.pointer(1, u64::MAX, p, a, ui)
            } else {
                a.attack = true;
            }
        }
        if !self.touch {
            a.dodge |= is_mouse_button_pressed(MouseButton::Right);
        }
        let n = self.choices().len();
        let vertical = ui.up || ui.down;
        if initial == self.page {
            if ui.back || ui.map {
                self.open(match self.page {
                    End => End,
                    Play if ui.map => Map,
                    Play => Pause,
                    Settings | Lab | Confirm => self.parent,
                    Title => Title,
                    _ => Play,
                });
            } else if n > 0 {
                if vertical && !self.nav {
                    self.focus = (self.focus + if ui.up { n - 1 } else { 1 }) % n;
                }
                if ui.accept || a.jump || a.attack {
                    self.activate(self.focus, ui)
                } else if a.dodge {
                    self.open(match self.page {
                        Settings | Lab | Confirm => self.parent,
                        Title => Title,
                        _ => Play,
                    });
                }
            }
        }
        self.nav = vertical;
        if initial != Play || self.page != Play {
            *a = Actions::default();
            ui.up = false;
            ui.down = false;
            #[cfg(feature = "dev")]
            {
                ui.increase = false;
                ui.decrease = false;
            }
        } else {
            self.gaze = ui.gaze;
            if let Some((_, _, v)) = self.stick {
                a.axis = axis(v.x);
                self.gaze = gaze(v.y);
            }
            a.vertical = self.gaze as i8;
            if a.aim == 0 {
                a.aim = a.vertical;
            }
            a.drop |= a.vertical > 0;
            a.jump_held |= self.held.iter().any(|(_, i)| self.action(*i) == 1);
        }
    }
    fn label(&self, s: &str, p: Vec2, size: u16, c: Color, ornate: bool) {
        let font = if ornate { &self.serif } else { &self.body };
        let m = measure_text(s, Some(font), size, 1.);
        let x = p.x - m.width * 0.5;
        let y = p.y + m.offset_y - m.height * 0.5;
        for (dy, col) in [(2., Color::new(0., 0., 0., 0.55)), (0., c)] {
            draw_text_ex(
                s,
                x,
                y + dy,
                TextParams {
                    font: Some(font),
                    font_size: size,
                    color: col,
                    ..Default::default()
                },
            );
        }
    }
    pub fn background(&self, w: &World) {
        let width = self.width;
        let h = width * 9. / 16.;
        draw_texture_ex(
            &self.sky,
            0.,
            (540. - h) * 0.34,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(width, h)),
                ..Default::default()
            },
        );
        if self.page == Title {
            return;
        }
        let shade = [
            (5, 22, 35),
            (57, 18, 43),
            (7, 52, 45),
            (63, 21, 11),
            (37, 17, 68),
        ][(w.route.room as usize).saturating_sub(2) % 5];
        draw_rectangle(
            0.,
            0.,
            width,
            540.,
            Color::from_rgba(shade.0, shade.1, shade.2, 88),
        );
        for i in 0..62 {
            let t = w.ticks as f32 * 0.01 + i as f32;
            let x = ((i * 173) as f32 + 14. * t.sin()) % width;
            let y = 500. - ((i * 97) as f32 + t * 9.) % 435.;
            draw_circle(x, y, 1. + t.cos() * 0.6, Color::new(1., 0.85, 0.54, 0.62));
        }
    }
    fn hud(&self, w: &World) {
        let width = self.width;
        let x = width * 0.5;
        let v = vec2(80., 61.);
        circle(v, 36., INK);
        ring(v, 33., 2., BRASS);
        for i in 0..12 {
            let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.);
            line(v + dir * 25., v + dir * 30., 2., BRASS);
        }
        line(v, v + vec2(0., -21.), 3., WHITE);
        line(
            v,
            v + Vec2::from_angle(
                w.echo.charge() * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2,
            ) * 17.,
            3.,
            LILAC,
        );
        diamond(v.x, v.y, 5., BRASS);
        for j in 0..6 {
            let x = 130. + j as f32 * 24.;
            diamond(x, 51., 14., INK);
            diamond(x, 51., 10., if j < w.player.hp { ICE } else { DARKGRAY });
        }
        draw_rectangle(118., 73., 145., 8., INK);
        draw_rectangle(120., 75., 141. * w.echo.charge(), 4., LILAC);
        for i in 0..2 {
            let p = vec2(width - 72. - i as f32 * 78., 60.);
            circle(p, 31., INK);
            ring(p, 30., 1.6, BRASS);
            if i == 0 {
                for a in [-5., 5.] {
                    draw_rectangle(p.x + a - 2., p.y - 9., 4., 18., BRASS);
                }
            } else {
                for k in 0..3 {
                    let a = p + vec2(-15. + k as f32 * 10., if k == 1 { -7. } else { -13. });
                    let b = a + vec2(10., if k == 1 { -6. } else { 6. });
                    line(a, b, 2., BRASS);
                    line(a, a + vec2(0., 20.), 2., BRASS);
                    line(a + vec2(0., 20.), b + vec2(0., 20.), 2., BRASS);
                }
                line(p + vec2(15., -7.), p + vec2(15., 13.), 2., BRASS);
            }
        }
        use crate::route::Room::*;
        let hint = match w.route.room {
            A if !w.route.ability => "끊어진 회랑   ·   오른쪽으로 이동",
            A if w.route.shortcut => "윗길을 따라 왼쪽 전망대로",
            B => "잔상으로 돌아가면 공격이 반복됩니다",
            C if !w.route.ability => "금빛 장치를 지나 바닥을 깨우세요",
            C => "금빛 빗금 위에 착지하면 솟아오릅니다",
            F if w.route.gate => "문이 열렸습니다",
            F if w.route.rung => "잔상이 종을 다시 치는 동안 문으로",
            F => "종을 치면 문이 잠깐 열립니다",
            D => "금빛 바닥에서 뛰어올라 왼쪽 윗길로",
            E => "왼쪽은 관측등   ·   오른쪽은 출구",
            Lab => "금빛 바닥에 착지하세요",
            Drill => "짧게 또는 길게 점프",
            _ => "",
        };
        if !hint.is_empty() {
            draw_rectangle(x - 185., 31., 370., 44., INK);
            diamond(x - 185., 53., 5., BRASS);
            diamond(x + 185., 53., 5., BRASS);
            self.label(hint, vec2(x, 53.), 20, WHITE, false);
        }
        if !self.touch {
            return;
        }
        let (o, delta) = self
            .stick
            .map_or((vec2(120., 441.), Vec2::ZERO), |(_, o, x)| (o, x));
        circle(o, 94., Color::new(0.02, 0.06, 0.1, 0.47));
        ring(o, 91., 2., Color::new(0.9, 0.88, 0.72, 0.67));
        for d in [-1., 1.] {
            let p = o + vec2(d * 62., 0.);
            for h in [-1., 1.] {
                line(p, p + vec2(-10. * d, h * 11.), 3., WHITE)
            }
        }
        for d in [-1., 1.] {
            let q = o + vec2(0., d * 62.);
            for x in [-11., 11.] {
                line(q, q + vec2(x, -10. * d), 3., ICE);
            }
        }
        let thumb = o + delta.clamp_length_max(44.);
        circle(thumb, 37., INK);
        ring(thumb, 35., 3., ICE);
        diamond(thumb.x, thumb.y, 8., ICE);
        for i in 0..4 {
            let (p, r) = self.key(i);
            let act = self.action(i);
            let c = match act {
                0 => BRASS,
                1 => ICE,
                2 if w.player.cooldown > 0 => GRAY,
                3 if w.echo.ready() => LILAC,
                3 => GRAY,
                _ => WHITE,
            };
            circle(
                p,
                r,
                if self.held.iter().any(|(_, k)| *k == i) {
                    color_u8!(41, 103, 117, 240)
                } else {
                    Color::new(0.02, 0.07, 0.12, 0.69)
                },
            );
            ring(p, r - 1., 3., c);
            ring(p, r - 6., 1., c);
            match act {
                0 => {
                    let d = vec2(1., -1.);
                    let a = p - d * 9.;
                    draw_triangle(a + vec2(-5., -5.), a + vec2(5., 5.), p + d * 25., c);
                    line(a, p - d * 21., 5., c);
                    line(a - vec2(10., 10.), a + vec2(10., 10.), 4., c);
                    diamond(p.x - 22., p.y + 22., 4., c);
                }
                1 => {
                    for dy in [-7., 6.] {
                        let a = p + vec2(0., dy - 9.);
                        for d in [-1., 1.] {
                            line(a, a + vec2(d * 15., 15.), 4., c)
                        }
                    }
                }
                2 => {
                    for dx in [-10., 4.] {
                        let a = p + vec2(dx + 9., 0.);
                        for d in [-1., 1.] {
                            line(a, a + vec2(-12., d * 15.), 4., c)
                        }
                    }
                }
                _ => {
                    for dx in [-7., 7.] {
                        ring(p + vec2(dx, 0.), 13., 4., c)
                    }
                    diamond(p.x, p.y, 5., c);
                }
            }
        }
    }
    pub fn draw(&self, w: &World, modern: bool) {
        self.screen(w, modern);
        if self.warning > 0. {
            let p = vec2(self.width / 2., if self.page == Play { 112. } else { 30. });
            draw_rectangle(p.x - 185., p.y - 20., 370., 40., INK);
            draw_rectangle_lines(p.x - 185., p.y - 20., 370., 40., 2., LILAC);
            self.label("이 기기에 저장하지 못했습니다", p, 20, WHITE, false);
        }
    }
    fn screen(&self, w: &World, modern: bool) {
        let x = self.width / 2.;
        if self.page == Play {
            self.hud(w);
            return;
        }
        if self.page == Title {
            for i in 0..90 {
                draw_rectangle(
                    self.width * i as f32 / 90.,
                    0.,
                    self.width / 90.,
                    540.,
                    Color::new(0.01, 0.055, 0.10, 0.81 * (1. - i as f32 / 94.).powf(1.25)),
                );
            }
            let c = x - 145.;
            self.label("F A L L    C I T Y", vec2(c, 105.), 24, BRASS, true);
            self.label("추락하는 도시", vec2(c, 177.), 73, WHITE, true);
            for d in [-1., 1.] {
                draw_line(c + d * 20., 243., c + d * 156., 243., 1.4, BRASS);
                diamond(c + d * 156., 243., 3., BRASS);
            }
            diamond(c, 243., 9., BRASS);
            diamond(c, 243., 6., INK);
            self.label(
                if cfg!(feature = "dev") {
                    "0.1.7   /   LAB"
                } else {
                    "0.1.7"
                },
                vec2(self.width - 109., 501.),
                18,
                WHITE,
                false,
            );
        } else {
            draw_rectangle(
                0.,
                0.,
                self.width,
                540.,
                Color::new(0.01, 0.043, 0.08, 0.88),
            );
            let title = match self.page {
                Map => "도시 지도",
                Settings => "설정",
                Lab => "연습실",
                Confirm => "진행을 초기화할까요?",
                End if w.cleared => "첫 하강 완료",
                End => "쓰러졌습니다",
                _ => "잠시 멈춤",
            };
            self.label(title, vec2(x, 85.), 43, BRASS, true);
            if self.page == Map {
                if w.route.shortcut {
                    draw_line(x - 292., 174., x - 292., 340., 2., BRASS);
                    draw_line(x - 292., 340., x + 292., 340., 2., BRASS);
                    draw_line(x + 292., 340., x + 292., 276., 2., BRASS);
                }
                for (i, (room, place)) in PLACES.iter().enumerate() {
                    let upper = *room == Room::E;
                    if upper && !w.route.shortcut {
                        continue;
                    }
                    let px = x - 292. + if upper { 0. } else { i as f32 * 146. };
                    let y = if upper { 174. } else { 276. };
                    if i > 0 && !upper {
                        draw_line(px - 87., y, px - 59., y, 2., BRASS);
                    }
                    let cur = w.route.room == *room;
                    draw_rectangle(px - 58., y - 27., 116., 54., INK);
                    draw_rectangle_lines(
                        px - 58.,
                        y - 27.,
                        116.,
                        54.,
                        if cur { 5. } else { 2. },
                        if cur { ICE } else { BRASS },
                    );
                    self.label(
                        if w.visited & (1 << *room as u16) == 0 {
                            "?"
                        } else {
                            place
                        },
                        vec2(px, y),
                        22,
                        if cur { ICE } else { WHITE },
                        false,
                    );
                }
                self.label(
                    "청록색은 현재 위치   ·   금색은 연결 통로",
                    vec2(x, 386.),
                    21,
                    WHITE,
                    false,
                );
            }
            if self.page == End {
                self.label(
                    if w.route.reward {
                        "관측등을 밝혔습니다"
                    } else {
                        "다시 도전해 보세요"
                    },
                    vec2(x, 200.),
                    23,
                    WHITE,
                    false,
                );
            }
        }
        for (i, name) in self.choices().iter().enumerate() {
            let (p, width) = self.place(i);
            let active = i == self.focus;
            let c = if active {
                BRASS
            } else {
                Color::from_rgba(207, 224, 226, 255)
            };
            draw_rectangle(
                p.x - width / 2.,
                p.y - 26.,
                width,
                52.,
                if active {
                    color_u8!(19, 54, 65, 241)
                } else {
                    INK
                },
            );
            draw_rectangle_lines(
                p.x - width / 2.,
                p.y - 26.,
                width,
                52.,
                if active { 3. } else { 1. },
                c,
            );
            if active {
                for d in [-1., 1.] {
                    diamond(p.x + d * width / 2., p.y, 6., c);
                }
            }
            let suffix = match (self.page, i) {
                (Title, 0) => self
                    .resume
                    .and_then(|r| PLACES.iter().find(|(room, _)| *room == r))
                    .map_or("", |(_, name)| name),
                (Settings, 0) => {
                    if self.swapped {
                        "   전환"
                    } else {
                        "   기본"
                    }
                }
                (Settings, 1) => {
                    if self.large {
                        "   크게"
                    } else {
                        "   보통"
                    }
                }
                (Settings, 2) => {
                    if self.quiet {
                        "   끔"
                    } else {
                        "   켬"
                    }
                }
                (Lab, 10) => {
                    if modern {
                        " NEW"
                    } else {
                        " OLD"
                    }
                }
                _ => "",
            };
            let gap = if self.page == Title && !suffix.is_empty() {
                "   "
            } else {
                ""
            };
            self.label(&format!("{name}{gap}{suffix}"), p, 24, c, true);
        }
        if self.practice && !matches!(self.page, Title | Lab) {
            self.label(
                "연습 중에는 저장하지 않습니다",
                vec2(x, 30.),
                18,
                LILAC,
                false,
            );
        }
        if self.page == Pause {
            self.label(
                "위 + 공격   ·   공중 아래 + 공격   ·   발판 아래 + 점프   ·   대시 중 공격 / 점프",
                vec2(x, 474.),
                18,
                ICE,
                false,
            );
        }
        let hint = if self.touch {
            "왼쪽을 밀어 이동   ·   검 공격    》 회피    ↑ 점프    ◎ 잔상"
        } else if self.pad {
            "A 점프    X 공격    B 회피    RT 잔상    L3 지도    Start 메뉴"
        } else {
            "A D 이동    Space 점프    J 공격    K 회피    L 잔상    P 지도    Esc 메뉴"
        };
        self.label(hint, vec2(x, 510.), 18, WHITE, false);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vertical_gaze_has_neutral_zone() {
        assert_eq!(gaze(-50.), -1.);
        assert_eq!(gaze(20.), 0.);
        assert_eq!(gaze(50.), 1.);
    }
    #[test]
    fn stick_dead_zone_and_reverse() {
        assert_eq!(axis(7.), 0.);
        assert_eq!(axis(54.), 1.);
        assert_eq!(axis(-54.), -1.);
    }
}
