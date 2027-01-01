//! 메뉴의 뼈대: 화면마다 무엇이 어디에 놓이고, 어떻게 고르고, 어떻게 움직이는가.
//! 왼쪽의 줄 하나에 칸이 매달려 있고, 고른 칸에는 갈고리가 걸린다. 까닭은 docs/decisions/0013-menus.md.
use super::{
    board::{self, Board, Facts, Loom, Part, Sketch, Tone, Well},
    chime::Note,
    hud::emblem,
    paint::{diamond, flag, line, ring, stroke},
    place_name, Page, Panel, BRASS, ICE, INK, LILAC,
};
use crate::{
    hook::{Play as Hook, Show},
    input::{Begin, Ui},
    text::{Line, Pane, Scroll},
    words::{Say, Words},
    world::World,
};
use macroquad::prelude::*;
use std::rc::Rc;
use Page::*;

const CREAM: Color = color_u8!(255, 244, 220, 255);
const PALE: Color = color_u8!(200, 216, 222, 255);
const EMBER: Color = color_u8!(255, 179, 152, 255);
const NIGHT: Color = color_u8!(3, 12, 22, 255);
const TEAL: Color = color_u8!(20, 88, 104, 255);
/// 고른 칸이 걸린 모습을 보이고 나서 넘어간다. 바로 넘기면 눌린 그림이 한 장도 안 나온다.
const BITE: f32 = 0.09;
/// 열릴 때와 닫힐 때. 누른 사람은 기다리지 않아야 해서 닫힘이 더 짧다.
const OPEN: f32 = 0.2;
const SHUT: f32 = 0.14;
/// 들어선 뒤 안개가 걷히는 시간.
const CLEAR: f32 = 0.5;

