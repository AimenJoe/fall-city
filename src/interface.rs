use crate::{
    input::{Actions, Begin, Ui},
    route::Room,
    save::Settings as Choices,
    text::{page_at, scatter, Caption, Node, Pad, Pane, Place, Scroll, Side, Type},
    words::{self, Say, Words},
    world::World,
};
use board::{numbered, Board};
use letters::Letters;
use macroquad::prelude::*;
use std::{cell::RefCell, rc::Rc};
mod board;
mod chime;
mod letters;
mod menu;
mod pen;
mod signs;
mod title;
pub mod town;
pub use chime::Chime;
const INK: Color = color_u8!(7, 20, 34, 224);
const BRASS: Color = color_u8!(250, 211, 146, 255);
const ICE: Color = color_u8!(127, 250, 223, 255);
const LILAC: Color = color_u8!(207, 175, 255, 255);
/// 지도에 놓는 차례. 전망대와 도시는 윗줄이다. 이름은 `Words::places`에 같은 차례로 있다.
const PLACES: [Room; 7] = [
    Room::A,
    Room::B,
    Room::C,
    Room::F,
    Room::D,
    Room::E,
    Room::City,
];
fn place_name(room: Room, t: &Words) -> Say {
    let at = PLACES.iter().position(|p| *p == room);
    at.map_or(t.lab, |i| t.places[i])
}
/// 큰 도시에서는 도시 대신 지금 있는 동네를 부른다.
fn whereat(w: &World, room: Room, t: &Words) -> Say {
    if room.open() && w.route.room.open() {
        let b = &w.player.body;
        return t.towns[town::quarter(vec2(b.mid(), b.y))];
    }
    place_name(room, t)
}
#[derive(Copy, Clone, PartialEq, Debug)]
#[repr(u32)]
pub enum Page {
    Play,
    Title,
    Pause,
    Map,
    Settings,
    /// 운영판에는 여기로 가는 칸이 없다. 번호가 밀리지 않게 둔다.
    #[cfg_attr(not(feature = "dev"), allow(dead_code))]
    Lab,
    Confirm,
    End,
    Armory,
    /// 조작 안내. 번호는 시험이 읽으므로 끝에만 더한다.
    Guide,
}
use Page::*;
type Kept<A, B> = RefCell<Option<(A, Rc<B>)>>;
pub struct Panel {
    #[cfg(not(target_arch = "wasm32"))]
    fingers: std::collections::HashSet<u64>,
    pub page: Page,
    parent: Page,
    focus: usize,
    parent_focus: usize,
    pub town: town::Town,
    /// 첫 거리에서 배우는 중인가. 멈춤 메뉴에 안내를 마치는 칸이 선다.
    pub teaching: bool,
    pub touch: bool,
    pad: bool,
    pub swapped: bool,
    pub large: bool,
    /// 개발판에서 글을 늘려 본다. 저장하지 않는다.
    #[cfg(feature = "dev")]
    pub longer: bool,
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
    letters: Letters,
    /// 마지막으로 놓은 메뉴와 놀이 중의 글. 놓을 것이 그대로면 다시 쓴다.
    kept: Kept<board::Facts, Board>,
    shown: Kept<signs::Cues, signs::Signs>,
    /// 메뉴가 읽는 월드의 모습.
    news: board::News,
    reader: signs::Reader,
    /// 켜진 뒤로 흐른 시간. 안내가 아닌 글이 여러 장일 때 이것으로 넘긴다.
    clock: f32,
    pub width: f32,
    menu: menu::Menu,
    scene: title::Scene,
    pub chime: Chime,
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
/// 회피와 갈고리 버튼의 차례.
const DODGE: usize = 2;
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
        2 => slip(p, -1., c),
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
/// 회피의 겹친 꺾쇠. `dir`은 지금 누르면 몸이 갈 쪽이다.
fn slip(p: Vec2, dir: f32, c: Color) {
    for dx in [-10., 4.] {
        let a = p + vec2(dir * (dx + 9.), 0.);
        for d in [-1., 1.] {
            line(a, a + vec2(dir * -12., d * 15.), 4., c)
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
/// 오른쪽 버튼들이 시작하는 자리. 몸 높이에 놓인 회피 버튼의 왼쪽 끝이다.
pub(crate) fn thumb_edge(width: f32) -> f32 {
    let (at, r) = button(width, true, DODGE);
    at.x - r
}
/// 도시처럼 카메라가 따라가는 곳에서, 화면의 `x`에 있는 몸이 엄지를 비키는 만큼.
pub(crate) fn hook_shift(x: f32, width: f32) -> f32 {
    thumb_shift(x + 480. - width * 0.5, width, true)
}
fn thumb_shift(x: f32, width: f32, large: bool) -> f32 {
    let (jump, r) = button(width, large, 1);
    touch_shift(x - 480. + width * 0.5, jump.x - r, 72.)
}
/// 감시자의 탄은 선 사람의 머리 위로 지나간다. 뛰어올라 정면으로 베어야 닿는다.
fn shot_tip(w: &World, t: &Words) -> (Say, usize) {
    (t.shot, w.player.grounded as usize)
}
/// 이번에 새로 누른 쪽.
fn pressed(was: [bool; 2], now: [bool; 2]) -> [bool; 2] {
    [now[0] && !was[0], now[1] && !was[1]]
}
/// 화면을 빈틈없이 덮는 그림의 자리. 남는 만큼은 좌우로 고르게, 위에서 34%를 자른다.
/// 로딩 화면(web/index.html의 #cover)과 같은 셈이라 넘어갈 때 그림이 튀지 않는다.
/// 화면의 세로 가운데는 태블릿에서도 270이다.
fn cover(view: Vec2, art: Vec2) -> Rect {
    let size = art * (view.x / art.x).max(view.y / art.y);
    let spare = view - size;
    let top = (540. - view.y) * 0.5;
    Rect::new(spare.x * 0.5, top + spare.y * 0.34, size.x, size.y)
}
impl Panel {
    pub fn new() -> Self {
        let sky = Image::from_file_with_format(
            include_bytes!("../assets/descent.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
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
            #[cfg(feature = "dev")]
            longer: false,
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
            sky: Texture2D::from_image(&sky),
            letters: Letters::new(),
            kept: Default::default(),
            shown: Default::default(),
            news: Default::default(),
            reader: Default::default(),
            clock: 0.,
            menu: Default::default(),
            scene: title::Scene::new(),
            town: town::Town::new(&sky),
            teaching: false,
            chime: Default::default(),
        }
    }
    pub fn settings(&self) -> Choices {
        Choices {
            swapped: self.swapped,
            large: self.large,
            quiet: self.quiet,
            hide_tips: self.hide_tips,
            learned: self.guide.learned,
            weapon: self.weapon,
        }
    }
    pub fn apply(&mut self, s: Choices) {
        self.swapped = s.swapped;
        self.large = s.large;
        self.quiet = s.quiet;
        self.hide_tips = s.hide_tips;
        self.guide.learned = s.learned;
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
        let from = self.page;
        let returning = matches!(from, Settings | Lab | Map | Armory | Guide | Confirm)
            && page == self.parent
            && page != Play;
        self.page = page;
        self.town.settle();
        self.focus = if returning {
            self.parent_focus.min(self.items().len().saturating_sub(1))
        } else {
            0
        };
        self.opened(from);
    }
    fn activate(&mut self, i: usize, ui: &mut Ui) {
        if !matches!(self.page, Settings | Lab | Confirm | Map | Armory | Guide) {
            self.parent = self.page;
            self.parent_focus = i;
        }
        use menu::Go::*;
        let Some((go, ..)) = self.items().get(i).copied() else {
            return;
        };
        match go {
            On if self.page == Pause => self.open(Play),
            On if self.resume.is_some() => self.embark(Begin::Resume, ui),
            On => self.embark(Begin::Fresh, ui),
            To(page) => self.open(page),
            Back => self.open(self.parent),
            Sound => self.quiet = !self.quiet,
            Near => self.town.turn(),
            Tips => {
                self.hide_tips = !self.hide_tips;
                if !self.hide_tips {
                    // 다시 켠 사람은 다시 보고 싶은 사람이다.
                    self.guide.learned = 0;
                }
            }
            Skip => {
                self.guide.learned = crate::guide::skill::ALL;
                self.open(Play);
            }
            Side => self.swapped = !self.swapped,
            Size => self.large = !self.large,
            #[cfg(feature = "dev")]
            Longer => self.longer = !self.longer,
            Arm(weapon) => self.weapon = weapon,
            Wipe if self.parent == Title => self.embark(Begin::Fresh, ui),
            Wipe => self.embark(Begin::Again, ui),
            #[cfg(feature = "dev")]
            Scene(i) => {
                ui.scenario = Some(crate::scene::Scene::pick(i));
                ui.reset = true;
                self.open(Play)
            }
            #[cfg(feature = "dev")]
            Train => {
                ui.train = true;
                self.train()
            }
        }
    }
    fn key(&self, i: usize) -> (Vec2, f32) {
        button(self.width, self.large, i)
    }
    /// 화면에 놓인 터치 버튼의 수.
    fn keys(&self) -> usize {
        5
    }
    /// 오른쪽 터치 버튼들이 시작하는 자리.
    pub fn wall(&self) -> f32 {
        let (jump, r) = button(self.width, self.large, 1);
        jump.x - r
    }
    pub fn thumb_shift(&self, x: f32) -> f32 {
        thumb_shift(x, self.width, self.large)
    }
    /// 화면의 `p`에 그린 표시가 터치 버튼 밑에 드는가.
    pub fn covers(&self, p: Vec2) -> bool {
        self.touch
            && self.page == Play
            && (0..5).any(|i| {
                let (at, r) = button(self.width, self.large, i);
                (p - at).length() < r + 14.
            })
    }
    /// 진짜 마우스를 누르면 터치 화면을 거둔다. 다시 손가락을 대면 돌아온다.
    fn use_mouse(&mut self) -> bool {
        if !self.touch {
            return false;
        }
        self.clear();
        self.hands(false, self.pad)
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
            self.quit_press();
            // 창을 벗어나면 누르고 있던 글쇠의 뗌도 오지 않는다.
            self.cut = true;
            return;
        }
        if self.page != Play {
            self.touch_menu(kind, id, p, ui);
        }
        if self.page == Map {
            self.town.touch(kind, id, p);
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
        // 손에 쥔 것이 바뀌어 칸이 옮겨 갔으면 그 누름은 고르지 않는다.
        let mut moved = false;
        if ui.pad || get_last_key_pressed().is_some() {
            moved |= self.hands(false, ui.pad);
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
                    moved |= self.use_mouse();
                    continue;
                }
                if kind == 1 && self.hands(true, false) {
                    continue;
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
            if k == 1 && self.hands(true, false) {
                continue;
            }
            self.pointer(k, t.id, from_screen(t.position / screen_dpi_scale()), a, ui);
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if is_mouse_button_pressed(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Right)
        {
            moved |= self.use_mouse();
        }
        if !self.touch && self.page != Play {
            let p = from_screen(mouse_position().into());
            self.wheel(p, mouse_wheel().1);
        }
        if is_mouse_button_pressed(MouseButton::Left) && !self.touch && !moved {
            let p = from_screen(mouse_position().into());
            if self.page != Play || self.menu_hit(p) {
                self.pointer(1, u64::MAX, p, a, ui)
            } else {
                a.attack = true;
            }
        }
        if !self.touch && self.page != Play {
            let p = from_screen(mouse_position().into());
            if self.holds(u64::MAX) || self.town.holds(u64::MAX) {
                let up = is_mouse_button_released(MouseButton::Left);
                self.pointer(if up { 3 } else { 2 }, u64::MAX, p, a, ui);
            } else {
                self.hover(p);
            }
        }
        if !self.touch {
            a.hook_held |= is_mouse_button_down(MouseButton::Right);
            a.hook |= is_mouse_button_pressed(MouseButton::Right);
        }
        let vertical = ui.up || ui.down;
        let horizontal = a.axis.abs() > 0.65;
        if initial == self.page && self.page != Play {
            let accept = !moved && (ui.accept || a.jump || a.attack);
            let [turn, slide] = pressed(self.nav, [vertical, horizontal]);
            let looks = self.page == Map && self.town.here && self.town.near;
            if self.falling() {
                if accept || ui.back {
                    self.skip(ui);
                }
            } else if ui.back || ui.map || (a.dodge && !accept) {
                self.leave(match self.page {
                    End => End,
                    Settings | Lab | Confirm | Map | Armory | Guide => self.parent,
                    Title => Title,
                    _ => Play,
                });
            } else if accept {
                // 시작을 누르는 프레임에 미리 잡은 이동 방향으로 다른 칸을 고르지 않는다.
                self.choose(self.focus, ui);
            } else if looks {
                if turn {
                    self.town.shift(ui.up, ui.down);
                }
                if !self.town.below {
                    self.town
                        .pan(vec2(a.axis, ui.gaze), get_frame_time().min(0.1));
                } else if slide {
                    self.steer(a.axis.signum() as i32, 0);
                }
            } else if turn {
                self.steer(0, if ui.up { -1 } else { 1 });
            } else if slide {
                self.steer(a.axis.signum() as i32, 0);
            }
        } else if initial == self.page && (ui.back || ui.map) {
            self.parent = Play;
            self.leave(if ui.map { Map } else { Pause });
        }
        if initial == self.page && self.page != Play && !(self.page == Map && self.town.near) {
            self.glide(vec2(a.axis, ui.gaze), get_frame_time().min(0.1));
        }
        self.animate(get_frame_time(), ui);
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
    pub fn background(&self, w: &World, show: &crate::hook::Show, alpha: f32, height: f32) {
        if self.at_title() {
            self.backdrop(show);
            return;
        }
        if crate::district::draw(
            &self.district,
            w.route.room,
            vec2(self.width, height),
            (w.seen_body(alpha).mid() - 480.) / 480.,
            w.ticks as f32 + alpha,
        ) {
            return;
        }
        let width = self.width;
        let sky = cover(vec2(width, height), vec2(16., 9.));
        draw_texture_ex(
            &self.sky,
            sky.x,
            sky.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(sky.size()),
                ..Default::default()
            },
        );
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
            crate::hook::air::veil(vec2(width, height), width * 0.5, 0.5, w.ticks as f32, dusk);
        } else {
            draw_rectangle(0., (540. - height) * 0.5, width, height, dusk);
        }
        for i in 0..62 {
            let t = w.ticks as f32 * 0.01 + i as f32;
            let x = ((i * 173) as f32 + 14. * t.sin()) % width;
            let y = 500. - ((i * 97) as f32 + t * 9.) % 435.;
            draw_circle(x, y, 1. + t.cos() * 0.6, Color::new(1., 0.85, 0.54, 0.62));
        }
    }
    /// 지금 화면이 쓰는 말.
    pub(super) fn words(&self) -> &'static Words {
        #[cfg(feature = "dev")]
        if self.longer {
            return words::long();
        }
        &words::KO
    }
    /// 손에 쥔 것. 차례는 터치, 패드, 자판이다.
    fn hand(&self) -> usize {
        if self.touch {
            0
        } else if self.pad {
            1
        } else {
            2
        }
    }
    fn goal(w: &World, t: &Words) -> Say {
        use Room::*;
        let r = &w.route;
        match r.room {
            A if r.at_gate(&w.player.body, &w.line) => t.to_city,
            // 막 들어선 사람에게는 돌아가는 법보다 종이 먼저다.
            City if r.bell.is_some() && r.at_gate(&w.player.body, &w.line) => t.to_hall,
            City if r.rang == 0 => t.ring_first,
            City if r.rang.count_ones() as usize == w.line.bells.len() => t.rang_all,
            City => t.next_bell,
            A if r.shortcut && w.player.body.y < 260. => t.a_upper,
            A if r.shortcut => t.a_bounce,
            A if w.player.body.x < 56. => t.a_locked,
            A if r.ability => t.a_belfry,
            A => t.a_market,
            B if r.ability => t.b_belfry,
            B => t.b_engine,
            C if !r.ability => t.c_device,
            C if r.notice > 0 => t.c_spring,
            C => t.c_belfry,
            F if r.gate => t.f_open,
            F if w.echo_opens() => t.f_run,
            F if r.chime > 0 && !w.echo.ready() => t.f_wait,
            F if r.chime > 0 && w.echo_would_open() => t.f_now,
            F if w.player.body.x > 300. => t.f_latch,
            F if !w.echo.ready() => t.f_latch_bell,
            F => t.f_bell_latch,
            D if w.player.body.y < 260. => t.d_upper,
            D if w.player.body.x > 560. => t.d_back,
            D => t.d_bounce,
            E if r.reward => t.e_lit,
            E => t.e_choice,
            Lab => t.lab_spring,
            Drill => t.drill,
            Arena => "",
        }
    }
    /// 싸움과 종탑에서 먼저 띄우는 한 줄과, 함께 밝힐 버튼.
    fn tip(w: &World, gleams: bool, t: &Words) -> Option<(Say, usize)> {
        use crate::combat::Move;
        let learned = |skill: Move| Self::learned(w, skill);
        if w.holding() {
            return Some((t.holding, 0));
        }
        // 갈고리로 끌어온 적은 이미 검 앞에 있다. 뛰면 오히려 못 벤다.
        if w.player.grounded && w.enemies.iter().any(|e| e.hp > 0 && e.waits(&w.player)) {
            return Some((t.strike, 0));
        }
        // 적이 끌려오는 동안에는 줄을 탄 공격을 알린다. 내가 끌려갈 때의 것은 `told`에 있다.
        if matches!(w.line.rope, crate::hook::Rope::Yank { .. }) && !learned(Move::Swat) {
            return Some((t.tow_in, 0));
        }
        // 되감는 동안에는 그림자가 띄운 적이 아직 멀다.
        if w.echo.rewind().is_none()
            && w.enemies
                .iter()
                .any(|e| e.motion == crate::combat::Motion::Air && e.hp > 0)
        {
            // 이미 뜬 몸에게 점프를 시키지 않는다.
            return Some(if w.player.grounded {
                (t.leap, 1)
            } else {
                (t.air_combo, 0)
            });
        }
        if w.enemies.iter().any(|e| crate::cue::dread(e).is_some()) {
            return Some((t.dread, 2));
        }
        if gleams {
            return Some((t.gleam, 2));
        }
        if w.training || w.route.room == Room::B && w.enemies.iter().any(|e| e.hp > 0) {
            if w.enemies.iter().any(|e| {
                e.hp > 0
                    && matches!(
                        e.kind,
                        crate::enemy::Kind::Patrol | crate::enemy::Kind::Leaper
                    )
            }) {
                if !learned(Move::Launch) {
                    return Some((t.try_launch, 0));
                }
                if !learned(Move::Grip) {
                    return Some((t.try_grip, 0));
                }
                if !learned(Move::Crash) {
                    return Some((t.try_throw, 0));
                }
                if !learned(Move::Swat) {
                    return Some((t.try_tow, 4));
                }
            } else if w.training {
                return Some(shot_tip(w, t));
            }
        }
        if w.route.room == Room::C
            && w.route.ability
            && w.route.notice == 0
            && w.projectiles
                .iter()
                .any(|p| !p.reflected && (p.body.mid() - w.player.body.mid()).abs() < 180.)
        {
            return Some(shot_tip(w, t));
        }
        if w.route.room == Room::D
            && !w.route.boss
            && w.player.body.x > 510.
            && w.player.body.y > 300.
        {
            return Some((t.boss_choice, 1));
        }
        if w.route.room == Room::F && !w.route.gate && !w.echo_opens() && w.player.body.x > 430. {
            return Some((t.f_latch, 0));
        }
        None
    }
    /// 한 번이라도 써 본 기술인가.
    fn learned(w: &World, skill: crate::combat::Move) -> bool {
        w.fight.seen & (1 << skill as u32) != 0
    }
    /// 처음 몇 번 겨누는 동안인가. 이때는 쏘지 않고 거두는 회피 버튼도 함께 빛난다.
    fn first_aims(w: &World) -> bool {
        let first = w.route.room == Room::A || w.route.room.open();
        first && w.line.hooks < 3 && w.line.focus.steady()
    }
    fn hint(&self, w: &World) -> (Say, Option<usize>) {
        Self::told(w, &self.guide, self.words(), self.hand())
    }
    /// 지금 보일 안내와 빛날 버튼. `hand`는 손에 쥔 것이다.
    fn told(
        w: &World,
        guide: &crate::guide::Guide,
        t: &Words,
        hand: usize,
    ) -> (Say, Option<usize>) {
        use crate::guide::Step::*;
        if Self::first_aims(w) {
            // 처음 몇 번 겨누는 동안에는 쏘지 않고 거두는 법도 함께 보인다.
            return (t.aiming[hand], Some(4));
        }
        let restart = (t.reset, None);
        if w.line.hero.down > 0 {
            return restart;
        }
        // 첫 거리에서 배우는 동안에는 새 공격이나 쳐내기, 못 막는 공격의 안내가 끼어들지 않는다. 회피는 누르는 버튼이 같다.
        let step = guide.step(w);
        let lesson = w.route.room.open() && !matches!(step, Route | Return);
        if w.line.hanging() {
            // 큰 적에게 끌려가는 줄은 닿으면 저절로 풀린다. 놓는 법보다 닿을 때 할 일이 먼저다.
            let towed = matches!(w.line.rope, crate::hook::Rope::Stuck { foe: Some(_), .. });
            if towed && !lesson && !Self::learned(w, crate::combat::Move::Pierce) {
                return (t.tow_out, Some(0));
            }
            return (t.let_go[hand], Some(1));
        }
        if w.holding() {
            return (t.throw[hand], Some(4));
        }
        // 거점에 선 까닭을 먼저 알린다. 방의 안내는 그다음이다.
        if step == Return {
            return restart;
        }
        // 세 번 맞힌 바로 그때 한 번 알려 준다. 써 보면 더 띄우지 않는다.
        if w.echo.shade.marks() == crate::shade::MARKS
            && !Self::learned(w, crate::combat::Move::Shade)
            && w.echo_hunts()
        {
            return (t.shade[hand], Some(3));
        }
        let tip = Self::tip(w, guide.parries(w), t);
        if let Some((tip, key)) = tip.filter(|_| !lesson) {
            return (tip, Some(key));
        }
        // 처음 한 번만 나오는 안내를 가리지 않게, 헛쏠 때마다 나오는 이것은 그 아래에 둔다.
        if guide.high(w) {
            return (t.high[hand], Some(4));
        }
        if w.route.room == Room::A && w.route.at_gate(&w.player.body, &w.line) {
            return (Self::goal(w, t), Some(5));
        }
        if w.route.room == Room::F
            && !w.route.gate
            && w.echo.ready()
            && !w.echo_opens()
            && (w.route.rung || w.player.body.x < 175.)
        {
            if w.route.chime > 0 && w.echo_would_open() {
                return (t.echo_now[hand], Some(3));
            }
            if w.player.body.x <= 300. {
                return (Self::goal(w, t), Some(0));
            }
        }
        match step {
            Move => (t.learn_move[hand], Some(5)),
            Jump => (t.learn_jump[hand], Some(1)),
            // 도시에서 베기를 묻는 것은 길을 막은 벽돌이다.
            Attack if w.route.room.open() => (t.learn_brick[hand], Some(0)),
            Attack => (t.learn_cut[hand], Some(0)),
            Dodge => (t.learn_dodge[hand], Some(2)),
            Echo => (t.learn_echo[hand], Some(3)),
            Hook => (t.learn_hook[hand], Some(4)),
            Aim => (t.learn_aim[hand], Some(4)),
            Return => restart,
            // 첫 종을 울린 뒤로는 화살표만으로 충분하다. 할 일은 멈춘 화면에 있다.
            Route if w.route.room.open() && w.route.rang != 0 => ("", None),
            Route if guide.between(w) => ("", None),
            Route => (Self::goal(w, t), None),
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
    /// 월드가 움직인 뒤 한 번 읽어 둔다. 메뉴와 안내의 글은 이때의 모습을 말한다.
    pub fn heed(&mut self, w: &World, dt: f32) {
        self.clock += dt;
        if self.page == Map && w.route.room.open() {
            self.town.drift(&w.route.trail);
        }
        self.news = board::News::of(w, &self.town, self.words());
        if self.page != Play || screen_height() > screen_width() {
            return;
        }
        if self.hide_tips {
            self.reader.clear();
            return;
        }
        let many = self.signs(w).hint.as_ref().map_or(1, |c| c.pages.len());
        self.reader.hear(self.hint(w), many, dt);
    }
    /// 놀이 화면 위쪽의 글. 메뉴에서는 저장하지 못했다는 알림만 나온다.
    fn signs(&self, w: &World) -> Rc<signs::Signs> {
        let t = self.words();
        let skill = match w.fight.last {
            crate::combat::Move::None => "",
            last => t.skills[last as usize - 1],
        };
        // 거점 알림은 처마에 거는 조준점과 같은 자리다. 겨누는 동안에는 비켜 준다.
        let arrived =
            !self.hide_tips && !self.practice && Self::arrived(w) && !w.line.focus.steady();
        let cues = signs::Cues {
            width: self.width,
            grain: self.letters.grain(),
            touch: self.touch,
            pad: self.pad,
            large: self.large,
            play: self.page == Play,
            hint: self.reader.hint.0,
            key: self.reader.hint.1,
            skill: if w.fight.timer > 0 { skill } else { "" },
            arrived: arrived.then(|| whereat(w, w.route.checkpoint, t)),
            warning: self.warning > 0.,
        };
        if let Some((old, signs)) = &*self.shown.borrow() {
            if *old == cues {
                return signs.clone();
            }
        }
        let signs = Rc::new(signs::compose(&cues, &self.loom()));
        *self.shown.borrow_mut() = Some((cues, signs.clone()));
        signs
    }
    /// 귀를 둥글린 바탕.
    fn pill(r: Rect, round: f32, c: Color) {
        use std::f32::consts::{FRAC_PI_2, PI};
        let k = round.min(r.h * 0.5);
        let corners = [
            (vec2(r.x + k, r.y + k), PI),
            (vec2(r.right() - k, r.y + k), PI + FRAC_PI_2),
            (vec2(r.right() - k, r.bottom() - k), 0.),
            (vec2(r.x + k, r.bottom() - k), FRAC_PI_2),
        ];
        let path: Vec<Vec2> = corners
            .into_iter()
            .flat_map(|(p, a)| pen::bow(p, Vec2::splat(k), a, a + FRAC_PI_2))
            .collect();
        pen::Pen::new().shape(&path, c);
    }
    /// 안내가 아닌 글이 지금 보일 장.
    fn turn(&self, s: &Caption) -> usize {
        page_at(s.pages.len(), self.clock, signs::EACH)
    }
    /// 글이 자리를 넘은 곳을 개발판에서 눈에 띄게 한다. 게임은 멈추지 않는다.
    #[cfg(feature = "dev")]
    fn flag(spilled: bool, r: Rect) {
        if spilled {
            draw_rectangle_lines(r.x - 3., r.y - 3., r.w + 6., r.h + 6., 6., RED);
        }
    }
    /// 놀이 중의 글 하나. 장이 여럿이면 몇째 장인지 밑에 점으로 보인다.
    fn sign(&self, s: &Caption, round: f32, page: usize, c: Color) {
        #[cfg(feature = "dev")]
        Self::flag(s.spilled, s.plate);
        Self::pill(s.plate, round, INK);
        for l in &s.pages[page.min(s.pages.len() - 1)] {
            self.letters.write(l, c, true);
        }
        let many = s.pages.len();
        for i in 0..if many > 1 { many } else { 0 } {
            let x = s.plate.center().x + (i as f32 - (many - 1) as f32 * 0.5) * 14.;
            let p = vec2(x, signs::dots(s));
            circle(p, 5., INK);
            circle(
                p,
                if i == page { 3.6 } else { 2.2 },
                if i == page { c } else { GRAY },
            );
        }
    }
    /// 안내가 말하는 버튼의 그림. 터치에서는 화면의 그 버튼도 함께 빛난다.
    fn keycap(&self, act: usize, cap: &Pane<()>, ticks: u64) {
        let glow = 2. + (ticks as f32 * 0.1).sin();
        let (r, p) = (cap.window(), cap.window().center());
        Self::pill(r, 24., INK);
        if act == 5 {
            // 방향은 어느 쪽인지 글이 말한다.
            for d in [vec2(1., 0.), vec2(0., 1.), vec2(-1., 0.), vec2(0., -1.)] {
                let tip = p + d * 16.;
                draw_triangle(
                    tip,
                    tip - d * 7. + d.perp() * 6.,
                    tip - d * 7. - d.perp() * 6.,
                    ICE,
                );
            }
            ring(p, 23., glow, ICE);
            return;
        }
        // 이름이 길면 고리도 옆으로 늘어난다.
        let out = r.w * 0.5 - 24.;
        if out > 0.5 {
            let (a, b) = (p - vec2(out, 0.), p + vec2(out, 0.));
            for (q, turn) in [(a, 90.), (b, -90.)] {
                draw_arc(q.x, q.y, 24, 23., turn, glow, 180., WHITE);
            }
            for y in [-23. - glow, 23.] {
                draw_rectangle(a.x, p.y + y, 2. * out, glow, WHITE);
            }
        } else {
            ring(p, 23., glow, WHITE);
        }
        if self.touch {
            self.small(act, p, 0.62, WHITE);
        }
        for (l, ()) in cap.lines(Scroll::default()) {
            self.letters.write(&l, WHITE, true);
        }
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
    fn hud(&self, w: &World, aimed: Option<Vec2>) {
        let width = self.width;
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
        let signs = self.signs(w);
        let key = self.reader.hint.1;
        let show = signs.hint.is_some();
        if let Some(s) = &signs.skill {
            self.sign(s, 0., self.turn(s), BRASS);
        }
        if let Some(s) = &signs.hint {
            self.sign(s, 21., self.reader.page(s.pages.len()), WHITE);
            if let (Some(act), Some(cap)) = (key, &signs.cap) {
                self.keycap(act, cap, w.ticks);
            }
        }
        if let Some(s) = &signs.arrived {
            self.sign(s, 17., self.turn(s), BRASS);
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
            // 버튼 위에 겨눈 자리의 집중 고리가 얹히면 빛을 거둔다. 고리 둘이 겹치면 둘 다 안 읽힌다.
            let bare = aimed.is_none_or(|at| (at - p).length() > r + 14.);
            let lit = key == Some(act) || act == DODGE && Self::first_aims(w);
            if show && lit && bare {
                ring(p, r - 2., 2. + pulse * 3., WHITE);
            }
            if act == 2 && w.player.cooldown > 0 {
                let h = 30. * (1. - w.player.cooldown as f32 / 30.).clamp(0., 1.);
                line(p + vec2(-15., 29.), p + vec2(h - 15., 29.), 4., ICE);
            }
            ring(p, r - 1., 2., Color { a: 0.68, ..c });

            if act == 2 {
                slip(p, self.way_out(w), c);
            } else {
                emblem(act, p, c);
            }
        }
    }
    /// 지금 회피하면 갈 쪽.
    fn way_out(&self, w: &World) -> f32 {
        let push = self.stick.map_or(0., |(_, _, d)| axis(d.x));
        w.player.way(push, Default::default()).1
    }
    /// `aimed`는 버튼 밑에 드는 조준 표시가 화면에 놓인 자리.
    pub fn draw(&self, w: &World, aimed: Option<Vec2>) {
        if screen_height() > screen_width() {
            draw_rectangle(0., -3000., self.width, 6540., color_u8!(5, 18, 29, 243));
            let pane = signs::turned(self.width, &self.loom());
            let still = Scroll::default();
            if let Some((r, _)) = pane.spots(still).find(|s| *s.1) {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 7., BRASS);
                diamond(r.right() - 23., r.center().y, 7., ICE);
            }
            for (l, title) in pane.lines(still) {
                self.letters
                    .write(&l, if *title { WHITE } else { ICE }, true);
            }
            return;
        }
        self.screen(w, aimed);
        if let Some(s) = &self.signs(w).warning {
            // 메뉴에서는 제목 위에 잠깐 얹힌다. 뒤의 글이 비치지 않게 한 겹 더 어둡게.
            let r = s.plate;
            if self.page != Play {
                draw_rectangle(r.x, r.y, r.w, r.h, INK);
            }
            self.sign(s, 0., self.turn(s), WHITE);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., LILAC);
        }
    }
    fn screen(&self, w: &World, aimed: Option<Vec2>) {
        if self.page == Play {
            self.hud(w, aimed);
            self.after();
        } else {
            self.menu(w);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::KO;
    #[cfg(feature = "dev")]
    #[test]
    fn the_backdrop_covers_phones_and_tablets_alike() {
        // 21:9, 19.5:9, 16:9, 1180x820, 4:3. 위아래와 양옆 어디에도 빈 띠가 없다.
        for view in [
            vec2(1260., 540.),
            vec2(1170., 540.),
            vec2(960., 540.),
            vec2(960., 667.),
            vec2(960., 720.),
        ] {
            let r = cover(view, vec2(1672., 941.));
            let top = (540. - view.y) * 0.5;
            assert!(r.x <= 0.01 && r.right() >= view.x - 0.01, "{view}");
            assert!(
                r.y <= top + 0.01 && r.bottom() >= top + view.y - 0.01,
                "{view}"
            );
            assert!((r.w / r.h - 1672. / 941.).abs() < 1e-3);
        }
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
        let mut told = vec![Panel::goal(&w, &KO)];
        for i in 0..ticks {
            w.step(act(&w, i), Default::default());
            let now = Panel::goal(&w, &KO);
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
                assert_eq!(Panel::goal(w, &KO), RUN);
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
                        let now = Panel::goal(&w, &KO) == NOW;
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
                            assert_eq!(
                                (Panel::goal(&w, &KO), Panel::tip(&w, false, &KO)),
                                (RUN, None)
                            );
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
        assert_eq!(Panel::tip(&w, false, &KO), Some(shot_tip(&w, &KO)));
        let (tip, key) = shot_tip(&w, &KO);
        assert!(tip.contains("점프") && key == 1);
        w.player.grounded = false;
        assert_eq!(shot_tip(&w, &KO).1, 0);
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
    /// 처음 겨누는 동안에는 땅에서도 줄에서도 거두는 법을 알릴 때다.
    #[test]
    fn the_first_aims_say_how_to_cancel() {
        use crate::{input::Actions, tuning::Tuning, world::World};
        let go = |w: &mut World, hook: bool, held: bool| {
            let a = Actions {
                hook,
                hook_held: held,
                lean: vec2(0.34, -0.94),
                ..Default::default()
            };
            w.heed(&a, 1. / 60., false);
            w.step(a, Tuning::default());
        };
        // 회랑과, 새 탐험이 시작하는 도시.
        for (mut w, x) in [
            (World::new(crate::scene::Scene::Explore), 440.),
            (World::fresh(), 24.5 * 40.),
        ] {
            w.player.body.x = x;
            let room = w.route.room;
            for hang in [false, true] {
                assert_eq!(w.line.hanging(), hang, "{room:?}");
                go(&mut w, true, true);
                for _ in 0..20 {
                    go(&mut w, false, true);
                }
                assert!(Panel::first_aims(&w), "{room:?} {hang}");
                for _ in 0..60 {
                    go(&mut w, false, false);
                }
                assert!(!Panel::first_aims(&w), "{room:?} {hang}");
            }
        }
    }
    /// 갈고리로 끌어온 나는 적 앞에서는 바로 베라고 하고, 그대로 하면 맞는다. 위 베기로 띄운 적은 따라 뛰라고 한다.
    #[test]
    fn a_reeled_foe_asks_for_the_blade_at_once() {
        use crate::{combat::Motion, input::Actions, scene::Scene, tuning::Tuning, world::World};
        const CUT: (&str, usize) = ("지금 공격하세요", 0);
        const LEAP: (&str, usize) = ("점프로 따라가 공중에서 공격하세요", 1);
        let go = |w: &mut World, n: usize, a: Actions| {
            for i in 0..n {
                w.step(
                    if i == 0 { a } else { Actions::default() },
                    Tuning::default(),
                );
                w.line.freeze = w.freeze;
            }
        };
        let cut = |aim: i8| Actions {
            attack: true,
            aim,
            ..Default::default()
        };
        for weapon in crate::combat::Weapon::ALL {
            for side in [-1., 1.] {
                for far in [90., 180., 300.] {
                    let mut w = World::new(Scene::Flyer);
                    w.weapon = weapon;
                    w.player.body.x = 480.;
                    w.enemies[0].body.x = 480. + side * far;
                    go(&mut w, 1, Actions::default());
                    let b = w.enemies[0].body;
                    let to = vec2(b.mid(), b.y + b.h * 0.5) - w.line.hero.chest();
                    let hook = Actions {
                        hook: true,
                        lean: to.normalize(),
                        ..Default::default()
                    };
                    go(&mut w, 1, hook);
                    let tag = format!("{weapon:?} {side} {far}");
                    let come = (0..60).any(|_| {
                        go(&mut w, 1, Actions::default());
                        w.enemies[0].motion == Motion::Air
                    });
                    assert!(come && w.player.grounded, "{tag}");
                    // 안내를 본 뒤 0.3초쯤에 누른 손도 맞힌다.
                    for _ in 0..18 {
                        assert_eq!(Panel::tip(&w, false, &KO), Some(CUT), "{tag}");
                        go(&mut w, 1, Actions::default());
                    }
                    let full = w.enemies[0].hp;
                    go(&mut w, 14, cut(0));
                    assert!(w.enemies[0].hp < full, "{tag}");
                }
            }
        }
        let mut w = World::new(Scene::Patrol);
        w.enemies.truncate(1);
        w.enemies[0].body.x = w.player.body.x + 50.;
        w.player.face = 1.;
        let up = (0..40).any(|i| {
            go(&mut w, 1, if i == 0 { cut(-1) } else { Actions::default() });
            w.enemies[0].motion == Motion::Air
        });
        assert!(up && w.player.grounded);
        assert_eq!(Panel::tip(&w, false, &KO), Some(LEAP));
    }
    /// 줄을 탄 공격의 안내는 다른 안내에 가리지 않고 화면까지 나온다. 해 보면 거두고, 벽에 건 줄은 늘 놓는 법을 알린다.
    #[test]
    fn the_blade_on_a_rope_is_told_on_the_screen() {
        use crate::{combat::Move, enemy::Enemy, enemy::Kind, guide::Guide, hook::Rope};
        use crate::{input::Actions, scene::Scene, tuning::Tuning, world::World};
        let fire = |lean| Actions {
            hook: true,
            lean,
            ..Default::default()
        };
        let go = |w: &mut World, a| {
            w.step(a, Tuning::default());
            w.line.freeze = w.freeze;
        };
        let told = |w: &World, hand| Panel::told(w, &Guide::default(), &KO, hand);
        let towed = |w: &World| matches!(w.line.rope, Rope::Stuck { foe: Some(_), .. });
        let yanked = |w: &World| matches!(w.line.rope, Rope::Yank { .. });
        // 톡 쏜 뒤 줄이 걸려 있는 동안 화면에 나온 안내를 모두 모은다.
        let seen = |mut w: World, lean, on: &dyn Fn(&World) -> bool, hand| {
            go(&mut w, fire(lean));
            let mut all = vec![];
            for _ in 0..90 {
                go(&mut w, Actions::default());
                if on(&w) {
                    all.push(told(&w, hand));
                }
            }
            assert!(!all.is_empty());
            all.dedup();
            all
        };
        let facing = |kind, skills: &[Move]| {
            let mut w = World::new(Scene::Patrol);
            w.enemies = vec![Enemy::new(kind, 560.)];
            w.player.body.x = 300.;
            w.fight.seen = skills.iter().map(|&m| 1 << m as u32).sum();
            w
        };
        for (hand, &let_go) in KO.let_go.iter().enumerate() {
            let off = (let_go, Some(1));
            // 큰 적에게 끌려간다.
            let w = facing(Kind::Boss, &[]);
            assert_eq!(seen(w, Vec2::ZERO, &towed, hand), [(KO.tow_out, Some(0))]);
            let w = facing(Kind::Boss, &[Move::Pierce]);
            assert_eq!(seen(w, Vec2::ZERO, &towed, hand), [off]);
            // 벽에 건 줄.
            let up = vec2(0.6, -0.8);
            let wall = |w: &World| w.line.hanging() && !towed(w);
            assert_eq!(seen(facing(Kind::Dummy, &[]), up, &wall, hand), [off]);
            // 작은 적이 끌려온다.
            let w = facing(Kind::Patrol, &[]);
            assert_eq!(seen(w, Vec2::ZERO, &yanked, hand), [(KO.tow_in, Some(0))]);
            let w = facing(Kind::Patrol, &[Move::Swat]);
            let after = seen(w, Vec2::ZERO, &yanked, hand);
            assert!(after.iter().all(|h| h.0 != KO.tow_in), "{after:?}");
            // 띄우고 들고 던져 본 뒤에는 거는 것부터 권한다.
            let mut w = facing(Kind::Patrol, &[Move::Launch, Move::Grip, Move::Crash]);
            w.training = true;
            assert_eq!(told(&w, hand), (KO.try_tow, Some(4)));
            w.fight.seen |= 1 << Move::Swat as u32;
            assert_ne!(told(&w, hand).0, KO.try_tow);
            // 첫 거리에서 배우는 동안에는 새 공격이 끼어들지 않는다.
            let mut w = World::new(Scene::City);
            w.line.rope = Rope::Stuck {
                at: w.line.hero.at,
                len: 100.,
                foe: Some(0),
                crack: false,
                age: 0,
            };
            assert_eq!(told(&w, hand), off);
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
