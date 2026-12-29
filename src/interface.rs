use crate::{
    input::{Actions, Begin, Ui},
    route::Room,
    save::Settings as Choices,
    world::World,
};
use macroquad::prelude::*;
use std::{cell::RefCell, collections::HashSet};
const INK: Color = color_u8!(7, 20, 34, 224);
const BRASS: Color = color_u8!(250, 211, 146, 255);
const ICE: Color = color_u8!(127, 250, 223, 255);
const LILAC: Color = color_u8!(207, 175, 255, 255);
/// 방금 쓴 기술의 이름 칸. 체력 위에 두어 터치 화면에서 왼쪽 문 표지를 비킨다.
const BADGE: Rect = Rect::new(114., 5., 154., 28.);
/// 거점에 닿은 순간 안내 아래에 잠깐 띄우는 말.
const ARRIVED: &str = "거점 도착";
/// 지도에 놓는 차례. 마지막 전망대만 윗줄이다.
const PLACES: [(Room, &str); 6] = [
    (Room::A, "회랑"),
    (Room::B, "시장"),
    (Room::C, "동력실"),
    (Room::F, "종탑"),
    (Room::D, "수직로"),
    (Room::E, "전망대"),
];
fn place_name(room: Room) -> &'static str {
    PLACES
        .iter()
        .find(|p| p.0 == room)
        .map_or("연습실", |p| p.1)
}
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
    Armory,
}
use Page::*;
pub struct Panel {
    #[cfg(not(target_arch = "wasm32"))]
    fingers: std::collections::HashSet<u64>,
    pub page: Page,
    parent: Page,
    focus: usize,
    parent_focus: usize,
    pub touch: bool,
    pad: bool,
    pub swapped: bool,
    pub large: bool,
    pub quiet: bool,
    pub hide_tips: bool,
    pub weapon: crate::combat::Weapon,
    pub guide: crate::guide::Guide,
    /// 이어 할 탐험이 다시 서는 방. 없으면 첫 화면에 이어하기가 없다.
    pub resume: Option<Room>,
    /// 저장하지 않는 연습 중인가.
    pub practice: bool,
    /// 갈고리를 누르던 손가락이 떼지 않고 끊겼는가. main이 읽고 지운다.
    pub cut: bool,
    /// 저장 실패 알림이 남은 시간(초).
    pub warning: f32,
    pub gaze: f32,
    stick: Option<(u64, Vec2, Vec2)>,
    held: Vec<(u64, usize)>,
    /// 위아래와 좌우를 이미 누르고 있었는지. 한쪽을 누른 채 다른 쪽을 새로 누를 수 있다.
    nav: [bool; 2],
    pub sky: Texture2D,
    district: crate::district::Scene,
    serif: Font,
    body: Font,
    /// 이미 글꼴 판에 올린 글자. 글꼴, 화면 밀도까지 곱한 크기, 글자.
    inked: RefCell<HashSet<(bool, u16, char)>>,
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
/// 패드 스틱의 방향은 그대로 두고, 가운데의 헐거운 자리와 끝까지 안 밀리는 자리만 걷어 낸다.
fn lean(v: Vec2) -> Vec2 {
    v.normalize_or_zero() * ((v.length() - 0.15) / 0.7).clamp(0., 1.)
}
fn gaze(dy: f32) -> f32 {
    if dy.abs() >= 26. {
        dy.signum()
    } else {
        0.
    }
}
/// 오른쪽 위의 멈춤(0)과 지도(1) 버튼의 자리와 반지름.
fn corner(width: f32, i: usize) -> (Vec2, f32) {
    (vec2(width - 72. - i as f32 * 78., 60.), 31.)
}
/// 반지름 `r`인 고리가 오른쪽 위 버튼에 걸리면 닿지 않을 만큼만 내린다.
pub fn below_corner(at: Vec2, r: f32, width: f32) -> Vec2 {
    (0..2).fold(at, |at, i| {
        let (p, own) = corner(width, i);
        let (reach, dx) = (r + own + 3., at.x - p.x);
        if dx.abs() < reach {
            vec2(at.x, at.y.max(p.y + (reach * reach - dx * dx).sqrt()))
        } else {
            at
        }
    })
}
/// 갈고리 버튼의 차례.
const HOOK: usize = 4;
/// 터치 버튼의 자리와 반지름. 차례는 공격, 점프, 회피, 잔상, 갈고리다.
fn button(width: f32, large: bool, i: usize) -> (Vec2, f32) {
    let s = if large { 1.12 } else { 1. };
    let (x, y, r) = [
        (90., 96., 65.),
        (223., 76., 57.),
        (207., 204., 53.),
        (190., 338., 50.),
        (84., 238., 54.),
    ][i];
    (vec2(width - 32. - (x - 32.) * s, 540. - y * s), r * s)
}
/// 터치 버튼 안의 그림. 차례는 공격, 점프, 회피, 잔상, 갈고리다.
fn emblem(act: usize, p: Vec2, c: Color) {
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
        4 => {
            let d = vec2(0.707, -0.707);
            ring(p, 10., 5., c);
            line(p - d * 7., p - d * 28., 4., c);
            draw_triangle(
                p + d * 32.,
                p + d * 9. + d.perp() * 8.,
                p + d * 9. - d.perp() * 8.,
                c,
            );
        }
        _ => {
            for dx in [-7., 7.] {
                ring(p + vec2(dx, 0.), 13., 4., c)
            }
            diamond(p.x, p.y, 5., c);
        }
    }
}
/// 화면 좌표에서 조작부에 닿기 전에 서서히 카메라를 따라 보낸다.
/// 원점은 스틱 중심 120, 바깥 고리 96. 움직임과 충돌은 월드 좌표 그대로다.
fn touch_shift(screen_x: f32, right: f32, margin: f32) -> f32 {
    fn ease(distance: f32) -> f32 {
        const RAMP: f32 = 94.;
        if distance >= RAMP {
            distance
        } else {
            (distance + RAMP).max(0.).powi(2) / (4. * RAMP)
        }
    }
    ease(screen_x - right + margin) - ease(216. + margin - screen_x)
}
#[cfg(test)]
pub(crate) fn hook_shift(x: f32, width: f32) -> f32 {
    thumb_shift(x + 480. - width * 0.5, width, true)
}
fn thumb_shift(x: f32, width: f32, large: bool) -> f32 {
    let (jump, r) = button(width, large, 1);
    touch_shift(x - 480. + width * 0.5, jump.x - r, 72.)
}
/// 감시자의 탄은 선 사람의 머리 위로 지나간다. 뛰어올라 정면으로 베어야 닿는다.
fn shot_tip(w: &World) -> (&'static str, usize) {
    (
        "점프해서 날아오는 탄을 정면으로 베기",
        w.player.grounded as usize,
    )
}
/// 이번에 새로 누른 쪽.
fn pressed(was: [bool; 2], now: [bool; 2]) -> [bool; 2] {
    [now[0] && !was[0], now[1] && !was[1]]
}
// 두 열의 첫 화면과 세 열의 연습실은 실제 배치대로 이동한다.
fn menu_step(page: Page, i: usize, n: usize, up: bool, down: bool, x: f32) -> usize {
    if page == Title && cfg!(feature = "dev") {
        let left = n - 1;
        if !up && !down {
            return if x > 0. && i < left {
                left
            } else if x < 0. && i >= left {
                i - left
            } else {
                i
            };
        }
        let (start, len) = if i < left { (0, left) } else { (left, 1) };
        return start + (i - start + if up { len - 1 } else { 1 }) % len;
    }
    if page == Lab {
        if up {
            return if i < 3 { n - 1 } else { i - 3 };
        }
        if down {
            return if i == n - 1 { 0 } else { (i + 3).min(n - 1) };
        }
        if i == n - 1 {
            return i;
        }
        return i / 3 * 3 + (i % 3 + if x > 0. { 1 } else { 2 }) % 3;
    }
    (i + if up { n - 1 } else { 1 }) % n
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
            parent_focus: 0,
            touch,
            pad: false,
            swapped: false,
            large: false,
            quiet: false,
            hide_tips: false,
            weapon: Default::default(),
            guide: Default::default(),
            resume: None,
            practice: false,
            cut: false,
            warning: 0.,
            gaze: 0.,
            stick: None,
            held: vec![],
            nav: [false; 2],
            width: 960.,
            district: crate::district::Scene::new(),
            sky: Texture2D::from_file_with_format(
                include_bytes!("../assets/descent.png"),
                Some(ImageFormat::Png),
            ),
            serif: load_ttf_font_from_bytes(include_bytes!("../assets/type/serif.ttf")).unwrap(),
            body: load_ttf_font_from_bytes(include_bytes!("../assets/type/body.ttf")).unwrap(),
            inked: Default::default(),
        }
    }
    pub fn settings(&self) -> Choices {
        Choices {
            swapped: self.swapped,
            large: self.large,
            quiet: self.quiet,
            hide_tips: self.hide_tips,
            weapon: self.weapon,
        }
    }
    pub fn apply(&mut self, s: Choices) {
        self.swapped = s.swapped;
        self.large = s.large;
        self.quiet = s.quiet;
        self.hide_tips = s.hide_tips;
        self.weapon = s.weapon;
    }
    pub fn clear(&mut self) {
        self.cut |= self.held.iter().any(|(_, i)| self.action(*i) == HOOK);
        self.held.clear();
        self.stick = None;
        self.gaze = 0.;
    }
    pub fn open(&mut self, page: Page) {
        self.clear();
        let returning = matches!(self.page, Settings | Lab | Map | Armory) && page == self.parent;
        self.page = page;
        self.focus = if returning {
            self.parent_focus
                .min(self.choices().len().saturating_sub(1))
        } else {
            0
        };
    }
    fn choices(&self) -> &'static [&'static str] {
        match self.page {
            Pause if cfg!(feature = "dev") => &[
                "계속하기",
                "지도",
                "무기와 기술",
                "설정",
                "첫 화면",
                "연습실",
                "처음부터",
            ],
            Pause => &[
                "계속하기",
                "지도",
                "무기와 기술",
                "설정",
                "첫 화면",
                "처음부터",
            ],
            Title => {
                let all: &[&str] = if self.resume.is_some() {
                    &["이어하기", "설정", "무기와 연습", "처음부터", "연습실"]
                } else {
                    &["탐험 시작", "설정", "무기와 연습", "연습실"]
                };
                if cfg!(feature = "dev") {
                    all
                } else {
                    &all[..all.len() - 1]
                }
            }
            Armory if self.parent == Title => &["검", "창", "망치", "연습 시작", "돌아가기"],
            Armory => &["검", "창", "망치", "돌아가기"],
            Settings => &[
                "공격과 점프 위치",
                "터치 버튼 크기",
                "효과음",
                "플레이 안내",
                "돌아가기",
            ],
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
                "돌아가기",
            ],
            Confirm => &["취소", "처음부터 시작"],
            Map if self.parent == Pause => &["메뉴로 돌아가기"],
            Map => &["계속하기"],
            End => &["다시 시작", "첫 화면"],
            Play => &[],
        }
    }
    fn place(&self, i: usize) -> (Vec2, f32) {
        let cx = self.width * 0.5;
        match self.page {
            Title if cfg!(feature = "dev") && i + 1 == self.choices().len() => {
                (vec2(cx + 232., 345.), 270.)
            }
            Armory => (vec2(cx - 218., 148. + i as f32 * 60.), 248.),
            Title => (vec2(cx - 145., 288. + i as f32 * 57.), 270.),
            Pause => {
                let top = 145.;
                (vec2(cx - 202., top + i as f32 * 58.), 301.)
            }
            Lab => (
                vec2(
                    cx + (i % 3) as f32 * 210. - 210.,
                    161. + (i / 3) as f32 * 69.,
                ),
                194.,
            ),
            Map => (vec2(cx, 463.), 245.),
            End | Confirm => (vec2(cx, 310. + i as f32 * 68.), 300.),
            _ => (vec2(cx, 165. + i as f32 * 66.), 470.),
        }
    }
    fn activate(&mut self, i: usize, ui: &mut Ui) {
        if !matches!(self.page, Settings | Lab | Confirm | Map | Armory) {
            self.parent = self.page;
            self.parent_focus = i;
        }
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
                (1, _) => self.open(Settings),
                (2, _) => self.open(Armory),
                (3, Some(_)) => self.open(Confirm),
                _ => self.open(Lab),
            },
            Pause => self.open(match i {
                0 => Play,
                1 => Map,
                2 => Armory,
                3 => Settings,
                4 => Title,
                5 if cfg!(feature = "dev") => Lab,
                _ => Confirm,
            }),
            Armory => match i {
                0..=2 => self.weapon = crate::combat::Weapon::ALL[i],
                3 if self.parent == Title => {
                    ui.train = true;
                    self.open(Play)
                }
                _ => self.open(self.parent),
            },
            Settings => match i {
                0 => self.swapped = !self.swapped,
                1 => self.large = !self.large,
                2 => self.quiet = !self.quiet,
                3 => self.hide_tips = !self.hide_tips,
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
            End => self.open(if i == 0 { Confirm } else { Title }),
            Lab =>
            {
                #[cfg(feature = "dev")]
                match i {
                    0..=9 => {
                        ui.scenario = Some(crate::scene::Scene::pick(i));
                        ui.reset = true;
                        self.open(Play)
                    }
                    _ => self.open(self.parent),
                }
            }
            Map => self.open(self.parent),
            Play => {}
        }
    }
    fn key(&self, i: usize) -> (Vec2, f32) {
        button(self.width, self.large, i)
    }
    /// 화면에 놓인 터치 버튼의 수.
    fn keys(&self) -> usize {
        5
    }
    pub fn thumb_shift(&self, x: f32) -> f32 {
        thumb_shift(x, self.width, self.large)
    }
    /// 진짜 마우스를 누르면 터치 화면을 거둔다. 다시 손가락을 대면 돌아온다.
    fn use_mouse(&mut self) {
        if self.touch {
            self.touch = false;
            self.clear();
        }
    }
    fn action(&self, i: usize) -> usize {
        if self.swapped && i < 2 {
            1 - i
        } else {
            i
        }
    }
    fn menu_hit(&self, p: Vec2) -> bool {
        p.y < 105. && p.x > self.width - 193.
    }
    fn pointer(&mut self, kind: u32, id: u64, p: Vec2, a: &mut Actions, ui: &mut Ui) {
        if kind == 5 {
            self.clear();
            // 창을 벗어나면 누르고 있던 글쇠의 뗌도 오지 않는다.
            self.cut = true;
            return;
        }
        if kind > 2 {
            let hook = |(k, i): &(u64, usize)| *k == id && self.action(*i) == HOOK;
            self.cut |= kind == 4 && self.held.iter().any(hook);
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
                if (p.x - q.x).abs() <= w * 0.5 && (p.y - q.y).abs() <= 27. {
                    self.focus = i;
                    self.activate(i, ui);
                    break;
                }
            }
            return;
        }
        if self.menu_hit(p) {
            self.parent = Play;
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
        for i in 0..self.keys() {
            let (q, r) = self.key(i);
            if p.distance(q) <= r + 9. {
                self.held.push((id, i));
                match self.action(i) {
                    0 => a.attack = true,
                    1 => a.jump = true,
                    2 => a.dodge = true,
                    3 => a.echo = true,
                    _ => a.hook = true,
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
        if screen_height() > screen_width() {
            self.clear();
            #[cfg(target_arch = "wasm32")]
            unsafe {
                while pointer_sample(0) != 0. {
                    pointer_sample(4);
                }
            }
            *a = Actions::default();
            *ui = Ui::default();
            return;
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
                // 손가락 뒤에 따라오는 가짜 마우스는 touch.js가 거르므로 6은 진짜 마우스다.
                if kind == 6 {
                    self.use_mouse();
                    continue;
                }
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
                    if t.phase == TouchPhase::Ended {
                        3
                    } else {
                        4
                    }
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
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if is_mouse_button_pressed(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Right)
        {
            self.use_mouse();
        }
        if is_mouse_button_pressed(MouseButton::Left) && !self.touch {
            let p = from_screen(mouse_position().into());
            if self.page != Play || self.menu_hit(p) {
                self.pointer(1, u64::MAX, p, a, ui)
            } else {
                a.attack = true;
            }
        }
        if !self.touch {
            a.hook_held |= is_mouse_button_down(MouseButton::Right);
            a.hook |= is_mouse_button_pressed(MouseButton::Right);
        }
        let n = self.choices().len();
        let vertical = ui.up || ui.down;
        let horizontal = a.axis.abs() > 0.65
            && (self.page == Lab || (self.page == Title && cfg!(feature = "dev")));
        if initial == self.page {
            if ui.back || ui.map {
                if self.page == Play {
                    self.parent = Play;
                }
                self.open(match self.page {
                    End => End,
                    Play if ui.map => Map,
                    Play => Pause,
                    Settings | Lab | Confirm | Map | Armory => self.parent,
                    Title => Title,
                    _ => Play,
                });
            } else if n > 0 {
                // 시작을 누르는 프레임에 미리 잡은 이동 방향으로 다른 열을 열지 않는다.
                let accept = ui.accept || a.jump || a.attack;
                let [turn, slide] = pressed(self.nav, [vertical, horizontal]);
                if !accept && (turn || slide) {
                    let (up, down) = (turn && ui.up, turn && ui.down);
                    self.focus = menu_step(self.page, self.focus, n, up, down, a.axis);
                }
                if accept {
                    self.activate(self.focus, ui)
                } else if a.dodge {
                    self.open(match self.page {
                        Settings | Lab | Confirm | Map | Armory => self.parent,
                        Title => Title,
                        End => End,
                        _ => Play,
                    });
                }
            }
        }
        self.nav = [vertical, horizontal];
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
            a.hook_held |= self.held.iter().any(|(_, i)| self.action(*i) == HOOK);
            a.lean = self.tilt(a);
        }
    }
    /// 글자의 크기를 재고 글꼴 판에 올린다. 판이 가득 차면 macroquad는 앞의 판을 지우고
    /// 두 배로 다시 만든다. 그 전에 그린 글자가 지운 판을 찾지 않게 먼저 화면에 내보낸다.
    fn measure(&self, s: &str, size: u16, ornate: bool) -> TextDimensions {
        let px = (size as f32 * screen_dpi_scale()).ceil() as u16;
        let mut inked = self.inked.borrow_mut();
        let old = inked.len();
        inked.extend(s.chars().map(|c| (ornate, px, c)));
        if inked.len() > old {
            unsafe { get_internal_gl() }.flush();
        }
        let font = if ornate { &self.serif } else { &self.body };
        measure_text(s, Some(font), size, 1.)
    }
    fn label(&self, s: &str, p: Vec2, size: u16, c: Color, ornate: bool) {
        let m = self.measure(s, size, ornate);
        let font = if ornate { &self.serif } else { &self.body };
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
    pub fn background(&self, w: &World, alpha: f32, height: f32) {
        if self.page != Title
            && crate::district::draw(
                &self.district,
                w.route.room,
                vec2(self.width, height),
                (w.seen_body(alpha).mid() - 480.) / 480.,
                w.ticks as f32 + alpha,
            )
        {
            return;
        }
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
        let dusk = Color::from_rgba(shade.0, shade.1, shade.2, 88);
        if crate::hook::air::LIVELY {
            // Use the room tint as the veil base. The room viewport is fixed.
            crate::hook::air::veil(vec2(width, 540.), width * 0.5, 0.5, w.ticks as f32, dusk);
        } else {
            draw_rectangle(0., 0., width, 540., dusk);
        }
        for i in 0..62 {
            let t = w.ticks as f32 * 0.01 + i as f32;
            let x = ((i * 173) as f32 + 14. * t.sin()) % width;
            let y = 500. - ((i * 97) as f32 + t * 9.) % 435.;
            draw_circle(x, y, 1. + t.cos() * 0.6, Color::new(1., 0.85, 0.54, 0.62));
        }
    }
    fn device<'a>(&self, touch: &'a str, pad: &'a str, keys: &'a str) -> &'a str {
        if self.touch {
            touch
        } else if self.pad {
            pad
        } else {
            keys
        }
    }
    fn goal(w: &World) -> &'static str {
        use Room::*;
        let r = &w.route;
        match r.room {
            A if r.shortcut && w.player.body.y < 260. => "윗길을 따라 왼쪽 전망대로",
            A if r.shortcut => "금빛 바닥에 착지해 왼쪽 윗길로",
            A if w.player.body.x < 56. => "잠긴 지름길입니다. 오른쪽 시장으로",
            A if r.ability => "오른쪽 시장을 지나 종탑으로",
            A => "오른쪽 문을 지나 시장으로",
            B if r.ability => "동력실 너머 종탑으로",
            B => "오른쪽 동력실까지 이동하세요",
            C if !r.ability => "금빛 마름모를 지나 장치를 켜세요",
            C if r.notice > 0 => "금빛 빗금에 착지하면 솟아올라요",
            C => "오른쪽 문 너머 종탑으로",
            F if r.gate => "문이 열렸습니다. 오른쪽 수직로로",
            F if w.echo_opens() => "오른쪽 문을 향해 달리세요",
            F if r.chime > 0 && !w.echo.ready() => "고리가 찰 때까지 기다렸다 다시 치세요",
            F if r.chime > 0 && w.echo_would_open() => "지금 잔상을 쓰고 오른쪽으로!",
            F if w.player.body.x > 300. => "금빛 걸쇠 위로 점프한 뒤 아래 + 공격",
            F if !w.echo.ready() => "오른쪽 걸쇠 또는 왼쪽 종과 잔상",
            F => "왼쪽 종과 잔상 또는 오른쪽 걸쇠",
            D if w.player.body.y < 260. => "왼쪽 윗길로 나가 지름길을 여세요",
            D if w.player.body.x > 560. => "왼쪽 금빛 바닥으로 돌아가세요",
            D => "금빛 바닥에 착지해 왼쪽 윗길로",
            E if r.reward => "점등 완료   /   왼쪽 회랑 · 오른쪽 출구",
            E => "왼쪽 관측등은 선택, 출구는 오른쪽",
            Lab => "금빛 빗금 위에 착지하세요",
            Drill => "길게 누를수록 높이 뜹니다",
            Arena => "",
        }
    }
    /// 싸움과 종탑에서 먼저 띄우는 한 줄과, 함께 밝힐 버튼.
    fn tip(w: &World) -> Option<(&'static str, usize)> {
        use crate::combat::Move;
        let learned = |skill: Move| w.fight.seen & (1 << skill as u32) != 0;
        if w.holding() {
            return Some(("공격으로 던지기  /  아래 + 공격은 찍기", 0));
        }
        // 되감는 동안에는 그림자가 띄운 적이 아직 멀다.
        if w.echo.rewind().is_none()
            && w.enemies
                .iter()
                .any(|e| e.motion == crate::combat::Motion::Air && e.hp > 0)
        {
            return Some(("점프로 따라가 공중에서 공격하세요", 1));
        }
        if w.training || w.route.room == Room::B && w.enemies.iter().any(|e| e.hp > 0) {
            if w.enemies.iter().any(|e| {
                e.hp > 0
                    && e.phase == crate::enemy::Phase::Tell
                    && e.age + 12 >= e.tell_ticks()
                    && e.kind == crate::enemy::Kind::Patrol
            }) {
                return Some(("정면 공격이 닿기 직전에 공격으로 쳐내기", 0));
            }
            if w.enemies.iter().any(|e| {
                e.hp > 0
                    && matches!(
                        e.kind,
                        crate::enemy::Kind::Patrol | crate::enemy::Kind::Leaper
                    )
            }) {
                if !learned(Move::Launch) {
                    return Some(("위 + 공격으로 띄우고 바로 점프", 0));
                }
                if !learned(Move::Grip) {
                    return Some(("적 가까이서 아래 + 공격으로 들기", 0));
                }
                if !learned(Move::Crash) {
                    return Some(("적을 다른 적 쪽으로 던져 보세요", 0));
                }
            } else if w.training {
                return Some(shot_tip(w));
            }
        }
        if w.route.room == Room::C
            && w.route.ability
            && w.route.notice == 0
            && w.projectiles
                .iter()
                .any(|p| !p.reflected && (p.body.mid() - w.player.body.mid()).abs() < 180.)
        {
            return Some(shot_tip(w));
        }
        if w.route.room == Room::D
            && !w.route.boss
            && w.player.body.x > 510.
            && w.player.body.y > 300.
        {
            return Some(("문지기는 선택입니다. 땅울림은 점프", 1));
        }
        if w.route.room == Room::F && !w.route.gate && !w.echo_opens() && w.player.body.x > 430. {
            return Some(("금빛 걸쇠 위로 점프한 뒤 아래 + 공격", 0));
        }
        None
    }
    fn hint(&self, w: &World) -> (&'static str, Option<usize>) {
        use crate::guide::Step::*;
        const BACK: (&str, Option<usize>) = ("마지막 거점에서 다시 시작합니다", None);
        if w.line.hero.down > 0 {
            return BACK;
        }
        if w.line.hanging() {
            return (
                self.device("점프로 줄 놓기", "A   줄 놓기", "Space   줄 놓기"),
                Some(1),
            );
        }
        if w.holding() {
            return (
                self.device(
                    "갈고리를 누르고 떼면 던집니다",
                    "Y를 누르고 떼면 던집니다",
                    "I를 누르고 떼면 던집니다",
                ),
                Some(4),
            );
        }
        // 거점에 선 까닭을 먼저 알린다. 방의 안내는 그다음이다.
        if self.guide.step(w) == Return {
            return BACK;
        }
        if w.route.room == Room::A && w.line.hooks < 3 && w.line.focus.steady() {
            // 처음 몇 번 겨누는 동안에는 쏘지 않고 거두는 법도 함께 보인다.
            return (
                self.device(
                    "떼면 걸립니다 / 회피로 취소",
                    "떼면 걸립니다 / B로 취소",
                    "떼면 걸립니다 / K로 취소",
                ),
                Some(4),
            );
        }
        if w.route.room == Room::A && w.line.hooks == 0 && (100..340).contains(&w.ticks) {
            return (
                self.device(
                    "높은 곳은 스틱을 위로 밀고 갈고리",
                    "높은 곳은 스틱을 위로 밀고 Y",
                    "높은 곳은 위쪽을 누르고 I",
                ),
                Some(4),
            );
        }
        // 세 번 맞힌 바로 그때 한 번 알려 준다. 써 보면 더 띄우지 않는다.
        if w.echo.shade.marks() == crate::shade::MARKS
            && w.fight.seen & (1 << crate::combat::Move::Shade as u32) == 0
            && w.echo_hunts()
        {
            return (
                self.device(
                    "지금 겹친 고리! 잔상이 적을 추격해 다시 공격합니다",
                    "지금 RT! 잔상이 적을 추격해 다시 공격합니다",
                    "지금 L! 잔상이 적을 추격해 다시 공격합니다",
                ),
                Some(3),
            );
        }
        if let Some((tip, key)) = Self::tip(w) {
            return (tip, Some(key));
        }
        if w.route.room == Room::F
            && !w.route.gate
            && w.echo.ready()
            && !w.echo_opens()
            && (w.route.rung || w.player.body.x < 175.)
        {
            if w.route.chime > 0 && w.echo_would_open() {
                return (
                    self.device(
                        "겹친 고리를 누르고 오른쪽으로!",
                        "RT를 누르고 오른쪽으로!",
                        "L을 누르고 오른쪽으로!",
                    ),
                    Some(3),
                );
            }
            if w.player.body.x <= 300. {
                return (Self::goal(w), Some(0));
            }
        }
        match self.guide.step(w) {
            Move => (
                self.device(
                    "왼쪽 원을 오른쪽으로 미세요",
                    "왼쪽 스틱을 오른쪽으로",
                    "D 또는 오른쪽 방향키로 이동",
                ),
                Some(5),
            ),
            Jump => (
                self.device(
                    "위쪽 화살표를 길게 눌러 점프",
                    "A를 길게 눌러 높이 점프",
                    "Space를 길게 눌러 높이 점프",
                ),
                Some(1),
            ),
            Attack => (
                self.device(
                    "검을 눌러 앞을 베세요",
                    "X를 눌러 앞을 베세요",
                    "J를 눌러 앞을 베세요",
                ),
                Some(0),
            ),
            Dodge => (
                self.device(
                    "겹친 꺾쇠를 눌러 회피",
                    "B로 공격을 피하세요",
                    "K로 공격을 피하세요",
                ),
                Some(2),
            ),
            Echo => (
                self.device(
                    "겹친 고리를 눌러 잔상으로 복귀",
                    "RT로 잔상 위치로 돌아가세요",
                    "L로 잔상 위치로 돌아가세요",
                ),
                Some(3),
            ),
            Return => BACK,
            Route => (Self::goal(w), None),
        }
    }
    pub fn tilt(&self, a: &Actions) -> Vec2 {
        match self.stick {
            Some((_, _, d)) if self.touch => {
                let n = d.length();
                d.normalize_or_zero() * ((n - 9.) / 24.).clamp(0., 1.)
            }
            _ if a.lean != Vec2::ZERO => lean(a.lean),
            _ => vec2(a.axis, self.gaze).clamp_length_max(1.),
        }
    }
    fn guidebook(&self, w: &World) {
        let x = self.width / 2. + 173.;
        let entries = [
            (
                "이동",
                self.device("왼쪽 원을 밀기", "왼쪽 스틱", "A / D 또는 방향키"),
            ),
            (
                "높은 점프",
                self.device("위쪽 화살표 길게", "A 길게", "Space 길게"),
            ),
            ("공격", self.device("검", "X", "J")),
            ("회피", self.device("겹친 꺾쇠", "B", "K")),
            (
                "갈고리",
                self.device("고리와 화살표", "Y", "I / 오른쪽 마우스"),
            ),
            ("잔상", self.device("겹친 고리", "RT", "L")),
        ];
        self.label("조작 안내", vec2(x, 133.), 25, BRASS, true);
        for (i, (a, b)) in entries.iter().enumerate() {
            let y = 168. + i as f32 * 30.;
            self.label(a, vec2(x - 118., y), 20, ICE, false);
            self.label(b, vec2(x + 53., y), 20, WHITE, false);
        }
        line(vec2(x - 174., 342.), vec2(x + 174., 342.), 1., BRASS);
        for (i, s) in [
            "위 + 공격   /   공중에서 아래 + 공격",
            "갈고리 누른 채 방향 정하고 떼기 / 회피로 취소",
            "갈고리로 적 끌기 / 점프로 줄 놓기",
            self.device(
                "회피에서 검이나 점프로 밀어 연계",
                "회피 중 공격 또는 점프로 연계",
                "회피 중 공격 또는 점프로 연계",
            ),
            "잔상은 이전 위치로 돌아가는 동안 적을 추격해 공격을 반복합니다",
        ]
        .iter()
        .enumerate()
        {
            self.label(
                s,
                vec2(x, 364. + i as f32 * 27.),
                18,
                if i == 4 { LILAC } else { WHITE },
                false,
            );
        }
        if !self.practice {
            self.label(Self::goal(w), vec2(x, 505.), 20, ICE, false);
        }
    }
    fn chart(&self, w: &World) {
        let x = self.width / 2.;
        if !matches!(
            w.route.room,
            Room::A | Room::B | Room::C | Room::D | Room::E | Room::F
        ) {
            self.label(
                "연습 장면에서는 지도를 사용할 수 없습니다",
                vec2(x, 249.),
                23,
                WHITE,
                false,
            );
            return;
        }
        let r = &w.route;
        let seen = |i: usize| w.visited & (1 << PLACES[i].0 as u16) != 0;
        let cur = PLACES.iter().position(|p| p.0 == r.room).unwrap();
        let count = (0..PLACES.len()).filter(|&i| seen(i)).count();
        let node = |i: usize| {
            vec2(
                x - 340. + (i % 5) as f32 * 170.,
                if i == 5 { 150. } else { 255. },
            )
        };
        for i in 0..4 {
            if seen(i) && seen(i + 1) {
                line(node(i), node(i + 1), 3., BRASS);
            } else if seen(i) {
                for j in 0..4 {
                    let a = node(i) + vec2(68. + j as f32 * 10., 0.);
                    line(a, a + vec2(5., 0.), 2., GRAY);
                }
            }
        }
        if r.shortcut {
            let a = node(0);
            let d = node(4);
            line(node(5), a, 3., BRASS);
            line(a, a + vec2(0., 76.), 2., BRASS);
            line(d, d + vec2(0., 76.), 2., BRASS);
            line(a + vec2(0., 76.), d + vec2(0., 76.), 2., BRASS);
            draw_rectangle(x - 75., 311., 150., 40., INK);
            self.label("지름길 열림", vec2(x, 331.), 19, BRASS, false);
        }
        for (i, (_, name)) in PLACES.iter().enumerate() {
            if i == 5 && !r.shortcut {
                continue;
            }
            let p = node(i);
            let col = if i == cur {
                ICE
            } else if seen(i) {
                BRASS
            } else {
                GRAY
            };
            draw_rectangle(
                p.x - 65.,
                p.y - 25.,
                130.,
                50.,
                if i == cur {
                    color_u8!(18, 78, 82, 255)
                } else {
                    INK
                },
            );
            draw_rectangle_lines(
                p.x - 65.,
                p.y - 25.,
                130.,
                50.,
                if i == cur { 4. } else { 2. },
                col,
            );
            self.label(
                if seen(i) { name } else { "?" },
                p,
                22,
                if seen(i) { WHITE } else { LIGHTGRAY },
                false,
            );
            if i == cur {
                diamond(p.x, p.y - 26., 7., ICE);
            }
        }
        self.label(
            &format!(
                "현재  {}     /     거점  {}     /     발견  {count} / 6",
                PLACES[cur].1,
                place_name(r.checkpoint)
            ),
            vec2(if r.shortcut { x + 92. } else { x }, 151.),
            20,
            ICE,
            false,
        );
        self.label(Self::goal(w), vec2(x, 394.), 24, WHITE, false);
    }
    fn caption(&self, hint: &str, x: f32, y: f32) {
        self.pill(hint, vec2(x, y), 22, WHITE);
    }
    fn pill(&self, s: &str, p: Vec2, size: u16, c: Color) {
        let r = size as f32 - 1.;
        let half = self.measure(s, size, false).width * 0.5 + 6.;
        for edge in [p.x - half, p.x + half] {
            circle(vec2(edge, p.y), r, INK);
        }
        draw_rectangle(p.x - half, p.y - r, 2. * half, 2. * r, INK);
        self.label(s, p, size, c, false);
    }
    /// 거점에 닿았거나 거점에서 다시 선 직후인가.
    fn arrived(w: &World) -> bool {
        w.route.notice > 0 && w.route.room == w.route.checkpoint
    }
    /// 잔상이 이어 줄 베기의 수. 맞힌 것이 있을 때만 나오고, 채운 것과 빈 것으로 읽힌다.
    fn marks(w: &World, p: Vec2, gap: f32) {
        let n = w.echo.shade.marks();
        for k in 0..if n > 0 { crate::shade::MARKS } else { 0 } {
            let x = p.x + (k as f32 - 1.) * gap;
            diamond(x, p.y, 9., INK);
            diamond(x, p.y, 7., if k < n { WHITE } else { DARKGRAY });
        }
    }
    fn hud(&self, w: &World) {
        let width = self.width;
        let x = width * 0.5;
        let v = vec2(80., 61.);
        circle(v, 36., INK);
        ring(v, 33., 2., BRASS);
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
        for i in 0..2 {
            let (p, r) = corner(width, i);
            circle(p, r, INK);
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
        let skill = match w.fight.last {
            crate::combat::Move::Launch => "띄우기",
            crate::combat::Move::Follow => "공중 추격",
            crate::combat::Move::Grip => "들기",
            crate::combat::Move::Throw => "던지기",
            crate::combat::Move::Slam => "내리꽂기",
            crate::combat::Move::Crash => "연쇄 충돌",
            crate::combat::Move::Wall => "벽 충돌",
            crate::combat::Move::Reflect => "되받아치기",
            crate::combat::Move::Bounce => "아래 베기 도약",
            crate::combat::Move::Parry => "쳐내기",
            crate::combat::Move::Shade => "잔상 추격",
            _ => "",
        };
        let (hint, key) = self.hint(w);
        let show = !self.hide_tips && !hint.is_empty();
        // 거점 알림은 처마에 거는 조준점과 같은 자리다. 겨누는 동안에는 비켜 준다.
        let arrived = show && !self.practice && Self::arrived(w) && !w.line.focus.steady();
        if w.fight.timer > 0 && !skill.is_empty() {
            draw_rectangle(BADGE.x, BADGE.y, BADGE.w, BADGE.h, INK);
            self.label(
                skill,
                vec2(BADGE.x + BADGE.w * 0.5, BADGE.y + BADGE.h * 0.5),
                18,
                BRASS,
                false,
            );
        }
        if show {
            self.caption(hint, x, 52.);
        }
        if arrived {
            self.pill(
                &format!("{}   ·   {ARRIVED}", place_name(w.route.checkpoint)),
                vec2(x, 97.),
                18,
                BRASS,
            );
        }
        let pulse = 0.5 + 0.5 * (w.ticks as f32 * 0.1).sin();
        if w.echo.ready() {
            ring(v, 37., 2., LILAC);
        }
        if !self.touch {
            Self::marks(w, v + vec2(0., 50.), 17.);
        }
        if !self.touch {
            return;
        }
        let (o, delta) = self
            .stick
            .map_or((vec2(120., 441.), Vec2::ZERO), |(_, o, x)| (o, x));
        if show && key == Some(5) {
            ring(o, 96., 3. + pulse * 4., ICE);
        }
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
        for i in 0..self.keys() {
            let (p, r) = self.key(i);
            let act = self.action(i);
            let c = match act {
                0 => BRASS,
                1 => ICE,
                2 if w.player.cooldown > 0 => GRAY,
                3 if w.echo.ready() => LILAC,
                3 => GRAY,
                4 => Color::from_rgba(255, 150, 122, 255),
                _ => WHITE,
            };
            circle(
                p,
                r,
                if self.held.iter().any(|(_, k)| *k == i) {
                    color_u8!(41, 103, 117, 240)
                } else {
                    Color::new(0.02, 0.07, 0.12, 0.46)
                },
            );
            if act == 3 {
                Self::marks(w, p + vec2(0., r + 13.), 22.);
            }
            if show && key == Some(act) {
                ring(p, r - 2., 2. + pulse * 3., WHITE);
            }
            if act == 2 && w.player.cooldown > 0 {
                let h = 30. * (1. - w.player.cooldown as f32 / 30.).clamp(0., 1.);
                line(p + vec2(-15., 29.), p + vec2(h - 15., 29.), 4., ICE);
            }
            ring(p, r - 1., 2., Color { a: 0.68, ..c });

            emblem(act, p, c);
        }
    }
    pub fn draw(&self, w: &World) {
        if screen_height() > screen_width() {
            let p = vec2(self.width / 2., 270.);
            draw_rectangle(0., -3000., self.width, 6540., color_u8!(5, 18, 29, 243));
            draw_rectangle_lines(p.x - 110., p.y - 180., 220., 120., 7., BRASS);
            diamond(p.x + 87., p.y - 120., 7., ICE);
            self.label("가로로 돌려 주세요", p, 50, WHITE, true);
            self.label(
                "돌아오면 이어서 플레이합니다",
                p + vec2(0., 80.),
                31,
                ICE,
                false,
            );
            return;
        }
        self.screen(w);
        if self.warning > 0. {
            let p = vec2(self.width / 2., if self.page == Play { 130. } else { 30. });
            draw_rectangle(p.x - 185., p.y - 20., 370., 40., INK);
            draw_rectangle_lines(p.x - 185., p.y - 20., 370., 40., 2., LILAC);
            self.label("이 기기에 저장하지 못했습니다", p, 20, WHITE, false);
        }
    }
    fn screen(&self, w: &World) {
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
            self.label("F A L L    C I T Y", vec2(c, 83.), 22, BRASS, true);
            self.label("추락하는 도시", vec2(c, 151.), 72, WHITE, true);
            for d in [-1., 1.] {
                draw_line(c + d * 20., 219., c + d * 156., 219., 1.4, BRASS);
                diamond(c + d * 156., 219., 3., BRASS);
            }
            diamond(c, 219., 9., BRASS);
            diamond(c, 219., 6., INK);
            if cfg!(feature = "dev") {
                draw_rectangle(x + 157., 202., 150., 36., INK);
                self.label("DEV   /   LAB", vec2(x + 232., 220.), 19, ICE, false);
            }
            self.label(
                if cfg!(feature = "dev") {
                    "0.1.9   DEV"
                } else {
                    "0.1.9"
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
                Armory => "무기와 기술",
                Lab => "연습실",
                Confirm => "다시 시작할까요?",
                End if w.cleared && self.practice => "연습 완료",
                End if w.cleared => "첫 도시 완료",
                End => "쓰러졌습니다",
                _ => "잠시 멈춤",
            };
            let ty = if self.page == Pause { 66. } else { 74. };
            self.label(title, vec2(x, ty), 40, BRASS, true);
            let edge = if self.page == Confirm { 195. } else { 166. };
            for d in [-1., 1.] {
                line(vec2(x + d * edge, ty), vec2(x + d * 279., ty), 1., BRASS);
                diamond(x + d * edge, ty, 4., BRASS);
            }
            match self.page {
                Armory => {
                    let xx = x + 139.;
                    let pick = if self.focus < 3 {
                        self.focus
                    } else {
                        self.weapon as usize
                    };
                    self.label(
                        [
                            "검   /   빠른 연계",
                            "창   /   긴 사거리",
                            "망치   /   강한 타격",
                        ][pick],
                        vec2(xx, 134.),
                        26,
                        BRASS,
                        true,
                    );
                    self.label(
                        [
                            "빠르게 베고 점프로 추격하세요",
                            "먼저 찔러 적과 거리를 유지하세요",
                            "두 배 피해를 주고 일반 적을 날립니다",
                        ][pick],
                        vec2(xx, 171.),
                        19,
                        WHITE,
                        false,
                    );
                    line(vec2(xx - 205., 197.), vec2(xx + 205., 197.), 1., BRASS);
                    for (j, s) in [
                        "위 + 공격으로 띄우고 따라 뛰어 세 번 베기",
                        "지상에서 아래 + 공격으로 가까운 적 들기",
                        "공격으로 던지기   /   위로 띄우거나 아래로 찍기",
                        "공격이 닿기 직전 정면 공격으로 쳐내기",
                        "회피 중 공격으로 적끼리 충돌시키기",
                        "벽 피해   /   찍기 충격파   /   탄 반사",
                        "공중 아래 베기 적중 시 다시 도약",
                    ]
                    .iter()
                    .enumerate()
                    {
                        self.label(
                            s,
                            vec2(xx, 225. + j as f32 * 35.),
                            18,
                            if j >= 5 { ICE } else { WHITE },
                            false,
                        );
                    }
                }
                Map => self.chart(w),
                Pause => self.guidebook(w),
                Confirm => {
                    self.label(
                        if self.practice && self.parent != Title {
                            "이 연습 장면만 다시 시작합니다"
                        } else {
                            "이 기기의 탐험 기록이 지워집니다"
                        },
                        vec2(x, 187.),
                        25,
                        WHITE,
                        false,
                    );
                    self.label(
                        "조작과 소리 설정은 유지됩니다",
                        vec2(x, 232.),
                        20,
                        ICE,
                        false,
                    );
                }
                End => {
                    self.label(
                        if !w.cleared {
                            "공격 예고를 보고 회피해 보세요"
                        } else if self.practice {
                            "무기를 바꾸고 다시 도전하세요"
                        } else if w.route.reward {
                            "관측등을 밝혔습니다"
                        } else {
                            "전망대 왼쪽에 관측등이 남아 있습니다"
                        },
                        vec2(x, 180.),
                        24,
                        WHITE,
                        false,
                    );
                    if !self.practice {
                        self.label(
                            if w.route.boss {
                                "문지기 격파"
                            } else {
                                "선택 과제   /   문지기 격파 남음"
                            },
                            vec2(x, 132.),
                            20,
                            BRASS,
                            false,
                        );
                        self.label(
                            &format!(
                                "발견한 방  {} / 6     ·     쓰러진 횟수  {}",
                                w.visited.count_ones(),
                                w.route.deaths
                            ),
                            vec2(x, 229.),
                            21,
                            ICE,
                            false,
                        );
                    }
                }
                _ => {}
            }
        }
        if self.page == End {
            let names = [
                "띄우기",
                "공중 추격",
                "재도약",
                "쳐내기",
                "반사",
                "들기",
                "던지기",
                "충돌",
                "벽 타격",
                "찍기",
            ];
            self.label("이번에 해 본 기술", vec2(x, 431.), 20, BRASS, true);
            for (j, n) in names.iter().enumerate() {
                let done = w.fight.seen & (1 << (j + 1)) != 0;
                self.label(
                    n,
                    vec2(
                        x - 250. + (j % 5) as f32 * 125.,
                        467. + (j / 5) as f32 * 32.,
                    ),
                    20,
                    if done { ICE } else { GRAY },
                    false,
                );
            }
        }
        for (i, name) in self.choices().iter().enumerate() {
            let (p, width) = self.place(i);
            let active = i == self.focus;
            let c = if active {
                BRASS
            } else if *name == "처음부터" || *name == "처음부터 시작" {
                color_u8!(255, 179, 152, 255)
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
                (Title, 0) => self.resume.map_or("", place_name),
                (Armory, 0..=2) if i == self.weapon as usize => "   장착",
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
                (Settings, 3) => {
                    if self.hide_tips {
                        "   끔"
                    } else {
                        "   켬"
                    }
                }
                _ => "",
            };
            let gap = if self.page == Title && !suffix.is_empty() {
                "   "
            } else {
                ""
            };
            if self.page == Settings && i < 4 {
                self.label(name, p - vec2(86., 0.), 23, WHITE, false);
                self.label(suffix.trim(), p + vec2(135., 0.), 22, ICE, false);
            } else {
                self.label(&format!("{name}{gap}{suffix}"), p, 24, c, true);
            }
        }
        if self.practice && !matches!(self.page, Title | Lab | Settings | Confirm | Armory) {
            self.label(
                "연습 중에는 저장하지 않습니다",
                vec2(x, 30.),
                18,
                LILAC,
                false,
            );
        }
        if self.page == Pause {
            return;
        }
        let hint = match self.page {
            Title if cfg!(feature = "dev") && self.focus + 1 >= self.choices().len() => {
                "연습은 탐험 기록을 바꾸지 않습니다"
            }
            Title if self.focus == 2 => "연습은 탐험 기록을 바꾸지 않습니다",
            Title if self.focus == 3 && self.resume.is_some() => "이 기기의 탐험 기록이 지워집니다",
            Title if self.focus == 1 => "설정은 이 기기에 자동으로 저장됩니다",
            Title if self.resume.is_some() => "이어하기는 마지막 거점에서 시작합니다",
            Title if self.hide_tips => "설정에서 플레이 안내를 켤 수 있습니다",
            Title => self.device(
                "오른쪽 시장에 도착하면 자동 저장됩니다",
                "A로 선택   /   시장에 도착하면 자동 저장",
                "Enter로 선택   /   시장에 도착하면 자동 저장",
            ),
            Armory if self.parent == Title => "연습은 탐험 기록을 바꾸지 않습니다",
            Armory => "무기는 공격이 끝난 뒤 바뀝니다",
            Settings => "설정은 이 기기에 자동으로 저장됩니다",
            Lab => "연습실에서 바꾼 진행은 탐험에 저장되지 않습니다",
            Confirm | End | Map => "",
            _ => "",
        };
        if !hint.is_empty() {
            draw_rectangle(x - 239., 486., 478., 42., INK);
            self.label(hint, vec2(x, 507.), 19, WHITE, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "dev")]
    #[test]
    fn menu_navigation_follows_columns() {
        for n in [4, 5] {
            assert_eq!(menu_step(Title, 0, n, false, false, 1.), n - 1);
            assert_eq!(menu_step(Title, n - 1, n, false, true, 0.), n - 1);
            assert_eq!(menu_step(Title, n - 1, n, false, false, -1.), 0);
        }
        assert_eq!(menu_step(Lab, 2, 13, false, true, 0.), 5);
        assert_eq!(menu_step(Lab, 11, 13, false, true, 0.), 12);
        assert_eq!(menu_step(Lab, 12, 13, false, true, 0.), 0);
    }
    #[test]
    fn a_held_direction_does_not_swallow_the_other() {
        assert_eq!(pressed([false, true], [true, true]), [true, false]);
        assert_eq!(pressed([true, false], [true, true]), [false, true]);
        assert_eq!(pressed([true, true], [true, true]), [false, false]);
        assert_eq!(pressed([false, false], [true, false]), [true, false]);
    }
    #[cfg(feature = "dev")]
    #[test]
    fn a_pad_stick_keeps_its_direction() {
        for deg in [0f32, 20., 50., 80., 170., 260., 340.] {
            let v = Vec2::from_angle(deg.to_radians());
            assert!((lean(v * 0.9) - v).length() < 1e-3);
            assert!(lean(v * 0.5).normalize().distance(v) < 1e-3);
        }
        assert_eq!(lean(vec2(0.1, 0.05)), Vec2::ZERO);
    }
    use crate::{combat::Weapon, route::BELL, scene::Scene};
    /// 종탑에서 `act`가 고른 대로 움직이며 안내가 바뀔 때마다 모은다.
    fn belfry(ticks: usize, act: impl Fn(&World, usize) -> Actions) -> (World, Vec<&'static str>) {
        let mut w = World::new(Scene::EchoGate);
        let mut told = vec![Panel::goal(&w)];
        for i in 0..ticks {
            w.step(act(&w, i), Default::default());
            let now = Panel::goal(&w);
            if told.last() != Some(&now) {
                told.push(now);
            }
        }
        (w, told)
    }
    const RUN: &str = "오른쪽 문을 향해 달리세요";
    const NOW: &str = "지금 잔상을 쓰고 오른쪽으로!";
    const AGAIN: &str = "고리가 찰 때까지 기다렸다 다시 치세요";
    #[test]
    fn belfry_says_run_only_when_the_echo_rings() {
        // 고리가 차기 전에 종을 치면 다시 치라고 한다.
        let (w, told) = belfry(80, |w, _| Actions {
            axis: if w.player.face > 0. { -1. } else { 0. },
            attack: w.player.face < 0. && !w.route.rung,
            ..Default::default()
        });
        assert!(w.route.rung && told.contains(&AGAIN) && !told.contains(&RUN));
        // 종을 치지 않고 잔상만 쓰면 달리라고 하지 않는다.
        let (w, told) = belfry(200, |w, i| Actions {
            axis: if i < 40 { 1. } else { 0. },
            echo: w.echo.uses == 0,
            ..Default::default()
        });
        assert!(w.echo.uses == 1 && !told.contains(&RUN));
        // 잔상만 쓴 동안 내가 종을 쳐도 마찬가지다.
        let (w, told) = belfry(160, |w, _| Actions {
            axis: if w.echo.uses > 0 && w.player.face > 0. {
                -1.
            } else {
                0.
            },
            attack: w.player.face < 0. && !w.route.rung,
            echo: w.echo.uses == 0,
            ..Default::default()
        });
        assert!(w.route.rung && told.contains(&AGAIN) && !told.contains(&RUN));
    }
    #[test]
    fn belfry_keeps_saying_run_until_the_gate() {
        let mut w = World::new(Scene::EchoGate);
        crate::route::cross(&mut w, |w| {
            if w.route.room == Room::F && !w.route.gate && w.echo.uses > 0 {
                assert_eq!(Panel::goal(w), RUN);
            }
        });
    }
    /// 종을 친 뒤 언제 잔상을 써도, 안내가 달리라고 하면 걸어서 닿고 닿지 못하면 말하지 않는다.
    #[test]
    fn belfry_never_says_run_when_the_gate_will_shut_first() {
        for weapon in Weapon::ALL {
            for from_gate in [false, true] {
                let mut seen = [false; 2];
                for wait in 1..90 {
                    let mut w = World::new(Scene::EchoGate);
                    w.weapon = weapon;
                    let (mut since, mut asked, mut told) = (None, false, false);
                    for i in 0..700 {
                        let x = w.player.body.x;
                        let mut a = Actions::default();
                        if let Some(n) = since {
                            a.echo = n == wait;
                            a.axis = if n > wait { 1. } else { 0. };
                            since = Some(n + 1);
                        } else if i < 150 {
                            a.axis = if from_gate { 1. } else { 0. };
                        } else if x > BELL.right() + 30. || w.player.face > 0. {
                            a.axis = -1.;
                        } else if w.player.attack_age.is_none() {
                            a.attack = true;
                        }
                        let now = Panel::goal(&w) == NOW;
                        asked |= a.echo && now;
                        w.step(a, Default::default());
                        if since.is_none() && w.route.chime > 0 {
                            since = Some(0);
                        }
                        if w.route.gate {
                            break;
                        }
                        if w.echo.uses > 0 && w.echo_opens() {
                            told = true;
                            // 걸쇠 안내가 달리라는 말을 덮지 않는다.
                            assert_eq!((Panel::goal(&w), Panel::tip(&w)), (RUN, None));
                        }
                    }
                    let at = format!("{weapon:?} {from_gate} {wait}");
                    assert_eq!(told, w.route.gate, "{at}");
                    assert!(!asked || w.route.gate, "{at}");
                    seen[told as usize] = true;
                }
                assert!(seen[1] && (from_gate || seen[0]));
            }
        }
    }
    /// 852×393에서도 무기 이름이 왼쪽 문 표지를 가리지 않는다.
    #[test]
    fn skill_name_stays_clear_of_the_left_door_sign() {
        // main.rs scene()의 표지: 가운데 (44.5, 195), 반지름 24. 터치에서는 화면이 84 올라간다.
        let (top, bottom) = (BADGE.y, BADGE.y + BADGE.h);
        for lift in [0., 84.] {
            assert!(bottom <= 195. - 24. - lift);
        }
        // 이름 아래의 체력도 비킨다.
        assert!(top >= 0. && bottom <= 51. - 14.);
    }
    /// 새 거점에 닿은 직후에만 알리고 곧 거둔다. 거기서 다시 설 때도 알린다.
    #[test]
    fn checkpoint_arrival_shows_briefly() {
        let mut w = World::new(Scene::Explore);
        assert!(!Panel::arrived(&w));
        let right = Actions {
            axis: 1.,
            ..Default::default()
        };
        for _ in 0..1000 {
            if w.route.room == Room::B {
                break;
            }
            w.step(right, Default::default());
        }
        assert!(w.route.room == Room::B && Panel::arrived(&w));
        for _ in 0..120 {
            w.step(Actions::default(), Default::default());
        }
        assert!(!Panel::arrived(&w));
        w.wake();
        assert!(Panel::arrived(&w));
    }
    /// 땅에서는 안 되는 쳐내기를 시키지 않는다.
    #[test]
    fn shot_tip_asks_for_a_jump_first() {
        let mut w = World::new(Scene::Flyer);
        w.training = true;
        assert_eq!(Panel::tip(&w), Some(shot_tip(&w)));
        let (tip, key) = shot_tip(&w);
        assert!(tip.contains("점프") && key == 1);
        w.player.grounded = false;
        assert_eq!(shot_tip(&w).1, 0);
    }
    /// 오른쪽 문으로 들어오는 자리(x 850)를 포함해 어디에 서도 회피 버튼과 떨어져 있다.
    #[test]
    fn the_hook_sits_by_the_thumb_and_hides_no_foe() {
        let width = 844. * 540. / 390.;
        for large in [false, true] {
            let s = if large { 1.12 } else { 1. };
            let all: Vec<_> = (0..5).map(|i| button(width, large, i)).collect();
            for (i, (a, ra)) in all.iter().enumerate() {
                for (b, rb) in &all[..i] {
                    assert!(a.distance(*b) > ra + rb, "{i} {large}");
                }
            }
            // 누른 채 겨누는 버튼이라, 검에서 엄지를 굽혀 닿는 거리다.
            assert!(all[4].0.distance(all[0].0) < 150. * s);
            // 잔상은 연습장의 나는 적보다 위에 있다. 터치에서는 카메라가 84 내려간다.
            assert!(all[3].0.y + all[3].1 + 12. < 350. - 84.);
            // 시장의 적 둘과 연습장의 나는 적은 처음 선 자리와 다가오는 길에서 갈고리에 가리지 않는다.
            for (x, y, half) in (80..=780).step_by(10).flat_map(|x| {
                let x = x as f32;
                [
                    (x + 19., 456., vec2(19., 24.)),
                    (x + 21., 367., vec2(21., 17.)),
                ]
            }) {
                let foe = vec2(x, y - 84.);
                for me in [94., 200., 480.] {
                    let at = vec2(
                        foe.x - 480. - thumb_shift(me, width, large) + width * 0.5,
                        foe.y,
                    );
                    let gap = (at - all[4].0).abs() - half;
                    let near = gap.max(Vec2::ZERO).length();
                    assert!(near > all[4].1, "{large} {x} {me}");
                }
            }
        }
    }
    /// 겨눈 자리가 화면 안에 있는가. 엄지를 비켜 카메라가 옆으로 가도 걸릴 곳은 보여야 한다.
    #[test]
    fn the_focus_ring_stays_clear_of_the_corner_buttons() {
        for width in [960., 1168.6, 1300.] {
            for x in 0..=(width as i32 - 39) {
                let from = vec2(x as f32, 111.);
                let at = below_corner(from, 37., width);
                assert!(at.x == from.x && at.y >= from.y && at.y < 135.);
                for i in 0..2 {
                    let (p, r) = corner(width, i);
                    assert!(at.distance(p) > r + 37., "{width} {x} {i}");
                }
            }
        }
    }
    #[test]
    fn what_the_hook_aims_at_stays_on_screen() {
        use crate::{tuning::Tuning, world::World};
        let (mut out, mut all) = (0, 0);
        for large in [false, true] {
            for width in (960..=1300).step_by(20) {
                let width = width as f32;
                for x in (20..940).step_by(23) {
                    for y in [432., 330., 250.] {
                        let mut w = World::new(crate::scene::Scene::Explore);
                        w.player.body.x = x as f32;
                        w.player.body.y = y;
                        w.player.grounded = y == 432.;
                        let t = Tuning::default();
                        w.line.sync(&w.player, &w.enemies, &w.route, w.weapon, t);
                        for deg in (0..180).step_by(15) {
                            let v = Vec2::from_angle(-(deg as f32).to_radians());
                            w.line.stick = v;
                            let aim = w.line.aim();
                            if aim.mark == crate::hook::Mark::Empty {
                                continue;
                            }
                            let shift = thumb_shift(w.player.body.mid(), width, large);
                            let sx = aim.at.x - 480. - shift + width * 0.5;
                            let sy = aim.at.y - 84.;
                            all += 1;
                            out += u32::from(
                                !(0. ..=width).contains(&sx) || !(0. ..=540.).contains(&sy),
                            );
                        }
                    }
                }
            }
        }
        assert!(all > 5000 && out * 100 < all, "{out}/{all}");
    }
    #[test]
    fn runner_stays_clear_of_the_dodge_button() {
        for width in (960..=1500).step_by(10) {
            for large in [false, true] {
                let width = width as f32;
                let (dodge, r) = button(width, large, 2);
                let mut last = 0.;
                for x in 14..=946 {
                    let x = x as f32;
                    let screen = x - 480. - thumb_shift(x, width, large) + width * 0.5;
                    assert!(screen >= 254. - 0.01);
                    assert!(screen + 14. <= dodge.x - r - 19.9, "{width} {large} {x}");
                    // 오른쪽으로 걷는데 화면에서 왼쪽으로 밀리지 않는다.
                    assert!(screen >= last, "{width} {large} {x}");
                    last = screen;
                }
            }
        }
        // 852×393에서는 방 가운데까지 화면이 움직이지 않는다.
        assert_eq!(thumb_shift(480., 1170., false), 0.);
    }
    #[cfg(feature = "dev")]
    #[test]
    fn cel_touch_clearance_survives_zoom_and_shake() {
        for (w, h) in [(568., 320.), (1024., 768.), (844., 390.)] {
            let width = (540_f32 * w / h).max(960.);
            let (jump, r) = button(width, true, 1);
            for zoom in [0.87, 1.] {
                let mut last = 0.;
                for x in -200..width as i32 + 200 {
                    let x = x as f32;
                    let projected = x - hook_shift(x, width);
                    assert!(projected >= last - 0.001);
                    last = projected;
                    // 손과 발 반경 56, 최대 흔들림 15.
                    assert!(projected - 71. * zoom > 216.);
                    assert!(projected + 71. * zoom < jump.x - r);
                }
            }
        }
    }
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
