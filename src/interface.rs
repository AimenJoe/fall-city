use crate::{
    input::{Actions, Begin, Ui},
    route::Room,
    save::Settings as Choices,
    text::{scatter, Node, Pad, Pane, Place, Scroll, Side, Type},
    words::{self, Say, Words},
    world::World,
};
use board::{numbered, Board};
use letters::Letters;
use macroquad::prelude::*;
use std::{cell::RefCell, rc::Rc};
mod board;
mod chime;
mod dialogue;
mod hud;
mod journal;
mod letters;
mod menu;
mod paint;
mod pen;
mod seats;
mod signs;
mod tells;
mod title;
pub mod town;
pub use chime::Chime;
pub use hud::Lead;
pub use seats::Sheet;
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
    pub report: dialogue::Report,
    pub chapter: crate::station::Chapter,
    /// 올의 갈고리를 빌려 쓰는 동안.
    pub lent: bool,
    pub echo_open: bool,
    pub empty_hands: bool,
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
    pub nearby: Option<crate::opening::Target>,
    using: Option<(u64, crate::opening::Target)>,
    stick: Option<(u64, Vec2, Vec2)>,
    held: Vec<(u64, usize)>,
    /// 위아래와 좌우를 이미 누르고 있었는지. 한쪽을 누른 채 다른 쪽을 새로 누를 수 있다.
    nav: [bool; 2],
    pub sky: Texture2D,
    pub courier: Texture2D,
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
pub(crate) fn axis(dx: f32) -> f32 {
    dx.signum() * ((dx.abs() - 8.) / 26.).clamp(0., 1.)
}
/// 패드 스틱의 방향은 그대로 두고, 가운데의 헐거운 자리와 끝까지 안 밀리는 자리만 걷어 낸다.
fn lean(v: Vec2) -> Vec2 {
    v.normalize_or_zero() * ((v.length() - 0.15) / 0.7).clamp(0., 1.)
}
pub(crate) fn gaze(dy: f32) -> f32 {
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
/// 메뉴 아래, 갈고리 위의 빈 자리.
fn use_key(width: f32, large: bool) -> (Vec2, f32) {
    if large {
        (vec2(width - 60., 156.), 50.)
    } else {
        (vec2(width - 73., 160.), 48.)
    }
}
/// 차례는 공격, 점프, 회피, 잔상, 갈고리다.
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
            chapter: Default::default(),
            lent: false,
            echo_open: true,
            empty_hands: false,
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
            nearby: None,
            using: None,
            stick: None,
            held: vec![],
            nav: [false; 2],
            width: 960.,
            district: crate::district::Scene::new(),
            sky: Texture2D::from_image(&sky),
            courier: Texture2D::from_file_with_format(
                include_bytes!("../assets/courier.png"),
                Some(ImageFormat::Png),
            ),
            report: Default::default(),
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
        self.using = None;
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
        self.news.book.page = None;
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
            Replay(record) => self.replay(record),
            Leaf(by) => {
                self.town.settle();
                self.news.book.turn(by);
                if by == 0 {
                    self.focus = 0;
                }
            }
            Tips => {
                self.hide_tips = !self.hide_tips;
                if !self.hide_tips {
                    // 다시 켠 사람은 다시 보고 싶은 사람이다.
                    self.guide.learned = 0;
                }
            }
            Skip => {
                self.guide.learned |= if self.chapter.permits(4) {
                    crate::guide::skill::ALL
                } else {
                    crate::guide::skill::BASIC
                };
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
    pub fn thumb_shift(&self, x: f32) -> f32 {
        thumb_shift(x, self.width, self.large)
    }
    /// 화면의 `p`에 그린 표시가 터치 버튼 밑에 드는가.
    pub fn covers(&self, p: Vec2) -> bool {
        self.touch
            && self.page == Play
            && (0..5).any(|i| {
                if !self.opens(self.action(i)) {
                    return false;
                }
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
        if self.report.open {
            self.report.pointer(kind, id, p, self.width);
            return;
        }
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
        if self.touch && self.page == Play {
            let (c, r) = use_key(self.width, self.large);
            if let Some((finger, target)) = self.using {
                if finger == id {
                    if kind == 3 && self.nearby == Some(target) && p.distance(c) <= r + 12. {
                        a.use_near = Some(target);
                    }
                    if kind >= 3 || p.distance(c) > r + 12. {
                        self.using = None
                    }
                    return;
                }
            } else if kind == 1 && p.distance(c) <= r {
                if let Some(target) = self.nearby {
                    self.using = Some((id, target));
                    return;
                }
            }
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
            // At the lower left edge a floating stick cannot be dragged farther left.
            // Keep the visible stick as the origin throughout its thumb area.
            let edge = cfg!(feature = "concourse") && p.x < origin.x && p.y >= origin.y - 116.;
            let o = if edge || p.distance(origin) < 116. {
                origin
            } else {
                p
            };

            self.stick = Some((id, o, p - o));
            return;
        }
        for i in 0..self.keys() {
            if !self.opens(self.action(i)) {
                continue;
            }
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
        if self.using.is_some_and(|(_, t)| Some(t) != self.nearby) {
            self.using = None;
        }
        let mut moved = false;
        if ui.pad || get_last_key_pressed().is_some() {
            moved |= self.hands(false, ui.pad);
            self.clear();
        }
        if screen_height() > screen_width() {
            self.clear();
            self.report.pointer(5, 0, Vec2::ZERO, self.width);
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
        if self.report.open {
            if !self.touch && !moved {
                let p = from_screen(mouse_position().into());
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.report.pointer(1, u64::MAX, p, self.width);
                }
                if is_mouse_button_released(MouseButton::Left) {
                    self.report.pointer(3, u64::MAX, p, self.width);
                }
            }
            let len = self.report.line(self.words()).2.chars().count();
            self.report.read(a, ui, len, get_frame_time().min(0.1));
            *a = Default::default();
            *ui = Default::default();
            self.clear();
            return;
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
                if self.page == Map && self.news.book.page.is_some() {
                    self.news.book.turn(0);
                    self.focus = 0;
                } else {
                    self.leave(match self.page {
                        End => End,
                        Settings | Lab | Confirm | Map | Armory | Guide => self.parent,
                        Title => Title,
                        _ => Play,
                    });
                }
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
            if self.using.is_some() || a.use_near.is_some() {
                a.axis = 0.;
                a.vertical = 0;
            }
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
        let page = self.news.book.page;
        self.news = board::News::of(w, &self.town, self.words());
        self.news.book.page = page.filter(|&i| i < self.news.book.len());
        if self.page != Play || screen_height() > screen_width() {
            return;
        }
        if self.guide.passage(w, 0.).is_some() {
            self.reader.clear();
            return;
        }
        if let Some(mut hint) =
            tells::station_hint(w, &self.guide, self.words(), self.hand(), self.hide_tips)
        {
            if self.touch {
                if let Some(target) = w.nearby() {
                    hint.0 = tells::touch_hint(target, self.words(), hint.0);
                }
            }
            self.reader.station(hint, self.words(), dt);
            return;
        }
        if self.hide_tips {
            self.reader.clear();
            return;
        }
        let many = self.signs(w).hint.as_ref().map_or(1, |c| c.pages.len());
        let (words, hand) = (self.words(), self.hand());
        let sit = tells::Sit::new(w, &self.guide);
        self.reader.hear(&sit, words, hand, many, dt);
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
            taken: if self.warning > 0. && self.page != Play {
                self.taken()
            } else {
                vec![]
            },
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
    /// 거점에 닿았거나 거점에서 다시 선 직후인가.
    fn arrived(w: &World) -> bool {
        w.route.notice > 0 && w.route.room == w.route.checkpoint
    }
    /// 위쪽의 안내 글이 끝나는 높이. 조준점과 집중 고리, 화면이 이 밑에 선다.
    pub fn brow(&self) -> f32 {
        let shown = self.shown.borrow();
        let hint = shown.as_ref().and_then(|(_, s)| s.hint.as_ref());
        hint.map_or(0., signs::foot).max(crate::hook::LINE)
    }
    /// 그 조작의 터치 버튼이 나와 있고 눌리는가.
    fn opens(&self, act: usize) -> bool {
        match act {
            0 => !self.empty_hands,
            3 => self.echo_open,
            _ => self.chapter.permits(act) || act == 4 && self.lent,
        }
    }
    /// 놀이 화면의 자리표. `aimed`는 버튼 밑에 드는 조준 표시, `lead`는 다음 종이 있는 쪽이다.
    pub fn sheet(
        &self,
        w: &World,
        aimed: Option<Vec2>,
        lead: Option<Lead>,
        paper: Option<Vec2>,
    ) -> Sheet {
        if self.report.open {
            return Sheet::default();
        }
        let signs = self.signs(w);
        let push = self.stick.map_or(0., |(_, _, d)| axis(d.x));
        let pages = signs.hint.as_ref().map_or(1, |s| s.pages.len());
        let gauge = hud::Gauge {
            chapter: w.route.chapter,
            lent: w.lent_here(),
            echo_open: w.route.permits(3),
            deaf: [w.deaf(0), w.deaf(1)],
            width: self.width,
            inset: self.inset(),
            touch: self.touch,
            large: self.large,
            swapped: self.swapped,
            ticks: w.ticks,
            hp: w.player.hp,
            charge: w.echo.charge(),
            ready: w.echo.ready(),
            marks: w.echo.shade.marks(),
            cooldown: w.player.cooldown,
            slip: w.player.way(push, Default::default()).1,
            held: std::array::from_fn(|i| self.held.iter().any(|(_, k)| *k == i)),
            stick: self.stick.map(|(_, o, x)| (o, x)),
            key: self.reader.hint.1,
            first_aims: tells::first_aims(w),
            first_move: self.guide.step(w) == crate::guide::Step::Move,
            aimed,
            paper,
            lead,
            page: self.reader.page(pages),
            clock: self.clock,
        };
        if self.page == Play {
            let mut sheet = hud::compose(&gauge, &signs);
            if self.touch {
                if let Some(target) = w.nearby() {
                    self.place_use(target, &mut sheet);
                }
            }
            return sheet;
        }
        let mut sheet = Sheet::default();
        hud::words(&gauge, &signs, &mut sheet);
        sheet
    }
    /// 메뉴나, 놀이 화면의 버튼과 표시.
    pub fn draw(&self, w: &World, sheet: &Sheet) {
        if screen_height() > screen_width() {
            self.turned(&self.loom());
        } else if self.page == Play {
            self.lay(sheet, |s| !s.item.wordy());
        } else if !self.report.open {
            self.menu(w);
        }
    }
    /// 글. 화면에서 무엇보다 나중에 그려 아무것도 글을 덮지 못한다.
    pub fn tell(&self, sheet: &Sheet) {
        if screen_height() > screen_width() {
            return;
        }
        self.lay(sheet, |s| s.item.wordy());
        #[cfg(feature = "dev")]
        for (a, b) in sheet.clashes() {
            paint::flag(true, a.shape.bounds());
            paint::flag(true, b.shape.bounds());
        }
        if self.page == Play || self.report.open {
            self.after();
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::KO;
    /// 막 켠 사람에게 나올 안내와 빛날 버튼.
    fn said(w: &World) -> (Say, Option<usize>) {
        tells::tests::told(w, &Default::default(), &KO, 0)
    }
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
        let mut told = vec![tells::goal(&w, &KO)];
        for i in 0..ticks {
            w.step(act(&w, i), Default::default());
            let now = tells::goal(&w, &KO);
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
                assert_eq!(tells::goal(w, &KO), RUN);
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
                        let now = tells::goal(&w, &KO) == NOW;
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
                            assert_eq!((tells::goal(&w, &KO), said(&w).0), (RUN, RUN));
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
        assert_eq!(said(&w), (KO.shot, Some(1)));
        assert!(KO.shot.contains("점프"));
        w.player.grounded = false;
        assert_eq!(said(&w), (KO.shot, Some(0)));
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
                assert!(tells::first_aims(&w), "{room:?} {hang}");
                for _ in 0..60 {
                    go(&mut w, false, false);
                }
                assert!(!tells::first_aims(&w), "{room:?} {hang}");
            }
        }
    }
    /// 갈고리로 끌어온 나는 적 앞에서는 바로 베라고 하고, 그대로 하면 맞는다. 위 베기로 띄운 적은 따라 뛰라고 한다.
    #[test]
    fn a_reeled_foe_asks_for_the_blade_at_once() {
        use crate::{combat::Motion, input::Actions, scene::Scene, tuning::Tuning, world::World};
        const CUT: (&str, Option<usize>) = ("지금 공격하세요", Some(0));
        const LEAP: (&str, Option<usize>) = ("점프로 따라가 공중에서 공격하세요", Some(1));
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
                        assert_eq!(said(&w), CUT, "{tag}");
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
        assert_eq!(said(&w), LEAP);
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
        let told = |w: &World, hand| tells::tests::told(w, &Guide::default(), &KO, hand);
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
            // 맞는다는 신호가 뜨면 비켜나고, 줄을 놓으라고도 하지 않는다.
            let all = seen(w, Vec2::ZERO, &towed, hand);
            assert_eq!(all[0], (KO.try_tow, Some(0)));
            assert!(all[1..].iter().all(|h| h.0.is_empty()), "{all:?}");
            let w = facing(Kind::Boss, &[Move::Pierce]);
            assert_eq!(seen(w, Vec2::ZERO, &towed, hand), [off]);
            // 벽에 건 줄.
            let up = vec2(0.6, -0.8);
            let wall = |w: &World| w.line.hanging() && !towed(w);
            assert_eq!(seen(facing(Kind::Dummy, &[]), up, &wall, hand), [off]);
            // 작은 적이 끌려온다.
            let w = facing(Kind::Patrol, &[]);
            assert_eq!(seen(w, Vec2::ZERO, &yanked, hand), [(KO.try_tow, Some(0))]);
            let w = facing(Kind::Patrol, &[Move::Swat]);
            let after = seen(w, Vec2::ZERO, &yanked, hand);
            assert!(after.iter().all(|h| h.0 != KO.try_tow), "{after:?}");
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
    #[test]
    fn nearby_key_clears_menu_and_all_five_controls() {
        for width in [960., 1168., 1208.] {
            for large in [false, true] {
                let (p, r) = use_key(width, large);
                assert!(p.y - r >= 105. && p.x + r < width);
                for i in 0..5 {
                    let (q, b) = button(width, large, i);
                    assert!(p.distance(q) > r + b + 9., "{large} {i}");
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

#[cfg(feature = "concourse")]
impl Panel {
    pub(crate) fn promenade_controls(&self) {
        use seats::{Item, Shape};
        let mut sheet = Sheet::default();
        if self.touch {
            let ink = color_u8!(12, 26, 44, 136);
            let gold = color_u8!(255, 240, 203, 223);
            let (o, d) = self
                .stick
                .map(|(_, o, d)| (o, d))
                .unwrap_or((vec2(120., 441.), Vec2::ZERO));
            let mut stick = sheet.take(Item::Stick, Shape::Disc(o, 66.));
            stick.disc(o, 65., ink);
            stick.ring(o, 65., 2., gold);
            let p = o + d.clamp_length_max(46.);
            stick.disc(p, 19., gold);
            let (j, r) = self.key(1);
            let mut jump = sheet.take(Item::Key(1), Shape::Disc(j, r + 1.));
            jump.disc(j, r, ink);
            jump.ring(j, r, 2., gold);
            for k in [-1., 1.] {
                jump.line(j + vec2(k * 17., 6.), j - vec2(0., 11.), 4., gold);
            }
        }
        if let Some(target) = self.nearby {
            let (p, r) = use_key(self.width, false);
            let label = match target {
                crate::opening::Target::Grab => "목도리",
                crate::opening::Target::Report => "신고",
                crate::opening::Target::Basket => "열차표",
                crate::opening::Target::Ledger => "장부",
                crate::opening::Target::Mechanic => "올",
                crate::opening::Target::Door => "중앙역",
                _ => "인도",
            };
            let msg = if self.touch {
                label.to_owned()
            } else {
                format!("E  {label}")
            };
            let mut button = sheet.take(Item::Nearby, Shape::Disc(p, r));
            button.disc(p, r, color_u8!(15, 32, 49, 233));
            button.ring(p, r - 4., 2., color_u8!(255, 220, 161, 255));
            self.promenade_text(&mut button, &msg, p, 23);
        }
        self.lay(&sheet, |_| true);
    }
    pub(crate) fn promenade_label(&self, msg: &str, p: Vec2, size: u16) {
        let mut sheet = Sheet::default();
        let mut label = sheet.take(
            seats::Item::Hint,
            seats::Shape::Slab(Rect::new(p.x - 320., p.y - 30., 640., 60.)),
        );
        self.promenade_text(&mut label, msg, p, size);
        self.lay(&sheet, |_| true);
    }
    fn promenade_text(&self, brush: &mut seats::Brush<'_>, msg: &str, p: Vec2, size: u16) {
        let cap = crate::text::caption(
            &self.letters,
            msg,
            crate::text::Told {
                ty: Type::body(size),
                pad: Vec2::ZERO,
                tail: Vec2::ZERO,
                rows: 1,
                mid: p.x,
                least: 0.,
            },
            &[Rect::new(p.x - 320., p.y - 30., 640., 60.)],
        );
        for line in &cap.pages[0] {
            brush.put(seats::Stroke::Text(
                line.clone(),
                color_u8!(255, 241, 209, 255),
            ));
        }
    }
}
