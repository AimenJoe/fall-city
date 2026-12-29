//! 메뉴의 뼈대: 화면마다 무엇이 어디에 놓이고, 어떻게 고르고, 어떻게 움직이는가.
//! 왼쪽의 줄 하나에 칸이 매달려 있고, 고른 칸에는 갈고리가 걸린다. 까닭은 docs/decisions/0013-menus.md.
use super::{
    chime::Note, diamond, emblem, line, place_name, ring, whereat, Page, Panel, BRASS, ICE, INK,
    LILAC, PLACES, SKILLS,
};
use crate::{
    hook::{Play as Hook, Show},
    input::{Begin, Ui},
    world::World,
};
use macroquad::prelude::*;
use Page::*;

/// 버튼의 이름. 설정의 그림과 조작 안내가 같은 말을 쓴다. 순서는 `Panel::action`과 같다.
const BUTTONS: [&str; 5] = ["공격", "점프", "회피", "잔상", "갈고리"];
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
}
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
fn veil(page: Page, titled: bool, left: f32, width: f32) -> Veil {
    let v = |from, to, near, far| Veil {
        from,
        to,
        near,
        far,
    };
    match page {
        Title => v(left, left + 660., 0.6, 0.),
        // 글이 끝나는 자리까지는 방의 밝은 표시가 메뉴의 표시처럼 비치지 않게 고르게 짙다.
        Pause => v(left + 190., left + 490., 0.96, 0.5),
        Settings if !titled => v(left + 480., left + 780., 0.96, 0.5),
        Settings => v(-20., width + 20., 0.94, 0.8),
        _ => v(-20., width + 20., 0.94, 0.9),
    }
}
/// `from`에서 `to`로 넘어갈 때 어둠이 시작하는 자리. 놀다가 멈출 때만 밝은 데서 어두워진다.
fn dusk(from: Page, to: Page, titled: bool, left: f32, width: f32) -> Veil {
    match from {
        Play => veil(to, titled, left, width).gone(),
        _ => veil(from, titled, left, width),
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
fn sheet(r: Rect, [a, b, c, d]: [Color; 4]) {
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
    sheet(r, [a, b, b, a]);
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
/// 화면마다의 자리. `foot`은 맨 아래에서 옆으로 나란한 드문 칸의 수다.
/// 가장 작은 폰(높이 375pt)에서도 줄 하나가 41pt, 자주 쓰는 첫 줄은 47pt를 넘는다.
fn layout(page: Page, n: usize, foot: usize, left: f32, width: f32) -> Vec<Rect> {
    let cx = width * 0.5;
    let column = |top: f32, wide: f32, first: f32, pitch: f32, gap: f32| {
        let tall = n - foot;
        let y = |i: usize| match i {
            0 => top,
            _ => top + first + (i - 1) as f32 * pitch,
        };
        // 나란한 두 칸 사이는 눌러도 아무 일이 없는 틈이다.
        let (side, gulf) = (150., 14.);
        (0..n)
            .map(|i| match i.checked_sub(tall) {
                None => Rect::new(left, y(i), wide, if i == 0 { first } else { pitch }),
                Some(j) => Rect::new(left + j as f32 * (side + gulf), y(tall) + gap, side, 60.),
            })
            .collect()
    };
    let abreast = |y: f32, wide: f32, tall: f32| {
        let span = wide + 20.;
        let start = cx - span * n as f32 * 0.5 + 10.;
        (0..n)
            .map(|i| Rect::new(start + i as f32 * span, y, wide, tall))
            .collect()
    };
    match page {
        Title => column(248., 330., 68., 60., 8.),
        Pause => column(96., 330., 68., 60., 18.),
        Armory => column(96., 330., 62., 62., 0.),
        Settings => column(104., 560., 66., 66., 0.),
        Lab => (0..n)
            .map(|i| {
                let (x, y) = ((i % 3) as f32, (i / 3) as f32);
                Rect::new(cx - 312. + x * 208., 112. + y * 74., 200., 62.)
            })
            .collect(),
        // 지도를 키우는 칸은 돌아가기의 오른쪽에 나란히 선다.
        Map | Guide => (0..n)
            .map(|i| Rect::new(left + i as f32 * 380., 452., 330., 62.))
            .collect(),
        End => abreast(276., 300., 64.),
        Confirm => abreast(316., 250., 66.),
        Play => vec![],
    }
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
    Sound,
    Tips,
    /// 첫 거리의 안내를 모두 아는 것으로 친다.
    Skip,
    Side,
    Size,
    Arm(crate::combat::Weapon),
    /// 지금의 탐험이나 연습을 처음부터 다시.
    Wipe,
    #[cfg(feature = "dev")]
    Scene(usize),
    #[cfg(feature = "dev")]
    Train,
}
/// 칸 하나: 하는 일, 이름, 맨 아래에 떼어 놓는지.
type Item = (Go, &'static str, bool);
/// 화면마다의 칸. 자주 쓰는 것이 위에 온다. 빼거나 옮길 때 여기만 고친다.
fn items(page: Page, saved: bool, touch: bool) -> Vec<Item> {
    use crate::combat::Weapon::*;
    use Go::*;
    let mut all = match page {
        Title if saved => vec![
            (On, "이어하기", false),
            (To(Settings), "설정", false),
            (To(Confirm), "처음부터", true),
        ],
        Title => vec![(On, "탐험 시작", false), (To(Settings), "설정", false)],
        Pause => vec![
            (On, "계속하기", false),
            (To(Map), "지도", false),
            (To(Armory), "무기와 기술", false),
            (To(Guide), "조작 안내", false),
            (To(Settings), "설정", false),
            (To(Title), "첫 화면", true),
        ],
        Armory => vec![
            (Arm(Sword), "검", false),
            (Arm(Spear), "창", false),
            (Arm(Hammer), "망치", false),
        ],
        Settings => vec![(Sound, "효과음", false), (Tips, "플레이 안내", false)],
        Confirm => vec![(Back, "취소", false), (Wipe, "처음부터 시작", false)],
        End => vec![
            (To(Confirm), "다시 시작", false),
            (To(Title), "첫 화면", false),
        ],
        Lab | Map | Guide | Play => vec![],
    };
    // 터치 버튼이 화면에 있을 때만 뜻이 있다.
    if page == Settings && touch {
        all.push((Side, "공격과 점프 위치", false));
        all.push((Size, "터치 버튼 크기", false));
    }
    #[cfg(feature = "dev")]
    {
        if matches!(page, Title | Pause) {
            all.push((To(Lab), "연습실", true));
        }
        if page == Lab {
            let scenes = [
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
            ];
            all.extend(
                scenes
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| (Scene(i), s, false)),
            );
            all.push((Train, "연습 시작", false));
        }
    }
    if matches!(page, Armory | Settings | Lab | Map | Guide) {
        all.push((Back, "돌아가기", false));
    }
    all
}
/// 배우는 동안의 멈춘 화면에는 안내를 마치는 칸이 첫 화면 곁에 선다.
fn skippable(all: &mut Vec<Item>) {
    let i = all.iter().take_while(|i| i.0 != Go::To(Title)).count();
    all.insert(i + 1, (Go::Skip, "안내 마치기", true));
}
impl Panel {
    pub(super) fn items(&self) -> Vec<Item> {
        let mut all = items(self.page, self.resume.is_some(), self.touch);
        if self.page == Map && self.town.here {
            let name = if self.town.near {
                "작게 보기"
            } else {
                "크게 보기"
            };
            // 돌아가기가 먼저 골라져 있어야 확인을 눌러 닫힌다.
            all.push((Go::Near, name, false));
        }
        if self.page == Pause && self.teaching && !self.hide_tips {
            skippable(&mut all);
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
        let items = self.items();
        let foot = items.iter().filter(|i| i.2).count();
        layout(self.page, items.len(), foot, self.left(), self.width)
    }
    /// 칸의 이름과, 화면에 대한 비율로 적은 자리. 브라우저 시험만 읽는다.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn shown(&self) -> Vec<(&'static str, Rect)> {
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
    }
    pub(super) fn opened(&mut self, from: Page) {
        let titled = self.parent == Title;
        let was = dusk(from, self.page, titled, self.left(), self.width);
        let m = &mut self.menu;
        m.was = was;
        m.age = 0.;
        m.press = None;
        m.bite = None;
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
            Some(Go::Near | Go::Sound | Go::Tips | Go::Side | Go::Size | Go::Arm(_)) => Note::Turn,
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
            self.menu.notes.push(Note::Fall);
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
    pub(super) fn skip(&mut self, ui: &mut Ui) -> bool {
        match self.menu.fall {
            Some((how, t)) => {
                if t > 0.05 {
                    self.land(how, ui);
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
        let hit = self.rows().iter().position(|r| r.contains(p));
        match kind {
            1 if self.skip(ui) => {}
            1 => {
                if let Some(i) = hit {
                    self.finish(ui);
                    // 시작을 두 번 쳤다면 이미 떨어지고 있다. 처음으로 되감지 않는다.
                    if self.falling() || doubled(self.menu.tapped, self.page, p) {
                        return;
                    }
                    // 앞의 누름이 화면을 바꿨다면 이 손가락은 옛 화면의 칸을 누른 것이다.
                    if self.rows().get(i).is_some_and(|r| r.contains(p)) {
                        self.focus = i;
                        self.menu.press = Some((id, i, true));
                    }
                }
            }
            2 => {
                if let Some((k, i, on)) = &mut self.menu.press {
                    if *k == id {
                        *on = hit == Some(*i);
                    }
                }
            }
            _ => {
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
            if let Some(i) = self.rows().iter().position(|r| r.contains(p)) {
                self.point(i);
            }
        }
    }
    pub(super) fn holds(&self, id: u64) -> bool {
        self.menu.press.is_some_and(|(k, _, _)| k == id)
    }
    fn point(&mut self, i: usize) {
        if i != self.focus {
            self.focus = i;
            self.menu.notes.push(Note::Move);
        }
    }
    pub(super) fn steer(&mut self, dx: i32, dy: i32) {
        self.point(step(&self.rows(), self.focus, dx, dy));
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
            let fall = self.menu.fall.map(|f| f.1);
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
        if let (Some((_, t)), true) = (self.menu.fall, self.menu.calm) {
            self.scene.clear(self.width, t / self.span());
        }
    }

    // ---- 그리기 ----

    /// 왼쪽 끝을 맞춘 글.
    fn say(&self, s: &str, at: Vec2, size: u16, c: Color, ornate: bool) -> f32 {
        let wide = self.measure(s, size, ornate).width;
        self.label(s, at + vec2(wide * 0.5, 0.), size, c, ornate);
        wide
    }
    /// 밝은 바탕 위의 글. 그림자를 두면 번져 보인다.
    fn ink(&self, s: &str, p: Vec2, size: u16, c: Color) {
        let m = self.measure(s, size, false);
        draw_text_ex(
            s,
            p.x - m.width * 0.5,
            p.y + m.offset_y - m.height * 0.5,
            TextParams {
                font: Some(&self.body),
                font_size: size,
                color: c,
                ..Default::default()
            },
        );
    }
    /// 게임 위에 얹힌 것들. 탐험 중에는 막 닫힌 메뉴의 뒷모습만 그린다.
    pub(super) fn after(&self) {
        if self.menu.clear > 0. {
            self.scene.clear(self.width, self.menu.clear / CLEAR);
        }
        if self.menu.shut > 0. {
            let v = self.veil(Pause);
            self.dim(v.gone().mix(v, self.menu.shut / SHUT));
        }
    }
    fn veil(&self, page: Page) -> Veil {
        veil(page, self.parent == Title, self.left(), self.width)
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
        if self.page == Title {
            self.front(k);
            return;
        }
        self.dim(m.was.mix(self.veil(self.page), k));
        let slide = (1. - k) * -26.;
        let left = self.left();
        let title = match self.page {
            Map => "도시 지도",
            Settings => "설정",
            Armory => "무기와 기술",
            Guide => "조작 안내",
            Lab => "연습실",
            Confirm => "처음부터 할까요?",
            End if w.cleared && self.practice => "연습 완료",
            End if w.cleared => "첫 도시 완료",
            End => "쓰러졌습니다",
            _ => "잠시 멈춤",
        };
        if matches!(self.page, Confirm | End) {
            let y = if self.page == Confirm { 150. } else { 74. };
            self.label(
                title,
                vec2(self.width * 0.5, y + slide * 0.5),
                40,
                thin(CREAM, k),
                true,
            );
        } else {
            let wide = self.say(title, vec2(left + slide, 58.), 38, thin(CREAM, k), true);
            let x = left + wide + 22. + slide;
            across(
                Rect::new(x, 58., 190., 1.6),
                thin(BRASS, 0.8 * k),
                thin(BRASS, 0.),
            );
            diamond(x, 58.8, 4., thin(BRASS, k));
        }
        match self.page {
            Pause => {
                self.whereabouts(w, k);
                // 손가락은 고르기 전에 멈추지 않으므로 터치에서는 늘 보인다.
                if self.touch || self.go(self.focus) == Some(Go::To(Title)) {
                    self.aside(k);
                }
            }
            Settings => self.sketch(k),
            Armory => self.lesson(k),
            Guide => self.guidebook(k),
            Map if w.route.room.open() => self.town(w, k),
            Map => self.chart(w),
            Confirm => self.warn(k),
            End => self.results(w),
            _ => {}
        }
        self.list(k, slide);
        if self.practice && !matches!(self.page, Lab | Settings | Confirm | Armory) {
            let x = self.right() - 120.;
            self.label(
                "연습 중에는 저장하지 않습니다",
                vec2(x, 30.),
                18,
                LILAC,
                false,
            );
        }
    }
    /// 첫 화면. 제목은 로딩 화면에서부터 그 자리에 있던 것이라 처음에는 움직이지 않는다.
    fn front(&self, k: f32) {
        let m = &self.menu;
        let gone = m.fall.map_or(0., |f| ease(f.1 / 0.22));
        let left = self.left();
        let shade = thin(NIGHT, 0.84 * (1. - gone));
        across(
            Rect::new(-20., -400., left + 260., 1400.),
            shade,
            thin(shade, 0.72),
        );
        across(
            Rect::new(left + 240., -400., 420., 1400.),
            thin(shade, 0.72),
            thin(shade, 0.),
        );
        let k = if m.fresh { 1. } else { k };
        let up = if m.calm { 0. } else { gone };
        self.scene
            .name(left, up * 70. + (1. - k) * 14., (1. - gone) * k);
        self.list(1. - gone, -up * 40.);
        let a = 1. - gone;
        self.aside(a);
        let build = if cfg!(feature = "dev") {
            "0.2.0   DEV"
        } else {
            "0.2.0"
        };
        let wide = self.measure(build, 18, false).width;
        self.say(
            build,
            vec2(self.right() - wide, 520.),
            18,
            thin(PALE, 0.8 * a),
            false,
        );
    }
    /// 칸들 밑에 붙는 한 줄.
    fn aside(&self, k: f32) {
        let low = self.rows().iter().map(|r| r.bottom()).fold(0., f32::max);
        self.say(
            self.whisper(),
            vec2(self.left() + 34., (low + 18.).min(522.)),
            18,
            thin(PALE, 0.86 * k),
            false,
        );
    }
    /// 고른 칸을 설명하는 한 줄.
    fn whisper(&self) -> &'static str {
        if self.page == Pause {
            return match self.resume {
                _ if self.practice => "연습은 탐험 기록을 바꾸지 않습니다",
                Some(_) => "마지막 거점까지 저장되어 있습니다",
                None => "종을 울리면 자동 저장됩니다",
            };
        }
        match self.go(self.focus) {
            Some(Go::On) if self.resume.is_some() => "마지막 거점에서 시작합니다",
            Some(Go::On) if self.hide_tips => "설정에서 플레이 안내를 켤 수 있습니다",
            Some(Go::On) => "종을 울리면 자동 저장됩니다",
            Some(Go::To(Settings)) => "설정은 이 기기에 자동으로 저장됩니다",
            Some(Go::To(Confirm)) => "이 기기의 탐험 기록이 지워집니다",
            _ => "연습은 탐험 기록을 바꾸지 않습니다",
        }
    }
    /// 줄과 칸과 갈고리.
    fn list(&self, k: f32, slide: f32) {
        let m = &self.menu;
        let rows = self.rows();
        let items = self.items();
        // 나란한 단추들은 줄에 매달지 않고 네모로 놓는다.
        let plates = matches!(self.page, Lab | Confirm | End);
        if !plates {
            let x = self.left() + 8. + slide;
            let top = rows[0].y - 6.;
            let foot = rows.iter().map(|r| r.bottom()).fold(0., f32::max);
            for (w, c) in [(5., thin(NIGHT, 0.8 * k)), (2., thin(BRASS, 0.62 * k))] {
                line(vec2(x, top), vec2(x, top + (foot - top) * k), w, c);
            }
            diamond(x, top, 5., thin(BRASS, k));
        }
        for (i, &(go, name, _)) in items.iter().enumerate() {
            let r = rows[i];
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
            let a = k * own;
            let r = r.offset(vec2(slide + (own - 1.) * 18., 0.));
            let on = i == self.focus;
            let sunk = m.press.is_some_and(|(_, j, on)| j == i && on);
            let bit = m.bite.is_some_and(|(j, _)| j == i);
            let heat = if bit {
                1.
            } else if sunk {
                0.8
            } else {
                0.
            };
            let danger = matches!(go, Go::Wipe) || (self.page, go) == (Title, Go::To(Confirm));
            if plates {
                self.plate(r, name, (on, heat, danger), a);
            } else {
                self.rung(r, i, name, (on, heat, danger), a);
            }
        }
        if !plates && k > 0.3 {
            self.claw(vec2(m.rail.x + 8. + slide, m.rail.y), k);
        }
    }
    /// 줄에 매달린 칸 하나.
    fn rung(&self, r: Rect, i: usize, name: &str, (on, heat, danger): (bool, f32, bool), a: f32) {
        let first = i == 0 && matches!(self.page, Title | Pause);
        // 맨 아래 옆으로 나란한 드문 칸.
        let foot = matches!(self.page, Title | Pause) && r.w < 200.;
        let mid = r.center().y;
        if on {
            let c = mix(TEAL, color_u8!(66, 170, 176, 255), heat);
            let band = Rect::new(r.x + 8., r.y + 5., r.w - 8., r.h - 10.);
            across(
                band,
                thin(c, 0.95 * a),
                thin(c, if foot { 0.5 * a } else { 0. }),
            );
            for y in [band.y, band.bottom() - 2.] {
                across(
                    Rect::new(band.x, y, band.w, 2.),
                    thin(BRASS, a),
                    thin(BRASS, 0.),
                );
            }
        } else if foot && r.x > self.left() + 40. {
            across(
                Rect::new(r.x - 8., r.y + 14., 1.6, r.h - 28.),
                thin(PALE, 0.35 * a),
                thin(PALE, 0.35 * a),
            );
        }
        let size = if first {
            32
        } else if foot {
            21
        } else {
            25
        };
        let ink = match (on, danger) {
            (true, _) => mix(CREAM, WHITE, heat),
            (_, true) => EMBER,
            _ if first => WHITE,
            _ => PALE,
        };
        let x = r.x + 34. + if on { 10. } else { 0. } + heat * 4.;
        let wide = self.say(name, vec2(x, mid + heat * 1.5), size, thin(ink, a), true);
        let switch =
            |names, on| self.toggle(names, usize::from(on), vec2(r.right() - 220., mid), a);
        match self.go(i) {
            Some(Go::On) if self.page == Title => {
                if let Some(room) = self.resume {
                    self.say(
                        place_name(room),
                        vec2(x + wide + 18., mid + 4.),
                        20,
                        thin(BRASS, a),
                        false,
                    );
                }
            }
            Some(Go::Arm(w)) if w == self.weapon => {
                let at = vec2(r.right() - 84., mid);
                diamond(at.x - 14., at.y, 7., thin(BRASS, a));
                self.say("장착", at, 20, thin(BRASS, a), false);
            }
            Some(Go::Side) => switch(["기본", "전환"], self.swapped),
            Some(Go::Size) => switch(["보통", "크게"], self.large),
            Some(Go::Sound) => switch(["끔", "켬"], !self.quiet),
            Some(Go::Tips) => switch(["끔", "켬"], !self.hide_tips),
            _ => {}
        }
    }
    /// 두 값을 나란히 보이고 고른 쪽을 채운다. 색을 못 가려도 채움과 마름모로 읽힌다.
    fn toggle(&self, names: [&str; 2], pick: usize, at: Vec2, a: f32) {
        const W: f32 = 66.;
        for (i, s) in names.into_iter().enumerate() {
            let r = Rect::new(at.x + i as f32 * W, at.y - 18., W, 36.);
            let on = i == pick;
            draw_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                thin(if on { BRASS } else { NIGHT }, if on { a } else { 0.7 * a }),
            );
            if on {
                self.ink(s, r.center(), 19, thin(NIGHT, a));
            } else {
                self.label(s, r.center(), 19, thin(PALE, a), false);
            }
        }
        draw_rectangle_lines(at.x, at.y - 18., W * 2., 36., 2., thin(BRASS, 0.7 * a));
        let x = at.x + (pick as f32 + 0.5) * W;
        diamond(x, at.y + 20., 6., thin(NIGHT, a));
        diamond(x, at.y + 20., 4., thin(BRASS, a));
    }
    /// 네모난 단추. 묻는 창과 연습실에서 쓴다.
    fn plate(&self, r: Rect, name: &str, (on, heat, danger): (bool, f32, bool), a: f32) {
        let r = r.offset(vec2(0., heat * 2.));
        let c = if on {
            mix(TEAL, color_u8!(66, 170, 176, 255), heat)
        } else {
            INK
        };
        draw_rectangle(r.x, r.y, r.w, r.h, thin(c, if on { 0.96 * a } else { a }));
        let edge = if on {
            BRASS
        } else if danger {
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
        let ink = if on {
            CREAM
        } else if danger {
            EMBER
        } else {
            PALE
        };
        self.label(
            name,
            r.center(),
            if self.page == Lab { 22 } else { 25 },
            thin(ink, a),
            true,
        );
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
    /// 멈춘 곳과 할 일. 오른쪽에는 이것만 두어 하던 곳이 보인다.
    fn whereabouts(&self, w: &World, k: f32) {
        let right = self.right();
        let (place, goal) = if self.practice {
            ("연습실", "")
        } else {
            (whereat(w, w.route.room), Self::goal(w))
        };
        // 제목과 같은 높이의 한 줄. 아래로 내리면 방마다 다른 줄과 고리에 겹친다.
        let told = match goal {
            "" => 0.,
            _ => self.measure(goal, 20, false).width + 36.,
        };
        let from = right - 16. - told - self.measure(place, 27, true).width;
        across(
            Rect::new(from - 70., 37., 70., 42.),
            thin(NIGHT, 0.),
            thin(NIGHT, 0.9 * k),
        );
        draw_rectangle(from, 37., right - from, 42., thin(NIGHT, 0.9 * k));
        self.say(place, vec2(from, 58.), 27, thin(CREAM, k), true);
        if told > 0. {
            let x = right - 16. - told;
            diamond(x + 18., 58., 5., thin(ICE, k));
            self.say(goal, vec2(x + 36., 58.), 20, thin(ICE, k), false);
        }
    }
    /// 버튼 자리를 바꾸는 설정은 말보다 그림이 빠르다.
    fn sketch(&self, k: f32) {
        const S: f32 = 0.5;
        let r = Rect::new(self.right() - 300., 112., 300., 540. * S);
        // 칸에서 켜고 끄는 값이 끝나는 자리.
        if !self.touch || r.x < self.left() + 490. {
            return;
        }
        draw_rectangle(r.x, r.y, r.w, r.h, thin(NIGHT, 0.92 * k));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 3., thin(PALE, 0.6 * k));
        let s = S;
        let at = |p: Vec2| {
            vec2(
                r.right() - (self.width - p.x) * s,
                r.bottom() - (540. - p.y) * s,
            )
        };
        for i in 0..self.keys() {
            let (p, radius) = self.key(i);
            let act = self.action(i);
            let lit = match self.go(self.focus) {
                Some(Go::Side) => act < 2,
                Some(Go::Size) => true,
                _ => false,
            };
            let c = if lit { BRASS } else { PALE };
            let p = at(p);
            draw_circle_lines(p.x, p.y, radius * s, if lit { 3. } else { 1.6 }, thin(c, k));
            let name = BUTTONS[act];
            self.label(name, p, 18, thin(c, k), false);
        }
        self.label(
            "터치 버튼",
            vec2(r.center().x, r.y + 20.),
            18,
            thin(PALE, k),
            false,
        );
    }
    fn lesson(&self, k: f32) {
        let x = self.left() + 392.;
        let pick = match self.go(self.focus) {
            Some(Go::Arm(w)) => w,
            _ => self.weapon,
        } as usize;
        let (name, text) = [
            ("검   /   빠른 연계", "빠르게 베고 점프로 추격하세요"),
            ("창   /   긴 사거리", "먼저 찔러 적과 거리를 유지하세요"),
            (
                "망치   /   강한 타격",
                "두 배 피해를 주고 일반 적을 날립니다",
            ),
        ][pick];
        self.say(name, vec2(x, 124.), 28, thin(BRASS, k), true);
        self.say(text, vec2(x, 160.), 20, thin(WHITE, k), false);
        across(
            Rect::new(x, 184., 420., 1.6),
            thin(BRASS, 0.8 * k),
            thin(BRASS, 0.),
        );
        // 망치는 공중 한 번에 날린다. 검과 창은 세 번 이어진다.
        let (once, thrice) = (
            "위 + 공격, 바로 점프해 공격",
            "위 + 공격, 바로 점프해 세 번 공격",
        );
        let chase = if pick == 2 {
            self.device("왼쪽 원을 위로 밀고 공격, 바로 점프해 공격", once, once)
        } else {
            self.device(
                "왼쪽 원을 위로 밀고 공격, 바로 점프해 세 번 공격",
                thrice,
                thrice,
            )
        };
        // 먼저 익힐 둘만 크게 둔다. 이름은 싸울 때 화면에 뜨는 기술 이름과 같다.
        self.say("먼저 해 보기", vec2(x, 206.), 18, thin(BRASS, k), false);
        for (j, (name, how)) in [
            ("띄우기, 공중 추격", chase),
            ("쳐내기", "적이 빛날 때 적 쪽으로 회피, 또는 정면으로 공격"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 235. + j as f32 * 62.;
            diamond(x + 6., y, 6., thin(BRASS, k));
            self.say(name, vec2(x + 26., y), 27, thin(CREAM, k), true);
            self.say(how, vec2(x + 26., y + 27.), 21, thin(WHITE, k), false);
        }
        across(
            Rect::new(x, 347., 420., 1.2),
            thin(PALE, 0.4 * k),
            thin(PALE, 0.),
        );
        let (down, air) = ("지상에서 아래 + 공격", "공중에서 아래 + 공격 적중");
        for (j, (name, how)) in [
            (
                "들기",
                self.device("왼쪽 원을 아래로 밀고 공격", down, down),
            ),
            ("던지기", "들고 공격, 위는 띄우고 아래는 내리꽂기"),
            ("연쇄 충돌", "회피 중 공격으로 적끼리"),
            (
                "아래 베기 도약",
                self.device("공중에서 아래로 밀고 공격", air, air),
            ),
            ("회피 반격", "적의 공격이 빗나간 뒤 공격하면 돌진"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 372. + j as f32 * 27.;
            self.say(name, vec2(x + 26., y), 18, thin(PALE, k), false);
            self.say(how, vec2(x + 156., y), 18, thin(PALE, 0.86 * k), false);
        }
    }
    /// 조작 안내. 터치에서는 화면의 버튼과 같은 그림으로 알려 준다.
    fn guidebook(&self, k: f32) {
        let x = self.left() + 8.;
        let wide = ((self.right() - x) * 0.5).min(440.);
        let entries = [
            (
                usize::MAX,
                "이동",
                self.device("왼쪽 원을 밀기", "왼쪽 스틱", "A / D 또는 방향키"),
            ),
            (1, BUTTONS[1], self.device("위쪽 화살표", "A", "Space")),
            (0, BUTTONS[0], self.device("검", "X", "J")),
            (
                2,
                BUTTONS[2],
                self.device(
                    "겹친 꺾쇠, 밀면 미는 쪽으로",
                    "B, 밀면 미는 쪽으로",
                    "K, 밀면 미는 쪽으로",
                ),
            ),
            (
                4,
                BUTTONS[4],
                self.device("고리와 화살표", "Y", "I / 오른쪽 마우스"),
            ),
            (3, BUTTONS[3], self.device("겹친 고리", "RT", "L")),
        ];
        for (i, (act, name, how)) in entries.into_iter().enumerate() {
            let at = vec2(x + (i % 2) as f32 * wide, 124. + (i / 2) as f32 * 58.);
            let p = at + vec2(24., 0.);
            draw_circle(p.x, p.y, 23., thin(NIGHT, 0.8 * k));
            draw_circle_lines(p.x, p.y, 23., 2., thin(BRASS, 0.8 * k));
            if act == usize::MAX {
                for d in [-1., 1.] {
                    line(
                        p + vec2(d * 15., 0.),
                        p + vec2(d * 8., -6.),
                        3.,
                        thin(WHITE, k),
                    );
                    line(
                        p + vec2(d * 15., 0.),
                        p + vec2(d * 8., 6.),
                        3.,
                        thin(WHITE, k),
                    );
                }
                diamond(p.x, p.y, 4., thin(ICE, k));
            } else {
                self.small(act, p, thin(WHITE, k));
            }
            self.say(name, at + vec2(62., -11.), 22, thin(CREAM, k), true);
            self.say(how, at + vec2(62., 14.), 19, thin(ICE, k), false);
        }
        across(
            Rect::new(x, 282., wide * 1.8, 1.6),
            thin(BRASS, 0.8 * k),
            thin(BRASS, 0.),
        );
        for (i, s) in [
            "점프를 길게 누르면 더 높이 뜹니다",
            "갈고리를 짧게 누르면 앞으로, 누르고 밀면 미는 쪽으로 나가 점점 내려갑니다",
            "돌이나 큰 적에 걸면 끌려가고, 작은 적은 끌 수 있습니다. 점프하면 줄을 놓습니다",
            "잔상을 쓰면 지나간 길을 되감고, 되감는 동안 다치지 않습니다",
            "적을 공격한 뒤에 쓰면 잔상이 적을 추격해 공격을 세 번까지 반복합니다",
        ]
        .iter()
        .enumerate()
        {
            let y = 305. + i as f32 * 29.;
            diamond(x + 5., y, 4., thin(BRASS, k));
            self.say(s, vec2(x + 22., y), 21, thin(WHITE, k), false);
        }
    }
    /// 버튼 그림을 안내의 작은 원에 맞춘다.
    pub(super) fn small(&self, act: usize, at: Vec2, c: Color) {
        let gl = unsafe { get_internal_gl() }.quad_gl;
        let s = 0.62;
        gl.push_model_matrix(
            Mat4::from_translation(at.extend(0.)) * Mat4::from_scale(vec3(s, s, 1.)),
        );
        emblem(act, Vec2::ZERO, c);
        gl.pop_model_matrix();
    }
    fn warn(&self, k: f32) {
        let x = self.width * 0.5;
        let practice = self.practice && self.parent != Title;
        self.label(
            if practice {
                "이 연습 장면만 다시 시작합니다"
            } else {
                "이 기기의 탐험 기록이 지워집니다"
            },
            vec2(x, 216.),
            26,
            thin(if practice { WHITE } else { EMBER }, k),
            false,
        );
        self.label(
            "조작과 소리 설정은 유지됩니다",
            vec2(x, 258.),
            20,
            thin(ICE, k),
            false,
        );
    }
    fn results(&self, w: &World) {
        let x = self.width * 0.5;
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
            let boss = if w.route.boss {
                "문지기 격파"
            } else {
                "선택 과제   /   문지기 격파 남음"
            };
            self.label(boss, vec2(x, 132.), 20, BRASS, false);
            let count = format!(
                "발견한 방  {} / {}     ·     쓰러진 횟수  {}",
                w.visited.count_ones(),
                PLACES.len(),
                w.route.deaths
            );
            self.label(&count, vec2(x, 229.), 21, ICE, false);
        }
        self.label("이번에 해 본 기술", vec2(x, 392.), 20, BRASS, true);
        for (j, n) in SKILLS.iter().enumerate() {
            let done = w.fight.seen & (1 << (j + 1)) != 0;
            // 두 줄로 나누고 줄마다 가운데로 모은다.
            let wide = SKILLS.len().div_ceil(2);
            let row = wide.min(SKILLS.len() - j / wide * wide);
            let p = vec2(
                x + ((j % wide) as f32 - (row - 1) as f32 * 0.5) * 138.,
                432. + (j / wide) as f32 * 38.,
            );
            let c = if done { ICE } else { GRAY };
            let half = self.measure(n, 20, false).width * 0.5;
            // 해 본 것은 색뿐 아니라 찬 마름모로도 알린다.
            draw_poly_lines(p.x - half - 14., p.y, 4, 6., 0., 1.6, c);
            if done {
                diamond(p.x - half - 14., p.y, 4., c);
            }
            self.label(n, p, 20, c, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 실제로 뜨는 화면마다의 칸. 저장이 있고 없음과 터치인지 아닌지를 모두 본다.
    fn every() -> Vec<(Page, Vec<Item>)> {
        let mut all = vec![];
        for page in [
            Title, Pause, Map, Settings, Lab, Confirm, End, Armory, Guide, Play,
        ] {
            for (saved, touch) in [(false, false), (false, true), (true, false), (true, true)] {
                all.push((page, items(page, saved, touch)));
            }
        }
        let mut learning = items(Pause, true, true);
        skippable(&mut learning);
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
        ];
        assert_eq!(all.len(), SKILLS.len());
        for m in all {
            assert_eq!(SKILLS.get(m as usize - 1), Some(&name(m)), "{m:?}");
        }
    }
    #[test]
    fn every_row_is_big_enough_for_a_thumb_and_touches_no_other() {
        // 16:9, 19.5:9, 21:9. 노치가 없을 때와 왼쪽을 가릴 때.
        for (width, left) in [(960., 54.), (1170., 54.), (1170., 108.), (1260., 120.)] {
            for (page, items) in every() {
                let n = items.len();
                let foot = items.iter().filter(|i| i.2).count();
                let rows = layout(page, n, foot, left, width);
                assert_eq!(rows.len(), n, "{page:?}");
                for (i, r) in rows.iter().enumerate() {
                    assert!(r.x >= left.min(width * 0.5 - 330.), "{page:?} {i}");
                    assert!(
                        r.right() <= width - 54. && r.bottom() <= 516.,
                        "{page:?} {i} {r:?}"
                    );
                    // 폰 높이 375pt에서 41pt.
                    assert!(
                        r.h * 375. / 540. >= 41. && r.w >= 150.,
                        "{page:?} {i} {r:?}"
                    );
                    for q in &rows[i + 1..] {
                        let hit = r.intersect(*q).is_some_and(|c| c.w > 0.5 && c.h > 0.5);
                        assert!(!hit, "{page:?} {i} {r:?} {q:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn menus_hold_only_what_they_need() {
        let names = |page, saved, touch| -> Vec<&str> {
            items(page, saved, touch)
                .into_iter()
                .map(|i| i.1)
                .filter(|s| *s != "연습실")
                .collect()
        };
        assert_eq!(names(Title, false, true), ["탐험 시작", "설정"]);
        assert_eq!(names(Title, true, true), ["이어하기", "설정", "처음부터"]);
        // 하던 것을 지우는 칸은 첫 화면에만 있다.
        let wipes = |page| {
            items(page, true, true)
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
        let (keys, touch) = (items(Settings, true, false), items(Settings, true, true));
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
            let (from, to) = (dusk(a, b, false, 54., 960.), veil(b, false, 54., 960.));
            for k in [0., 0.3, 0.7, 1.] {
                let v = from.mix(to, k);
                assert!(v.near >= 0.93 && v.far >= from.far.min(to.far) - 1e-6);
            }
        }
        let v = dusk(Play, Pause, false, 54., 960.);
        assert_eq!((v.near, v.far), (0., 0.));
    }
    #[test]
    fn a_double_tap_never_reaches_the_next_screen() {
        // 조작 안내와 지도의 돌아가기는 일시정지의 첫 화면과 겹친다.
        let back = layout(Guide, 1, 0, 54., 960.)[0];
        let home = layout(Pause, 6, 1, 54., 960.)[5];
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
            let rows = layout(Pause, 5 + foot, foot, 54., 960.);
            assert!(rows[5].y - rows[4].bottom() >= 18.);
            assert!(foot == 1 || rows[6].x - rows[5].right() >= 12.);
        }
    }
    #[test]
    fn steps_follow_what_is_on_the_screen() {
        let pause = layout(Pause, 8, 3, 54., 960.);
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
        let lab = layout(Lab, 12, 0, 54., 960.);
        assert_eq!(step(&lab, 2, 0, 1), 5);
        assert_eq!(step(&lab, 8, 0, 1), 11);
        assert_eq!(step(&lab, 10, 0, 1), 1);
        assert_eq!(step(&lab, 5, 1, 0), 3);
        let ask = layout(Confirm, 2, 0, 54., 960.);
        assert_eq!(step(&ask, 0, 1, 0), 1);
        assert_eq!(step(&ask, 0, 0, 1), 0);
        assert_eq!(step(&[], 0, 0, 1), 0);
    }
}