pub struct Menu {
    /// 이 화면이 열린 뒤의 시간.
    age: f32,
    /// 게임이 켜진 뒤 첫 화면이 처음 열렸는가. 처음에만 칸이 차례로 내려온다.
    fresh: bool,
    clock: f32,
    /// 갈고리의 자리와 빠르기.
    rail: Vec2,
    speed: Vec2,
    /// 누르고 있는 손가락과 칸, 아직 그 칸 위에 있는가.
    press: Option<(u64, usize, bool)>,
    /// 고른 칸과 넘어가기까지 남은 시간.
    bite: Option<(usize, f32)>,
    /// 방금 손가락으로 고른 화면과 자리, 그 뒤로 흐른 시간.
    tapped: Option<(Page, Vec2, f32)>,
    /// 줄을 놓고 떨어지는 중. 끝나면 이 방법으로 연다.
    fall: Option<(Begin, f32)>,
    clear: f32,
    /// 막 닫힌 일시정지가 남긴 어둠.
    shut: f32,
    /// 앞 화면의 어둠. 메뉴에서 메뉴로 넘어갈 때 밝은 방이 번쩍 드러나지 않게 여기서 이어 간다.
    was: Veil,
    /// 기기가 움직임을 줄여 달라고 했는가.
    calm: bool,
    /// 노치와 둥근 모서리가 가리는 폭. 왼쪽과 오른쪽.
    inset: [f32; 2],
    /// 마지막으로 본 마우스의 자리. 손에 쥔 것이 바뀌면 다시 재고, 가만히 있던 자리로 칸을 옮기지 않는다.
    mouse: Option<Vec2>,
    notes: Vec<Note>,
    /// 화면보다 긴 창을 굴린 자리. 차례는 `Well`이다.
    rolls: [Scroll; 2],
    /// 굴리는 창 위에서 누른 손가락, 그 창, 지난 자리, 처음부터 움직인 만큼.
    drag: Option<(u64, Well, Vec2, f32)>,
}
/// 누른 손가락이 이만큼 움직이면 고르려는 것이 아니라 굴리려는 것이다.
const SLOP: f32 = 12.;
/// 글 뒤의 어둠. `from`까지 `near`로 짙다가 `to`에서 `far`가 된다.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Veil {
    from: f32,
    to: f32,
    near: f32,
    far: f32,
}
impl Veil {
    fn mix(self, b: Self, k: f32) -> Self {
        let f = |a: f32, b: f32| a + (b - a) * k;
        Self {
            from: f(self.from, b.from),
            to: f(self.to, b.to),
            near: f(self.near, b.near),
            far: f(self.far, b.far),
        }
    }
    /// 같은 모양으로 걷힌 것.
    fn gone(self) -> Self {
        Self {
            near: 0.,
            far: 0.,
            ..self
        }
    }
}
/// 화면마다의 어둠. 멈춘 동안에는 글이 놓이는 왼쪽만 짙어 하던 곳이 보인다.
/// `column`은 칸들의 너비다. 이름이 길어 칸이 넓어지면 어둠도 따라간다.
fn veil(page: Page, titled: bool, left: f32, column: f32, width: f32) -> Veil {
    let v = |from, to, near, far| Veil {
        from,
        to,
        near,
        far,
    };
    match page {
        Title => v(left, left + 660., 0.6, 0.),
        // 글이 끝나는 자리까지는 방의 밝은 표시가 메뉴의 표시처럼 비치지 않게 고르게 짙다.
        Pause => v(left + column - 140., left + column + 160., 0.96, 0.5),
        Settings if !titled => v(left + column - 80., left + column + 220., 0.96, 0.5),
        Settings => v(-20., width + 20., 0.94, 0.8),
        _ => v(-20., width + 20., 0.94, 0.9),
    }
}
/// `from`에서 `to`로 넘어갈 때 어둠이 시작하는 자리. 놀다가 멈출 때만 밝은 데서 어두워진다.
fn dusk(from: Page, to: Page, titled: bool, left: f32, width: f32) -> Veil {
    let own = |page| if page == Settings { 560. } else { 330. };
    match from {
        Play => veil(to, titled, left, own(to), width).gone(),
        _ => veil(from, titled, left, own(from), width),
    }
}
impl Default for Menu {
    fn default() -> Self {
        Self {
            age: 0.,
            fresh: true,
            clock: 0.,
            rail: Vec2::ZERO,
            speed: Vec2::ZERO,
            press: None,
            bite: None,
            tapped: None,
            fall: None,
            clear: 0.,
            shut: 0.,
            was: Veil::default(),
            calm: false,
            inset: [0.; 2],
            mouse: None,
            notes: vec![],
            rolls: Default::default(),
            drag: None,
        }
    }
}
/// 기기가 알려 주는 것: 움직임 줄이기, 왼쪽과 오른쪽에서 가려지는 몫(화면 너비에 대한 비율).
fn surroundings() -> [f32; 3] {
    #[cfg(target_arch = "wasm32")]
    {
        extern "C" {
            fn surroundings(k: u32) -> f32;
        }
        [0, 1, 2].map(|k| unsafe { surroundings(k) })
    }
    #[cfg(target_os = "android")]
    {
        let [left, _, right, _] = macroquad::miniquad::native::android::safe_insets();
        [0., left as f32, right as f32].map(|v| v / screen_width())
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    [0.; 3]
}
fn ease(k: f32) -> f32 {
    1. - (1. - k.clamp(0., 1.)).powi(3)
}
fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::from_vec(a.to_vec().lerp(b.to_vec(), k.clamp(0., 1.)))
}
fn thin(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}
/// 네 귀의 색이 이어지는 네모. 좁은 띠를 여럿 겹치면 세로줄이 보인다.
fn quad(r: Rect, [a, b, c, d]: [Color; 4]) {
    let v = |x, y, c| Vertex::new(x, y, 0., 0., 0., c);
    draw_mesh(&Mesh {
        vertices: vec![
            v(r.x, r.y, a),
            v(r.right(), r.y, b),
            v(r.right(), r.bottom(), c),
            v(r.x, r.bottom(), d),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}
fn across(r: Rect, a: Color, b: Color) {
    quad(r, [a, b, b, a]);
}
/// 위아래에서 `n`번째 칸으로. 같은 높이의 칸은 좌우로 오간다. 끝에서는 돈다.
fn step(rows: &[Rect], i: usize, dx: i32, dy: i32) -> usize {
    if rows.is_empty() {
        return 0;
    }
    let here = rows[i.min(rows.len() - 1)];
    let level = |r: &Rect| (r.center().y - here.center().y).abs() < 4.;
    if dx != 0 {
        let mut same: Vec<usize> = (0..rows.len()).filter(|&j| level(&rows[j])).collect();
        same.sort_by(|&a, &b| rows[a].x.total_cmp(&rows[b].x));
        let at = same.iter().position(|&j| j == i).unwrap_or(0) as i32;
        return same[(at + dx).rem_euclid(same.len() as i32) as usize];
    }
    let ahead = |r: &Rect| (r.center().y - here.center().y) * dy as f32;
    let far = |r: &Rect| (r.x - here.x).abs();
    // 가는 쪽에서 가장 가까운 줄. 없으면 반대쪽 끝에서 다시 시작한다.
    let next = (0..rows.len())
        .filter(|&j| ahead(&rows[j]) > 4.)
        .map(|j| ahead(&rows[j]))
        .min_by(f32::total_cmp)
        .or_else(|| {
            (0..rows.len())
                .filter(|&j| !level(&rows[j]))
                .map(|j| ahead(&rows[j]))
                .min_by(f32::total_cmp)
        });
    let Some(next) = next else { return i };
    (0..rows.len())
        .filter(|&j| (ahead(&rows[j]) - next).abs() < 4.)
        .min_by(|&a, &b| far(&rows[a]).total_cmp(&far(&rows[b])))
        .unwrap_or(i)
}
/// 앞 화면을 두 번 친 것의 둘째인가. 화면이 바뀐 직후 같은 자리를 또 누르면 새 화면을 보고 누른 것이 아니다.
fn doubled(tapped: Option<(Page, Vec2, f32)>, page: Page, p: Vec2) -> bool {
    tapped.is_some_and(|(from, at, t)| from != page && t < 0.3 && at.distance(p) < 60.)
}
/// 칸이 바뀐 뒤 같은 일을 하는 칸이 어디로 갔는가.
fn follow(old: &[Item], new: &[Item], i: usize) -> Option<usize> {
    let go = old.get(i)?.0;
    new.iter().position(|item| item.0 == go)
}
/// 칸이 하는 일. 번호로 가리면 칸을 빼거나 옮길 때 엉뚱한 것이 열린다.
#[derive(Copy, Clone, PartialEq, Debug)]
pub(super) enum Go {
    /// 탐험을 열거나 하던 곳으로 돌아간다.
    On,
    To(Page),
    Back,
    /// 도시 지도를 지금 자리 둘레로 키우거나 도로 줄인다.
    Near,
    Leaf(i32),
    Replay(super::journal::Record),
    Sound,
    Tips,
    /// 첫 거리의 안내를 모두 아는 것으로 친다.
    Skip,
    Side,
    Size,
    /// 글을 늘려 보는 가짜 언어.
    #[cfg(feature = "dev")]
    Longer,
    Arm(crate::combat::Weapon),
    /// 지금의 탐험이나 연습을 처음부터 다시.
    Wipe,
    #[cfg(feature = "dev")]
    Scene(usize),
    #[cfg(feature = "dev")]
    Train,
}
/// 칸 하나: 하는 일, 이름, 맨 아래에 떼어 놓는지.
pub(super) type Item = (Go, Say, bool);
/// 화면마다의 칸. 자주 쓰는 것이 위에 온다. 빼거나 옮길 때 여기만 고친다.
pub(super) fn items(page: Page, saved: bool, touch: bool, t: &Words) -> Vec<Item> {
    use crate::combat::Weapon::*;
    use Go::*;
    let mut all = match page {
        Title if saved => vec![
            (On, t.resume, false),
            (To(Settings), t.settings, false),
            (To(Confirm), t.afresh, true),
        ],
        Title => vec![(On, t.start, false), (To(Settings), t.settings, false)],
        Pause => vec![
            (On, t.go_on, false),
            (To(Map), t.map, false),
            (To(Armory), t.armory, false),
            (To(Guide), t.guide, false),
            (To(Settings), t.settings, false),
            (To(Title), t.title, true),
        ],
        Armory => vec![
            (Arm(Sword), t.weapons[0], false),
            (Arm(Spear), t.weapons[1], false),
            (Arm(Hammer), t.weapons[2], false),
        ],
        Settings => vec![(Sound, t.sound, false), (Tips, t.tips, false)],
        Confirm => vec![(Back, t.cancel, false), (Wipe, t.wipe, false)],
        End => vec![(To(Confirm), t.again, false), (To(Title), t.title, false)],
        Lab | Map | Guide | Play => vec![],
    };
    // 터치 버튼이 화면에 있을 때만 뜻이 있다.
    if page == Settings && touch {
        all.push((Side, t.side, false));
        all.push((Size, t.size, false));
    }
    #[cfg(feature = "dev")]
    {
        if matches!(page, Title | Pause) {
            all.push((To(Lab), t.lab, true));
        }
        if page == Settings {
            all.push((Longer, t.longer, false));
        }
        if page == Lab {
            all.extend(
                t.scenes
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| (Scene(i), s, false)),
            );
            all.push((Train, t.train, false));
        }
    }
    if matches!(page, Armory | Settings | Lab | Map | Guide) {
        all.push((Back, t.back, false));
    }
    all
}
/// 배우는 동안의 멈춘 화면에는 안내를 마치는 칸이 첫 화면 곁에 선다.
pub(super) fn skippable(all: &mut Vec<Item>, t: &Words) {
    let i = all.iter().take_while(|i| i.0 != Go::To(Title)).count();
    all.insert(i + 1, (Go::Skip, t.skip, true));
}
/// 휠이 한 장에 굴리는 칸. 트랙패드는 조금씩 여러 번 보내므로 온 만큼만 굴린다.
/// 휠 한 칸이 웹과 다른 창에서는 100쯤의 점이고, 리눅스의 창에서는 1이다(`notched`).
fn rolled(turn: f32, notched: bool) -> f32 {
    const MOST: f32 = 48.;
    let turn = if notched { turn * MOST } else { turn };
    -turn.clamp(-MOST, MOST)
}
impl Panel {
    pub(super) fn items(&self) -> Vec<Item> {
        let t = self.words();
        let mut all = items(self.page, self.resume.is_some(), self.touch, t);
        if self.page == Pause {
            all.retain(|i| match i.0 {
                Go::To(Armory) => self.chapter >= crate::station::Chapter::Echo,
                Go::To(Guide) => self.chapter.permits(4),
                _ => true,
            });
        }
        if self.page == Map && self.town.here {
            if self.news.book.page.is_some() {
                let mut pages = vec![(Go::Leaf(0), t.city_map, false)];
                if self.news.book.len() > 1 {
                    pages.extend([
                        (Go::Leaf(-1), t.leaf[0], false),
                        (Go::Leaf(1), t.leaf[1], false),
                    ]);
                }
                for record in self.news.book.records() {
                    use super::journal::Record::*;
                    let name = match record {
                        Report => t.replay_report,
                        Ledger => t.inspect[0],
                        Fold => t.inspect[1],
                    };
                    pages.push((Go::Replay(record), name, false));
                }
                return pages;
            }
            let name = if self.town.near {
                t.zoom_out
            } else {
                t.zoom_in
            };
            // 돌아가기가 먼저 골라져 있어야 확인을 눌러 닫힌다.
            all.push((Go::Near, name, false));
            if self.news.book.len() > 0 {
                all.push((Go::Leaf(0), t.notebook, false));
            }
        }
        if self.page == Pause && self.teaching && !self.hide_tips {
            skippable(&mut all, t);
        }
        all
    }
    /// 고른 칸이 하는 일.
    fn go(&self, i: usize) -> Option<Go> {
        self.items().get(i).map(|item| item.0)
    }
    /// 손에 쥔 것을 바꾼다. 칸이 늘거나 줄면 고르던 칸을 따라가고 참을 돌려준다.
    /// 그때의 누름은 옛 화면을 보고 누른 것이라 부르는 쪽이 버린다.
    pub(super) fn hands(&mut self, touch: bool, pad: bool) -> bool {
        let old = self.items();
        if touch != self.touch {
            self.menu.mouse = None;
        }
        (self.touch, self.pad) = (touch, pad);
        let new = self.items();
        if old == new {
            return false;
        }
        self.focus = follow(&old, &new, self.focus).unwrap_or(0);
        self.menu.press = None;
        self.menu.bite = self
            .menu
            .bite
            .and_then(|(i, t)| Some((follow(&old, &new, i)?, t)));
        true
    }
    /// 메뉴가 시작하는 왼쪽 끝. 노치를 비킨다.
    pub(super) fn left(&self) -> f32 {
        (self.menu.inset[0] + 26.).max(54.)
    }
    pub(super) fn right(&self) -> f32 {
        self.width - (self.menu.inset[1] + 26.).max(54.)
    }
    /// 오른쪽에서 노치가 가리는 너비.
    pub(super) fn notch(&self) -> f32 {
        self.menu.inset[1]
    }
    /// 누를 수 있는 자리. 그림과 판정이 같은 네모를 쓴다.
    pub(super) fn rows(&self) -> Vec<Rect> {
        self.board().rows(self.menu.rolls)
    }
    /// 칸의 이름과, 화면에 대한 비율로 적은 자리. 브라우저 시험만 읽는다.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn shown(&self) -> Vec<(Say, Rect)> {
        let tall = self.width * screen_height() / screen_width().max(1.);
        let top = (540. - tall) * 0.5;
        let part = |r: Rect| {
            let (x, y) = (r.x / self.width, (r.y - top) / tall);
            Rect::new(x, y, r.w / self.width, r.h / tall)
        };
        let names = self.items().into_iter().map(|i| i.1);
        names.zip(self.rows().into_iter().map(part)).collect()
    }
    /// 첫 화면의 장면 위에 떠 있는가. 거기서 연 설정과 무기도 그렇다.
    pub fn at_title(&self) -> bool {
        match self.page {
            Title => true,
            Settings | Lab | Confirm => self.parent == Title,
            _ => false,
        }
    }
    pub(super) fn quit_press(&mut self) {
        self.menu.press = None;
        self.menu.drag = None;
    }
    pub(super) fn opened(&mut self, from: Page) {
        let titled = self.parent == Title;
        let was = dusk(from, self.page, titled, self.left(), self.width);
        let m = &mut self.menu;
        m.was = was;
        m.age = 0.;
        m.press = None;
        m.bite = None;
        m.drag = None;
        m.rolls = Default::default();
        m.shut = if self.page == Play && from == Pause {
            SHUT
        } else {
            0.
        };
        if self.page == Title && !matches!(from, Settings | Lab | Confirm | Title) {
            self.scene.reset();
        }
        if self.page == Pause && from == Play {
            m.notes.push(Note::Halt);
        }
        self.reveal();
        // 갈고리는 새 화면의 칸에서 시작한다. 앞 화면의 자리에서 날아오지 않는다.
        self.menu.rail = self.mark();
        self.menu.speed = Vec2::ZERO;
    }
    fn mark(&self) -> Vec2 {
        self.rows()
            .get(self.focus)
            .map_or(Vec2::ZERO, |r| vec2(r.x, r.center().y))
    }
    /// 고른 칸을 문다. 값만 바꾸는 칸은 그 자리에서 바뀐다.
    pub(super) fn choose(&mut self, i: usize, ui: &mut Ui) {
        self.finish(ui);
        self.focus = i;
        let note = match self.go(i) {
            None => return,
            Some(
                Go::Replay(_)
                | Go::Leaf(_)
                | Go::Near
                | Go::Sound
                | Go::Tips
                | Go::Side
                | Go::Size
                | Go::Arm(_),
            ) => Note::Turn,
            #[cfg(feature = "dev")]
            Some(Go::Longer) => Note::Turn,
            Some(Go::Back) => Note::Back,
            Some(Go::On) if self.page == Pause => Note::Back,
            Some(_) => Note::Pick,
        };
        self.menu.notes.push(note);
        if note == Note::Turn {
            self.activate(i, ui);
        } else {
            self.menu.bite = Some((i, BITE));
        }
    }
    /// 물고 있던 것을 기다리지 않고 넘긴다. 빠르게 연달아 눌러도 앞의 누름이 사라지지 않는다.
    fn finish(&mut self, ui: &mut Ui) {
        if let Some((i, _)) = self.menu.bite.take() {
            self.activate(i, ui);
        }
    }
    /// 탐험을 연다. 첫 화면에서는 떨어지고 나서 열린다.
    pub(super) fn embark(&mut self, how: Begin, ui: &mut Ui) {
        if self.at_title() {
            self.page = Title;
            self.menu.press = None;
            self.menu.fall = Some((how, 0.));
            if !self.menu.calm {
                self.menu.notes.push(Note::Fall);
            }
        } else {
            self.land(how, ui);
        }
    }
    fn land(&mut self, how: Begin, ui: &mut Ui) {
        ui.begin = Some(how);
        self.menu.fall = None;
        self.open(Play);
        self.menu.clear = CLEAR;
        self.menu.fresh = false;
    }
    /// 연습은 떨어지지 않고 안개만 걷고 연다.
    #[cfg(feature = "dev")]
    pub(super) fn train(&mut self) {
        self.open(Play);
        self.menu.clear = CLEAR;
    }
    /// 떨어지는 중이면 새 누름은 모두 건너뛰기다.
    pub(super) fn skip(&mut self, _ui: &mut Ui) -> bool {
        match self.menu.fall {
            Some((how, t)) => {
                if t > 0.05 {
                    self.menu.fall = Some((how, t.max(self.span() * 0.94)));
                }
                true
            }
            None => false,
        }
    }
    pub(super) fn falling(&self) -> bool {
        self.menu.fall.is_some()
    }
    /// 손가락과 마우스. 누르면 걸 준비를 하고, 같은 칸 위에서 떼야 고른다.
    pub(super) fn touch_menu(&mut self, kind: u32, id: u64, p: Vec2, ui: &mut Ui) {
        let hit = self.hit(p);
        match kind {
            1 if self.skip(ui) => {}
            1 => {
                self.menu.drag = self.well_at(p).map(|w| (id, w, p, 0.));
                if let Some(i) = hit {
                    self.finish(ui);
                    // 시작을 두 번 쳤다면 이미 떨어지고 있다. 처음으로 되감지 않는다.
                    if self.falling() || doubled(self.menu.tapped, self.page, p) {
                        return;
                    }
                    // 앞의 누름이 화면을 바꿨다면 이 손가락은 옛 화면의 칸을 누른 것이다.
                    if self.hit(p) == Some(i) {
                        self.focus = i;
                        self.menu.press = Some((id, i, true));
                    }
                }
            }
            2 => {
                if let Some((k, well, last, far)) = self.menu.drag.filter(|d| d.0 == id) {
                    let by = last.y - p.y;
                    let far = if far > SLOP {
                        far
                    } else {
                        (far + by).abs().max(far)
                    };
                    if far > SLOP {
                        self.menu.press = None;
                        self.roll(well, by);
                        self.menu.drag = Some((k, well, p, far));
                    }
                }
                if let Some((k, i, on)) = &mut self.menu.press {
                    if *k == id {
                        *on = hit == Some(*i);
                    }
                }
            }
            _ => {
                self.menu.drag = self.menu.drag.filter(|d| d.0 != id);
                if let Some((k, i, _)) = self.menu.press {
                    if k == id {
                        self.menu.press = None;
                        if kind == 3 && hit == Some(i) {
                            self.menu.tapped = Some((self.page, p, 0.));
                            self.choose(i, ui);
                        }
                    }
                }
            }
        }
    }
    /// 마우스가 움직이면 그 밑의 칸을 고른다.
    pub(super) fn hover(&mut self, p: Vec2) {
        let moved = self.menu.mouse.is_some_and(|q| p.distance(q) > 1.);
        self.menu.mouse = Some(p);
        if moved && self.menu.press.is_none() && self.menu.bite.is_none() && !self.falling() {
            if let Some(i) = self.hit(p) {
                self.point(i);
            }
        }
    }
    pub(super) fn holds(&self, id: u64) -> bool {
        let m = &self.menu;
        m.press.is_some_and(|p| p.0 == id) || m.drag.is_some_and(|d| d.0 == id)
    }
    fn point(&mut self, i: usize) {
        if i != self.focus {
            self.focus = i;
            // 다른 무기의 쓰임은 처음부터 보인다.
            self.menu.rolls[Well::Side as usize] = Scroll::default();
            self.menu.notes.push(Note::Move);
        }
    }
    pub(super) fn steer(&mut self, dx: i32, dy: i32) {
        let rows = self.rows();
        let next = step(&rows, self.focus, dx, dy);
        let gone = |i: usize| (rows[i].center().y - rows[self.focus].center().y) * dy as f32;
        // 끝의 칸에서 반대쪽으로 돌기 전에, 그 너머에 남은 글을 먼저 보인다.
        if dy != 0 && !rows.is_empty() && (next == self.focus || gone(next) < 0.) {
            let more = |p: &Pane<Part>| p.more(self.menu.rolls[0])[usize::from(dy > 0)];
            if self.board().well(Well::Body).is_some_and(more) {
                self.roll(Well::Body, dy as f32 * 90.);
                return;
            }
        }
        self.point(next);
        self.reveal();
    }
    /// 뒤로 가는 소리. 첫 화면처럼 갈 곳이 없으면 내지 않는다.
    pub(super) fn leave(&mut self, to: Page) {
        if to != self.page {
            if self.page != Play {
                self.menu.notes.push(Note::Back);
            }
            self.open(to);
        }
    }
    /// 움직임을 한 장만큼 앞으로. 입력을 읽은 뒤에 부른다.
    pub(super) fn animate(&mut self, dt: f32, ui: &mut Ui) {
        let [calm, a, b] = surroundings();
        let m = &mut self.menu;
        m.calm = calm > 0.;
        m.inset = [a * self.width, b * self.width];
        let dt = dt.min(0.05);
        m.age += dt;
        m.clock += dt;
        m.clear = (m.clear - dt).max(0.);
        m.shut = (m.shut - dt).max(0.);
        if let Some((_, _, t)) = &mut m.tapped {
            *t += dt;
        }
        if let Some((_, left)) = &mut m.bite {
            *left -= dt;
            if *left <= 0. {
                self.finish(ui);
            }
        }
        if let Some((how, t)) = &mut self.menu.fall {
            *t += dt;
            let (how, t) = (*how, *t);
            if t >= self.span() {
                self.land(how, ui);
            }
        }
        // 창의 크기나 글이 바뀌어도 굴린 자리는 끝을 넘지 않는다.
        for well in [Well::Body, Well::Side] {
            self.roll(well, 0.);
        }
        let goal = self.mark();
        let m = &mut self.menu;
        if m.calm || m.rail == Vec2::ZERO {
            m.rail = goal;
        }
        // 쇠고리가 줄을 타고 내려가 살짝 지나쳤다가 선다.
        for _ in 0..4 {
            let h = dt / 4.;
            m.speed += ((goal - m.rail) * 1500. - m.speed * 52.) * h;
            m.rail += m.speed * h;
        }
    }
    fn span(&self) -> f32 {
        if self.menu.calm {
            0.25
        } else {
            super::title::FALL
        }
    }
    /// 첫 화면의 매달린 길잡이를 움직인다. 그리는 몸은 탐험과 하나를 나눠 쓴다.
    pub fn idle(&mut self, hook: &mut Hook, dt: f32) {
        if self.at_title() {
            // 줄을 놓은 뒤 안개 안에서만 카메라를 바꾼다.
            let fall = self.menu.fall.filter(|_| !self.menu.calm).map(|f| f.1);
            self.scene.advance(hook, dt, fall, self.menu.calm);
        }
        let notes = std::mem::take(&mut self.menu.notes);
        if !self.quiet {
            // 한 장에 겹치면 뒤의 것이 결과다. 옮겨 가며 고르면 고른 소리만 낸다.
            if let Some(&n) = notes.last() {
                self.chime.play(n);
            }
        }
    }
    /// 들어선 직후 화면이 위에서 내려앉는 만큼.
    pub fn arrival(&self) -> f32 {
        if self.menu.calm {
            0.
        } else {
            (self.menu.clear / CLEAR).powi(3) * 120.
        }
    }
    pub(super) fn backdrop(&self, show: &Show) {
        let fall = match self.menu.fall {
            Some((_, t)) if !self.menu.calm => (t / self.span()).min(1.),
            _ => 0.,
        };
        self.scene.draw(self, show, fall);
        if let Some((_, t)) = self.menu.fall.filter(|_| self.menu.calm) {
            self.scene.clear(self.width, t / self.span());
        }
    }

    // ---- 자리 ----

    /// 글을 놓는 데 드는 두 가지: 글자의 너비와, 화면의 말로 바꾸는 법.
    pub(super) fn loom(&self) -> Loom<'_> {
        Loom {
            ruler: &self.letters,
            words: self.words(),
            #[cfg(test)]
            said: None,
        }
    }
    pub(super) fn facts(&self) -> Facts {
        Facts {
            words: self.words(),
            page: self.page,
            items: self.items(),
            focus: self.focus,
            width: self.width,
            left: self.left(),
            right: self.right(),
            grain: self.letters.grain(),
            touch: self.touch,
            pad: self.pad,
            practice: self.practice,
            titled: self.parent == Title,
            resume: self.resume.map(|r| place_name(r, self.words())),
            weapon: self.weapon,
            aside: self.whisper(),
            town: self.town.size(),
            keys: (0..self.keys())
                .map(|i| {
                    let (p, r) = self.key(i);
                    (p, r, self.action(i))
                })
                .collect(),
            build: if cfg!(feature = "dev") {
                "0.2.1   DEV"
            } else {
                "0.2.1"
            },
            news: self.news.clone(),
        }
    }
    /// 지금 화면의 자리. 그림과 누름과 고르기가 모두 이것을 쓴다. 놓을 것이 바뀔 때만 다시 놓는다.
    pub(super) fn board(&self) -> Rc<Board> {
        let facts = self.facts();
        if let Some((old, board)) = &*self.kept.borrow() {
            if *old == facts {
                return board.clone();
            }
        }
        let board = Rc::new(board::compose(&facts, &self.loom()));
        *self.kept.borrow_mut() = Some((facts, board.clone()));
        board
    }
    /// 굴러가는 창에서 온전히 보이지 않는 칸은 누를 수 없다.
    fn hit(&self, p: Vec2) -> Option<usize> {
        let board = self.board();
        let rows = board.rows(self.menu.rolls);
        rows.iter().enumerate().position(|(i, r)| {
            let seen = |(pane, _): (&Pane<Part>, Rect)| pane.window().contains(p);
            r.contains(p) && board.inner(i).is_none_or(seen)
        })
    }
    /// 고른 칸이 보이게 굴린다.
    fn reveal(&mut self) {
        let board = self.board();
        if let Some((pane, r)) = board.inner(self.focus) {
            pane.show(&mut self.menu.rolls[Well::Body as usize], r);
        }
    }
    fn roll(&mut self, well: Well, by: f32) {
        if let Some(pane) = self.board().well(well) {
            pane.roll(&mut self.menu.rolls[well as usize], by);
        }
    }
    /// `p`에 있는 굴러가는 창.
    fn well_at(&self, p: Vec2) -> Option<Well> {
        let board = self.board();
        let mut wells = [Well::Side, Well::Body].into_iter();
        wells.find(|&w| board.well(w).is_some_and(|pane| pane.window().contains(p)))
    }
    /// 마우스의 휠.
    pub(super) fn wheel(&mut self, p: Vec2, turn: f32) {
        if turn != 0. {
            if let Some(well) = self.well_at(p) {
                self.roll(well, rolled(turn, cfg!(target_os = "linux")));
            }
        }
    }
    /// 고를 칸이 없는 창은 방향을 누르고 있는 동안 굴러간다. 옆에 선 창은 좌우로.
    pub(super) fn glide(&mut self, v: Vec2, dt: f32) {
        const PACE: f32 = 340.;
        let board = self.board();
        let still = board.inner(0).is_none();
        if still && board.well(Well::Body).is_some() {
            self.roll(Well::Body, v.y * PACE * dt);
        }
        // 지도의 풀이 옆에는 고를 칸이 하나뿐이라 위아래가 비어 있다.
        let push = if self.page == Map { v.y } else { v.x };
        self.roll(Well::Side, push * PACE * dt);
    }

    // ---- 그리기 ----

    /// 화면 양쪽에서 노치가 가리는 만큼.
    pub(super) fn inset(&self) -> [f32; 2] {
        self.menu.inset
    }
    /// 지금 메뉴의 글과 칸이 차지한 곳. 그 위에 얹는 알림이 비켜 간다.
    pub(super) fn taken(&self) -> Vec<Rect> {
        let mut all = self.board().taken(self.menu.rolls);
        if self.page == Title {
            all.push(super::title::place(self.left()));
        }
        all
    }
    /// 게임 위에 얹힌 것들. 탐험 중에는 막 닫힌 메뉴의 뒷모습만 그린다.
    pub(super) fn after(&self) {
        if self.report.open {
            self.draw_report();
            return;
        }
        if self.menu.clear > 0. {
            self.scene.clear(self.width, self.menu.clear / CLEAR);
        }
        if self.menu.shut > 0. {
            let v = self.veil(Pause, 330.);
            self.dim(v.gone().mix(v, self.menu.shut / SHUT));
        }
    }
    fn veil(&self, page: Page, column: f32) -> Veil {
        veil(page, self.parent == Title, self.left(), column, self.width)
    }
    fn dim(&self, v: Veil) {
        let (a, b) = (thin(NIGHT, v.near), thin(NIGHT, v.far));
        let end = self.width + 20.;
        across(Rect::new(-20., -400., v.from + 20., 1400.), a, a);
        across(Rect::new(v.from, -400., v.to - v.from, 1400.), a, b);
        across(Rect::new(v.to, -400., (end - v.to).max(0.), 1400.), b, b);
    }
    pub(super) fn menu(&self, w: &World) {
        let m = &self.menu;
        let k = if m.calm { 1. } else { ease(m.age / OPEN) };
        let board = self.board();
        if self.page == Title {
            self.front(&board, k);
            return;
        }
        self.dim(m.was.mix(self.veil(self.page, board.column), k));
        if self.page == Map && w.route.room.open() {
            self.town(w, &board, k);
        }
        if let Some(s) = &board.sketch {
            self.sketch(s, k);
        }
        self.paint(&board, k, (1. - k) * -26.);
    }
    /// 첫 화면. 제목은 로딩 화면에서부터 그 자리에 있던 것이라 처음에는 움직이지 않는다.
    fn front(&self, board: &Board, k: f32) {
        let m = &self.menu;
        let gone = m.fall.map_or(0., |f| ease(f.1 / 0.22));
        let left = self.left();
        let shade = thin(NIGHT, 0.84 * (1. - gone));
        // 칸이 넓어진 만큼 어둠도 넓어진다.
        let edge = left + 240. + (board.column - 330.);
        across(
            Rect::new(-20., -400., edge + 20., 1400.),
            shade,
            thin(shade, 0.72),
        );
        across(
            Rect::new(edge, -400., 420., 1400.),
            thin(shade, 0.72),
            thin(shade, 0.),
        );
        let k = if m.fresh { 1. } else { k };
        let up = if m.calm { 0. } else { gone };
        self.scene
            .name(left, up * 70. + (1. - k) * 14., (1. - gone) * k);
        self.paint(board, 1. - gone, -up * 40.);
    }
    /// 고른 칸을 설명하는 한 줄. 손가락은 고르기 전에 멈추지 않으므로 터치에서는 늘 보인다.
    fn whisper(&self) -> Say {
        let t = self.words();
        if self.page == Pause {
            return match self.resume {
                _ if !self.touch && self.go(self.focus) != Some(Go::To(Title)) => "",
                _ if self.practice => t.lab_apart,
                Some(_) => t.saved,
                None => t.autosave,
            };
        }
        if self.page != Title {
            return "";
        }
        match self.go(self.focus) {
            Some(Go::On) if self.resume.is_some() => t.resumes,
            Some(Go::On) if self.hide_tips => t.tips_off,
            Some(Go::On) => t.autosave,
            Some(Go::To(Settings)) => t.settings_kept,
            Some(Go::To(Confirm)) => t.erases,
            _ => t.lab_apart,
        }
    }
    /// 나란한 단추들은 줄에 매달지 않고 네모로 놓는다.
    fn plated(&self) -> bool {
        matches!(self.page, Lab | Confirm | End)
    }
    /// 칸 하나가 지금 어떤 모습인가. `k`는 화면 전체가 나타난 만큼이다.
    fn mood(&self, i: usize, items: &[Item], k: f32, slide: f32) -> Mood {
        let m = &self.menu;
        // 켜고 처음에는 위에서부터 하나씩 걸린다.
        let late = if m.fresh && self.page == Title {
            0.25 + i as f32 * 0.07
        } else {
            i as f32 * 0.018
        };
        let own = if m.calm {
            1.
        } else {
            ease((m.age - late) / 0.22)
        };
        let sunk = m.press.is_some_and(|(_, j, on)| j == i && on);
        let bit = m.bite.is_some_and(|(j, _)| j == i);
        let go = items[i].0;
        Mood {
            on: i == self.focus,
            heat: if bit {
                1.
            } else if sunk {
                0.8
            } else {
                0.
            },
            danger: matches!(go, Go::Wipe) || (self.page, go) == (Title, Go::To(Confirm)),
            first: i == 0 && matches!(self.page, Title | Pause),
            // 맨 아래 옆으로 나란한 드문 칸.
            foot: items[i].2,
            a: k * own,
            by: vec2(slide + (own - 1.) * 18., 0.),
        }
    }
    /// 놓인 것을 모두 그린다.
    fn paint(&self, board: &Board, k: f32, slide: f32) {
        let items = self.items();
        let moods: Vec<Mood> = (0..items.len())
            .map(|i| self.mood(i, &items, k, slide))
            .collect();
        let rows = board.rows(self.menu.rolls);
        if let Some(r) = board.rule {
            let r = r.offset(vec2(slide, 0.));
            across(r, thin(BRASS, 0.8 * k), thin(BRASS, 0.));
            diamond(r.x, r.y + 0.8, 4., thin(BRASS, k));
        }
        for (well, pane) in board.panes() {
            let roll = well.map_or(Scroll::default(), |w| self.menu.rolls[w as usize]);
            let rolls = pane.rolls();
            if rolls {
                // 옆으로 나온 마름모는 자르지 않는다.
                let r = pane.window();
                self.clip(Some(Rect::new(r.x - 30., r.y, r.w + 60., r.h)));
            }
            let hung = pane.within().iter().any(|s| matches!(s.1, Part::Row(_)));
            if hung && !self.plated() {
                self.rope(pane, &rows, k, slide);
            }
            let spots: Vec<_> = pane.spots(roll).collect();
            if spots.iter().any(|s| matches!(s.1, Part::Place(_))) {
                self.links(&spots, k);
            }
            for &(r, part) in &spots {
                self.spot(r, *part, &moods, k);
            }
            for (l, part) in pane.lines(roll) {
                self.line(l, *part, &moods, k, slide);
            }
            if hung && !self.plated() && k > 0.3 {
                let m = &self.menu;
                self.claw(vec2(m.rail.x + 8. + slide, m.rail.y), k);
            }
            flag(pane.spilled, pane.window());
            if rolls {
                self.clip(None);
                self.further(pane, pane.more(roll), well == Some(Well::Side), k);
            }
        }
    }
    /// 칸들이 매달린 줄.
    fn rope(&self, pane: &Pane<Part>, rows: &[Rect], k: f32, slide: f32) {
        let x = self.left() + 8. + slide;
        let ours = pane.within().iter().filter_map(|s| match s.1 {
            Part::Row(i) => Some(rows[i]),
            _ => None,
        });
        let (mut top, mut foot) = (f32::MAX, 0_f32);
        for r in ours {
            (top, foot) = (top.min(r.y - 6.), foot.max(r.bottom()));
        }
        for (w, c) in [(5., thin(NIGHT, 0.8 * k)), (2., thin(BRASS, 0.62 * k))] {
            line(vec2(x, top), vec2(x, top + (foot - top) * k), w, c);
        }
        diamond(x, top, 5., thin(BRASS, k));
    }
    /// 위나 아래에 더 있다는 꺾쇠. 옆의 창은 글쇠로는 좌우로 굴리므로 그쪽을 가리키는 꺾쇠를 곁에 둔다.
    fn further(&self, pane: &Pane<Part>, more: [bool; 2], side: bool, k: f32) {
        let r = pane.window();
        let x = if side { r.center().x } else { self.width * 0.5 };
        let beat = if self.menu.calm {
            0.
        } else {
            (self.menu.clock * 3.).sin() * 2.5
        };
        let across = side && !self.touch && self.page != Map;
        for (on, y, d) in [
            (more[0], r.y - 10., -1.),
            (more[1], r.bottom() + board::HEM, 1.),
        ] {
            if !on {
                continue;
            }
            let p = vec2(x, y + beat * d);
            for (w, c) in [(9., thin(NIGHT, k)), (4., thin(BRASS, k))] {
                for s in [-1., 1.] {
                    line(p + vec2(s * 16., -8. * d), p, w, c);
                    if across {
                        // 위로는 왼쪽, 아래로는 오른쪽.
                        let q = p + vec2(d * 40., -4. * d);
                        line(q + vec2(-d * 8., s * 8.), q, w, c);
                    }
                }
            }
        }
    }
    /// 글의 색과 자리.
    fn line(&self, l: Line, part: Part, moods: &[Mood], k: f32, slide: f32) {
        // 고른 칸의 이름은 갈고리에 밀려 조금 나간다. 그 자리는 칸이 비워 두었다.
        let push = |m: &Mood| {
            let out = if m.on { 10. } else { 0. };
            m.by + vec2(out + m.heat * 4., m.heat * 1.5)
        };
        let seen = |j: usize| self.news.skills & (1 << (j + 1)) != 0;
        let (by, c, shade) = match part {
            Part::Name(i) if self.plated() => {
                let m = &moods[i];
                let ink = match (m.on, m.danger) {
                    (true, _) => CREAM,
                    (_, true) => EMBER,
                    _ => PALE,
                };
                (m.by + vec2(0., m.heat * 2.), thin(ink, m.a), true)
            }
            Part::Name(i) => {
                let m = &moods[i];
                let ink = match (m.on, m.danger) {
                    (true, _) => mix(CREAM, WHITE, m.heat),
                    (_, true) => EMBER,
                    _ if m.first => WHITE,
                    _ => PALE,
                };
                (push(m), thin(ink, m.a), true)
            }
            Part::Beside(i) => {
                let m = &moods[i];
                let by = if self.page == Title { push(m) } else { m.by };
                (by, thin(BRASS, m.a), true)
            }
            // 밝은 바탕 위의 글에는 그림자를 두지 않는다.
            Part::Chosen(i, j) if self.chosen(i) == j => {
                (moods[i].by, thin(NIGHT, moods[i].a), false)
            }
            Part::Chosen(i, _) => (moods[i].by, thin(PALE, moods[i].a), true),
            Part::Head => (vec2(slide, 0.), thin(CREAM, k), true),
            Part::Aside => (Vec2::ZERO, thin(PALE, 0.86 * k), true),
            Part::SkillName(j) => {
                let c = if seen(j) { ICE } else { GRAY };
                (Vec2::ZERO, thin(c, k), true)
            }
            Part::PlaceName(i) => {
                let c = if self.news.seen[i] { WHITE } else { LIGHTGRAY };
                (Vec2::ZERO, thin(c, k), true)
            }
            Part::Button(act) => {
                let c = if self.lit(act) { BRASS } else { PALE };
                (Vec2::ZERO, thin(c, k), true)
            }
            Part::Say(tone) => (Vec2::ZERO, thin(tint(tone), k), true),
            _ => (Vec2::ZERO, thin(WHITE, k), true),
        };
        self.letters.write(&l.moved(by), c, shade);
    }
    /// 두 값 가운데 몇째가 골라져 있는가.
    fn chosen(&self, i: usize) -> usize {
        usize::from(match self.go(i) {
            Some(Go::Side) => self.swapped,
            Some(Go::Size) => self.large,
            #[cfg(feature = "dev")]
            Some(Go::Longer) => self.longer,
            Some(Go::Sound) => !self.quiet,
            _ => !self.hide_tips,
        })
    }
    /// 그림과 바탕.
    fn spot(&self, r: Rect, part: Part, moods: &[Mood], k: f32) {
        let p = r.center();
        match part {
            Part::Row(i) if self.plated() => self.plate(r.offset(moods[i].by), &moods[i]),
            Part::Row(i) => self.rung(r.offset(moods[i].by), &moods[i]),
            Part::Worn(i) => diamond(p.x + moods[i].by.x, p.y, 7., thin(BRASS, moods[i].a)),
            Part::Choice(i, j) => {
                let r = r.offset(moods[i].by);
                self.toggle(r, j, self.chosen(i) == j, moods[i].a);
            }
            Part::Dot(tone, size) => diamond(p.x, p.y, size, thin(tint(tone), k)),
            Part::Rule(tone) => {
                let a = if tone == Tone::Pale { 0.4 } else { 0.8 };
                let c = tint(tone);
                across(r, thin(c, a * k), thin(c, 0.));
            }
            Part::Where => {
                let c = thin(NIGHT, 0.9 * k);
                across(Rect::new(r.x - 70., r.y, 70., r.h), thin(NIGHT, 0.), c);
                draw_rectangle(r.x, r.y, r.w, r.h, c);
            }
            Part::Key(act) => {
                draw_circle(p.x, p.y, 23., thin(NIGHT, 0.8 * k));
                draw_circle_lines(p.x, p.y, 23., 2., thin(BRASS, 0.8 * k));
                if act == usize::MAX {
                    for d in [-1., 1.] {
                        for h in [-6., 6.] {
                            let (a, b) = (vec2(d * 15., 0.), vec2(d * 8., h));
                            line(p + a, p + b, 3., thin(WHITE, k));
                        }
                    }
                    diamond(p.x, p.y, 4., thin(ICE, k));
                } else {
                    self.small(act, p, 0.62, thin(WHITE, k));
                }
            }
            Part::Chip(j) => {
                let done = self.news.skills & (1 << (j + 1)) != 0;
                let c = if done { ICE } else { GRAY };
                draw_rectangle(r.x, r.y, r.w, r.h, thin(NIGHT, 0.8 * k));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., thin(c, 0.45 * k));
            }
            Part::Skill(j) => {
                let done = self.news.skills & (1 << (j + 1)) != 0;
                let c = thin(if done { ICE } else { GRAY }, k);
                // 해 본 것은 색뿐 아니라 찬 마름모로도 알린다.
                draw_poly_lines(p.x, p.y, 4, 6., 0., 1.6, c);
                if done {
                    diamond(p.x, p.y, 4., c);
                }
            }
            Part::Place(i) => {
                let here = i == self.news.here;
                let col = match (here, self.news.seen[i]) {
                    (true, _) => ICE,
                    (_, true) => BRASS,
                    _ => GRAY,
                };
                let fill = if here {
                    color_u8!(18, 78, 82, 255)
                } else {
                    INK
                };
                draw_rectangle(r.x, r.y, r.w, r.h, fill);
                let edge = if here { 4. } else { 2. };
                draw_rectangle_lines(r.x, r.y, r.w, r.h, edge, col);
                if here {
                    diamond(p.x, r.y - 1., 7., ICE);
                }
            }
            Part::Short => draw_rectangle(r.x, r.y, r.w, r.h, INK),
            Part::Mark(mark) => self.token(mark, r, k),
            _ => {}
        }
    }
    /// 줄에 매달린 칸 하나의 바탕.
    fn rung(&self, r: Rect, m: &Mood) {
        if m.on {
            let c = mix(TEAL, color_u8!(66, 170, 176, 255), m.heat);
            let band = Rect::new(r.x + 8., r.y + 5., r.w - 8., r.h - 10.);
            let far = if m.foot { 0.5 * m.a } else { 0. };
            across(band, thin(c, 0.95 * m.a), thin(c, far));
            for y in [band.y, band.bottom() - 2.] {
                across(
                    Rect::new(band.x, y, band.w, 2.),
                    thin(BRASS, m.a),
                    thin(BRASS, 0.),
                );
            }
        } else if m.foot && r.x > self.left() + 40. {
            let c = thin(PALE, 0.35 * m.a);
            across(Rect::new(r.x - 8., r.y + 14., 1.6, r.h - 28.), c, c);
        }
    }
    /// 나란한 두 값의 하나. 고른 쪽을 채운다. 색을 못 가려도 채움과 마름모로 읽힌다.
    fn toggle(&self, r: Rect, j: usize, on: bool, a: f32) {
        let fill = if on { BRASS } else { thin(NIGHT, 0.7) };
        draw_rectangle(r.x, r.y, r.w, r.h, thin(fill, a));
        // 둘을 한 테두리로 두른다. 맞닿은 쪽에는 긋지 않는다.
        let c = thin(BRASS, 0.7 * a);
        let outer = if j == 0 { r.x } else { r.right() - 1. };
        draw_rectangle(r.x, r.y, r.w, 1., c);
        draw_rectangle(r.x, r.bottom() - 1., r.w, 1., c);
        draw_rectangle(outer, r.y, 1., r.h, c);
        if on {
            let p = vec2(r.center().x, r.bottom() + 2.);
            diamond(p.x, p.y, 6., thin(NIGHT, a));
            diamond(p.x, p.y, 4., thin(BRASS, a));
        }
    }
    /// 네모난 단추. 묻는 창과 연습실에서 쓴다.
    fn plate(&self, r: Rect, m: &Mood) {
        let (on, a) = (m.on, m.a);
        let r = r.offset(vec2(0., m.heat * 2.));
        let c = if on {
            mix(TEAL, color_u8!(66, 170, 176, 255), m.heat)
        } else {
            INK
        };
        draw_rectangle(r.x, r.y, r.w, r.h, thin(c, if on { 0.96 * a } else { a }));
        let edge = if on {
            BRASS
        } else if m.danger {
            EMBER
        } else {
            PALE
        };
        draw_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            if on { 5. } else { 2. },
            thin(edge, if on { a } else { 0.55 * a }),
        );
        if on {
            for x in [r.x, r.right()] {
                diamond(x, r.center().y, 9., thin(NIGHT, a));
                diamond(x, r.center().y, 6., thin(BRASS, a));
            }
        }
    }
    /// 고른 칸에 걸린 갈고리. 누르면 안으로 문다.
    fn claw(&self, at: Vec2, a: f32) {
        let m = &self.menu;
        let bite = if m.bite.is_some() || m.press.is_some_and(|p| p.2) {
            5.
        } else {
            0.
        };
        let breath = if m.calm {
            0.
        } else {
            (m.clock * 3.2).sin() * 1.2
        };
        let at = at + vec2(bite + breath, 0.);
        // 탐험의 갈고리 버튼과 같은 꼴: 줄에 낀 고리와 앞을 향한 바늘.
        for (grow, c) in [(4.5, thin(NIGHT, a)), (0., thin(BRASS, a))] {
            ring(at, 7.5, 4. + grow, c);
            line(at + vec2(8., 0.), at + vec2(16., 0.), 3.4 + grow, c);
            let g = grow * 0.8;
            draw_triangle(
                at + vec2(29. + g * 1.6, 0.),
                at + vec2(14. - g, -7.5 - g),
                at + vec2(14. - g, 7.5 + g),
                c,
            );
        }
    }
    /// 옛 방과 방을 잇는 길. 줄이 바뀌어 옆에 서지 않은 방 사이에는 긋지 않는다.
    fn links(&self, spots: &[(Rect, &Part)], k: f32) {
        let n = &self.news;
        let find = |want: Part| spots.iter().find(|s| *s.1 == want).map(|s| s.0);
        let node = |i: usize| find(Part::Place(i));
        let brass = thin(BRASS, k);
        for i in 0..4 {
            let (Some(a), Some(b)) = (node(i), node(i + 1)) else {
                continue;
            };
            if (a.y - b.y).abs() > 1. || !n.seen[i] {
                continue;
            }
            let (from, to) = (vec2(a.right(), a.center().y), vec2(b.x, b.center().y));
            if n.seen[i + 1] {
                line(from, to, 3., brass);
            } else {
                for j in 0..4 {
                    let a = from + vec2(3. + j as f32 * 10., 0.);
                    line(a, a + vec2(5., 0.), 2., thin(GRAY, k));
                }
            }
        }
        let Some(first) = node(0) else { return };
        for i in [5, 6] {
            if let Some(r) = node(i).filter(|r| r.y < first.y) {
                let (a, b) = board::drop(r, first);
                line(a, b, 3., brass);
            }
        }
        // 지름길은 아래로 돌아 수직로에 닿는다.
        if let (Some(short), Some(last)) = (find(Part::Short), node(4)) {
            if last.y == first.y {
                let y = short.center().y;
                for (a, b) in [(first, short.x), (last, short.right())] {
                    let x = a.center().x;
                    line(vec2(x, a.bottom()), vec2(x, y), 2., brass);
                    line(vec2(x, y), vec2(b, y), 2., brass);
                }
            }
        }
    }
    /// 고른 설정이 바꾸는 버튼인가.
    fn lit(&self, act: usize) -> bool {
        match self.go(self.focus) {
            Some(Go::Side) => act < 2,
            Some(Go::Size) => true,
            _ => false,
        }
    }
    /// 버튼 자리를 바꾸는 설정은 말보다 그림이 빠르다.
    fn sketch(&self, s: &Sketch, k: f32) {
        let r = s.frame;
        draw_rectangle(r.x, r.y, r.w, r.h, thin(NIGHT, 0.92 * k));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 3., thin(PALE, 0.6 * k));
        for i in 0..self.keys() {
            let (p, radius) = self.key(i);
            let act = self.action(i);
            let lit = self.lit(act);
            let c = thin(if lit { BRASS } else { PALE }, k);
            let p = board::small_at(self.width, r, p);
            let edge = if lit { 3. } else { 1.6 };
            draw_circle_lines(p.x, p.y, radius * board::SMALL, edge, c);
            // 이름이 다 안 들어가면 놀이 화면과 같은 그림으로 알린다.
            if s.names.is_none() {
                self.small(act, p, board::SMALL, c);
            }
        }
        for pane in s.names.iter().flatten().chain([&s.title]) {
            for (l, part) in pane.lines(Scroll::default()) {
                self.line(l, *part, &[], k, 0.);
            }
        }
    }
    /// 버튼 그림을 작은 원에 맞춘다.
    pub(super) fn small(&self, act: usize, at: Vec2, s: f32, c: Color) {
        for b in emblem(act, c) {
            stroke(&b.moved(at, s), &self.letters);
        }
    }
}
/// 칸 하나의 지금 모습.
struct Mood {
    on: bool,
    heat: f32,
    danger: bool,
    first: bool,
    foot: bool,
    a: f32,
    by: Vec2,
}
fn tint(tone: Tone) -> Color {
    match tone {
        Tone::Cream => CREAM,
        Tone::White => WHITE,
        Tone::Pale => PALE,
        Tone::Faint => thin(PALE, 0.86),
        Tone::Ice => ICE,
        Tone::Brass => BRASS,
        Tone::Ember => EMBER,
        Tone::Lilac => LILAC,
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::tests::{facts, Bench, Tongue, SCREENS};
    use super::*;
    use crate::words::KO;
    /// 16:9에서 한국어로 놓은 칸들.
    fn rows(page: Page, items: Vec<Item>) -> Vec<Rect> {
        let bench = Bench::new(Tongue::Plain);
        let f = facts(page, items, SCREENS[0], bench.words);
        bench
            .with(|m| board::compose(&f, m))
            .rows(Default::default())
    }
    /// 멈춘 화면의 칸들. 앞의 다섯과 맨 아래의 `foot`개.
    fn pause(foot: usize) -> Vec<Rect> {
        let mut all = items(Pause, true, true, &KO);
        all.retain(|i| !i.2);
        let feet = [
            (Go::To(Title), "첫 화면", true),
            (Go::Skip, "안내 마치기", true),
            (Go::To(Lab), "연습실", true),
        ];
        all.extend(&feet[..foot]);
        rows(Pause, all)
    }
    /// 실제로 뜨는 화면마다의 칸. 저장이 있고 없음과 터치인지 아닌지를 모두 본다.
    fn every() -> Vec<(Page, Vec<Item>)> {
        let mut all = vec![];
        for page in [
            Title, Pause, Map, Settings, Lab, Confirm, End, Armory, Guide, Play,
        ] {
            for (saved, touch) in [(false, false), (false, true), (true, false), (true, true)] {
                all.push((page, items(page, saved, touch, &KO)));
            }
        }
        let mut learning = items(Pause, true, true, &KO);
        skippable(&mut learning, &KO);
        all.push((Pause, learning));
        all
    }
    /// 브라우저 시험은 칸을 이름으로 누른다. 한 화면에 같은 이름이 둘이면 뒤의 것이 앞의 것을 말없이 덮는다.
    #[test]
    fn a_page_never_names_two_rows_alike() {
        for (page, items) in every() {
            for (i, item) in items.iter().enumerate() {
                let twin = items[..i].iter().any(|other| other.1 == item.1);
                assert!(!twin, "{page:?}: {}", item.1);
            }
        }
    }
    /// 기술을 더하고 이름을 빼먹으면 그 기술을 쓰는 순간 게임이 멈춘다. 빼먹으면 여기서 먼저 걸린다.
    #[test]
    fn every_move_has_its_own_name() {
        use crate::combat::Move;
        // 갈래를 모두 적어, 새 기술은 여기에 이름을 적어야 빌드된다.
        let name = |m: Move| match m {
            Move::None => "",
            Move::Launch => "띄우기",
            Move::Follow => "공중 추격",
            Move::Bounce => "아래 베기 도약",
            Move::Parry => "쳐내기",
            Move::Reflect => "되받아치기",
            Move::Grip => "들기",
            Move::Throw => "던지기",
            Move::Crash => "연쇄 충돌",
            Move::Wall => "벽 충돌",
            Move::Slam => "내리꽂기",
            Move::Shade => "잔상 추격",
            Move::Swat => "후려치기",
            Move::Pierce => "꿰뚫기",
        };
        let all = [
            Move::Launch,
            Move::Follow,
            Move::Bounce,
            Move::Parry,
            Move::Reflect,
            Move::Grip,
            Move::Throw,
            Move::Crash,
            Move::Wall,
            Move::Slam,
            Move::Shade,
            Move::Swat,
            Move::Pierce,
        ];
        assert_eq!(all.len(), KO.skills.len());
        for m in all {
            assert_eq!(KO.skills.get(m as usize - 1), Some(&name(m)), "{m:?}");
        }
    }
    /// 어떤 말로 바꿔도 칸은 엄지로 누를 만하고 서로 닿지 않는다.
    #[test]
    fn every_row_is_big_enough_for_a_thumb_and_touches_no_other() {
        use super::super::board::tests::{every, Bench, SCREENS, TONGUES};
        for tongue in TONGUES {
            let bench = Bench::new(tongue);
            for f in SCREENS.into_iter().flat_map(|s| every(s, bench.words)) {
                let board = bench.with(|m| board::compose(&f, m));
                let rows = board.rows(Default::default());
                let page = f.page;
                assert_eq!(rows.len(), f.items.len(), "{page:?}");
                for (i, r) in rows.iter().enumerate() {
                    // 폰 높이 375pt에서 41pt.
                    let big = r.h * 375. / 540. >= 41. && r.w >= 149.9;
                    assert!(big, "{tongue:?} {page:?} {i} {r:?}");
                    for q in &rows[i + 1..] {
                        let hit = r.intersect(*q).is_some_and(|c| c.w > 0.5 && c.h > 0.5);
                        assert!(!hit, "{tongue:?} {page:?} {i} {r:?} {q:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn menus_hold_only_what_they_need() {
        let names = |page, saved, touch| -> Vec<&str> {
            items(page, saved, touch, &KO)
                .into_iter()
                .map(|i| i.1)
                .filter(|s| !["연습실", "긴 이름 보기"].contains(s))
                .collect()
        };
        assert_eq!(names(Title, false, true), ["탐험 시작", "설정"]);
        assert_eq!(names(Title, true, true), ["이어하기", "설정", "처음부터"]);
        // 하던 것을 지우는 칸은 첫 화면에만 있다.
        let wipes = |page| {
            items(page, true, true, &KO)
                .iter()
                .any(|i| i.0 == Go::To(Confirm))
        };
        assert!(wipes(Title) && !wipes(Pause));
        assert_eq!(
            names(Settings, true, false),
            ["효과음", "플레이 안내", "돌아가기"]
        );
        assert_eq!(names(Settings, true, true).len(), 5);
        // 같은 일을 하는 칸이 둘이면 고르던 칸을 따라갈 수 없다.
        for (page, items) in every() {
            for (i, a) in items.iter().enumerate() {
                assert!(items[i + 1..].iter().all(|b| a.0 != b.0), "{page:?} {i}");
            }
        }
    }
    #[test]
    fn changing_hands_in_the_settings_keeps_the_same_row() {
        let (keys, touch) = (
            items(Settings, true, false, &KO),
            items(Settings, true, true, &KO),
        );
        for (i, item) in keys.iter().enumerate() {
            let j = follow(&keys, &touch, i).unwrap();
            assert_eq!(touch[j].0, item.0);
            assert_eq!(follow(&touch, &keys, j), Some(i));
        }
        // 터치에만 있는 칸을 고르고 있었다면 갈 곳이 없다.
        for (i, item) in touch.iter().enumerate() {
            let gone = matches!(item.0, Go::Side | Go::Size);
            assert_eq!(follow(&touch, &keys, i).is_none(), gone);
        }
    }
    #[test]
    fn the_dark_never_lifts_between_menus() {
        // 메뉴에서 메뉴로 넘어가는 동안 뒤의 밝은 방이 앞뒤 화면보다 밝게 드러나지 않는다.
        for (a, b) in [
            (Pause, Armory),
            (Armory, Pause),
            (Guide, Pause),
            (Pause, Settings),
            (Settings, Pause),
        ] {
            let wide = if b == Settings { 560. } else { 330. };
            let (from, to) = (
                dusk(a, b, false, 54., 960.),
                veil(b, false, 54., wide, 960.),
            );
            for k in [0., 0.3, 0.7, 1.] {
                let v = from.mix(to, k);
                assert!(v.near >= 0.93 && v.far >= from.far.min(to.far) - 1e-6);
            }
        }
        let v = dusk(Play, Pause, false, 54., 960.);
        assert_eq!((v.near, v.far), (0., 0.));
    }
    #[test]
    fn a_trackpad_rolls_as_far_as_it_was_pushed() {
        assert_eq!(rolled(-3., false), 3.);
        assert_eq!(rolled(-120., false), 48.);
        assert_eq!(rolled(100., false), -48.);
        assert_eq!(rolled(1., true), -48.);
    }
    #[test]
    fn a_double_tap_never_reaches_the_next_screen() {
        // 조작 안내와 지도의 돌아가기는 일시정지의 첫 화면과 겹친다.
        let back = rows(Guide, vec![(Go::Back, "돌아가기", false)])[0];
        let home = pause(1)[5];
        let both = back.intersect(home).expect("겹치는 자리").center();
        let tapped = |t| Some((Guide, both, t));
        assert!(doubled(tapped(0.), Pause, both + vec2(12., 9.)));
        assert!(doubled(tapped(0.25), Pause, both));
        // 새 화면을 보고 누른 것, 다른 자리, 같은 화면의 켜고 끄기는 막지 않는다.
        assert!(!doubled(tapped(0.35), Pause, both));
        assert!(!doubled(tapped(0.1), Pause, both - vec2(0., 200.)));
        assert!(!doubled(tapped(0.1), Guide, both));
        assert!(!doubled(None, Pause, both));
    }
    #[test]
    fn rare_rows_keep_away_from_the_rows_used_most() {
        for foot in [1, 2] {
            let rows = pause(foot);
            assert!(rows[5].y - rows[4].bottom() >= 18.);
            assert!(foot == 1 || rows[6].x - rows[5].right() >= 12.);
        }
    }
    #[test]
    fn steps_follow_what_is_on_the_screen() {
        let pause = pause(3);
        assert_eq!(step(&pause, 0, 0, 1), 1);
        // 끝에서 돌면 맨 아래 왼쪽부터.
        assert_eq!(step(&pause, 0, 0, -1), 5);
        assert_eq!(step(&pause, 4, 0, 1), 5);
        assert_eq!(step(&pause, 5, 1, 0), 6);
        assert_eq!(step(&pause, 7, 1, 0), 5);
        assert_eq!(step(&pause, 7, 0, -1), 4);
        assert_eq!(step(&pause, 7, 0, 1), 0);
        // 옆에 아무것도 없으면 그 자리.
        assert_eq!(step(&pause, 2, 1, 0), 2);
        let twelve = [
            "가", "나", "다", "라", "마", "바", "사", "아", "검", "창", "공", "방",
        ];
        let lab = rows(Lab, twelve.map(|s| (Go::Back, s, false)).into());
        assert_eq!(step(&lab, 2, 0, 1), 5);
        assert_eq!(step(&lab, 8, 0, 1), 11);
        assert_eq!(step(&lab, 10, 0, 1), 1);
        assert_eq!(step(&lab, 5, 1, 0), 3);
        let ask = rows(Confirm, items(Confirm, true, true, &KO));
        assert_eq!(step(&ask, 0, 1, 0), 1);
        assert_eq!(step(&ask, 0, 0, 1), 0);
        assert_eq!(step(&[], 0, 0, 1), 0);
    }
}
