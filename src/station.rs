//! 첫 접수에서 문지기까지. 안내를 읽었는지와 실제로 얻었는지는 별개다.
mod branches;
pub(crate) mod east;
pub(crate) mod pump;
use crate::{
    collision::Aabb,
    hook::{Cell, Map, Rope, Tile, TILE},
    input::Actions,
    player::Evade,
    route::{Room, Route},
    world::{Event, World},
};
pub use branches::{Finds, Place};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Chapter {
    /// 창구에서 줄을 당기기까지(`opening.rs`). 저장하지 않는다.
    Search = 0,
    // 1은 장갑을 들고 돌아오던 때의 번호다. 다른 뜻으로 다시 쓰지 않는다.
    Filed = 2,
    Dodge = 3,
    Echo = 4,
    /// 문지기 이후. 독립 연습 장면도 모든 조작을 쓴다.
    #[default]
    Hook = 5,
}
use crate::enemy::{Enemy, Kind};
use macroquad::math::{vec2, Vec2};
use Chapter::*;
pub const CHIME: f32 = 1780.;
/// 모루의 가게는 종에서 한 번 뛰어오르는 직물층, 소요는 그 아래 검표 전 거리.
pub const LOFT: std::ops::Range<i32> = 48..52;
pub const FABRIC: Vec2 = vec2(2000., 2000.);
pub const MAP_STALL: Vec2 = vec2(2180., 2160.);
/// 넓은 화면에서도 이만큼 떨어지면 보이지 않는다.
const VISTA: f32 = 900.;
pub const TRANSFER_TICKS: u8 = 150;
// 검표구 반대편에서 열차표를 뽑으면 머리 위 반출구의 빗장도 풀린다.
const PRESS_BAY: std::ops::Range<i32> = 19..34;
// 시장 입구와 발권대 사이로 한 층 내려가 인쇄기 주축을 지난다.
pub(crate) const PRESS_WELL: std::ops::Range<i32> = 24..31;
pub(crate) const PRESS_FLOOR: i32 = 60;
pub const PRESS: Vec2 = vec2(860., 2280.);
pub const OUTLET: std::ops::Range<i32> = 20..23;
pub const KNOT: Aabb = Aabb::new(1030., 1980., 120., 38.);
pub const PIPE: Aabb = Aabb::new(1460., 1720., 28., 440.);
pub const SENSOR: Aabb = Aabb::new(2310., 2152., 190., 8.);
pub const KEEPER: f32 = 3080.;
/// 문지기 앞의 끊긴 자리. 올의 갈고리를 한 번 빌려 건너면 화물칸이 와서 메운다.
pub const GAP: std::ops::Range<i32> = 64..73;
/// 올이 갈고리를 빌려주며 선 자리. 잔상을 남기는 발판과 틈 사이다.
pub const LENDER: f32 = 2500.;
/// 빌린 갈고리가 나가기 시작하는 자리와, 앞으로 톡 쏘면 기둥에 걸리는 자리.
const BORROW: f32 = 2360.;
pub const REACH: f32 = 2400.;
/// 틈 바로 앞. 여기 선 손에는 올이 다 내려오기를 기다리지 않고 쏘는 법을 알린다.
pub const BRINK: f32 = GAP.start as f32 * TILE - 60.;
/// 빗장이 열린 뒤 세는 틱과, 올이 줄을 타고 내려와 바닥에 닿을 때 남은 틱. 그 뒤로 말한다.
pub const OPENED: u16 = 240;
pub const LANDED: u16 = 150;
/// 건너편 바닥이 시작하는 칸.
const FAR: i32 = GAP.end - 1;

/// 시장 입구에서 새는 증기. 천장까지 막아 뛰어넘을 수 없고, 다치지 않으며, 회피로만 지난다.
pub const STEAM: Aabb = Aabb::new(300., 0., 26., 480.);
/// 증기 앞에서 회피를 일러 주는 나루가 선 자리.
pub const NARU: f32 = 226.;
/// 장갑을 돌려준 뒤 이어지는 세 줄이 떠 있는 틱.
pub const FILED: u16 = 330;
/// 이만큼 남았을 때 신고를 다 듣고 신호소 쪽 길이 열린다.
pub const HEARD: u16 = 20;
impl Chapter {
    /// 장갑을 들고 있던 저장(1)은 첫 장면부터 다시 본다. 잃는 것은 없다.
    pub fn read(s: &str) -> Option<Self> {
        [Search, Search, Filed, Dodge, Echo, Hook]
            .get(s.parse::<usize>().ok()?)
            .copied()
    }
    pub fn permits(self, key: usize) -> bool {
        match key {
            2 => self >= Dodge,
            3 => self >= Echo,
            4 => self == Hook,
            _ => true,
        }
    }
}
/// 신호소 발판을 내리는 시장 종의 번호.
pub fn chime() -> u8 {
    let w = World::fresh();
    let at = |b: &crate::hook::Bell| (b.at.x - CHIME).abs();
    let all = w.line.bells.iter().enumerate();
    all.min_by(|a, b| at(a.1).total_cmp(&at(b.1)))
        .map_or(0, |(i, _)| i as u8)
}
/// 줄이 몸을 올려 세우는 쪽. 빌려준 이쪽 끝이거나, 갈고리를 건 건너편이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hoist {
    Back,
    Over,
}
impl Route {
    /// 문지기가 아직 움직이지 않는가. 건너기 전과, 막 건너 숨을 고르는 동안이다.
    pub fn hushed(&self) -> bool {
        self.lending() || self.chapter == Echo && self.lent && self.news > 60
    }
    /// 올의 갈고리를 빌려 쓰는 동안. 문지기 앞의 틈을 건널 때까지다.
    pub fn lending(&self) -> bool {
        self.continuous && self.chapter == Echo && self.gate && !self.lent
    }
    /// 지금 그 조작을 쓸 수 있는가. 얻은 것과 빌린 것을 함께 본다.
    pub fn permits(&self, key: usize) -> bool {
        if key == 3 && self.continuous && !self.ability {
            return false;
        }
        self.chapter.permits(key) || key == 4 && self.lending()
    }
}
/// 화물칸이 오기 전의 끊긴 자리. 건너편 기둥은 앞으로 톡 쏘면 걸리고, 매달린 돌은 뛰어 넘는 몸을 막는다.
/// 폭과 자리는 서툰 손 60명으로 쟀다(`a_borrowed_hook_carries_a_first_hand_across`).
fn broken(map: &mut Map, open: bool) {
    let (void, block) = if open {
        (Tile::Air, Tile::Stone)
    } else {
        (Tile::Stone, Tile::Air)
    };
    for x in GAP.start..FAR {
        map.set(Cell(x, 54), void);
    }
    for (x, y) in [(GAP.end, 52), (66, 50), (67, 50)] {
        map.set(Cell(x, y), block);
        map.set(Cell(x, y + 1), block);
    }
}
const HOOK_NOTICE: u16 = 180;
const PAN_TICKS: u16 = 30;
/// 갈고리를 얻은 직후 30틱 동안 거리에서 도시 구도로 옮긴다. 안내는 그대로 남는다.
pub fn settled(r: &Route, alpha: f32) -> f32 {
    if r.chapter != Hook {
        return 0.;
    }
    let left = (f32::from(r.news) - alpha).max(0.);
    let k = ((f32::from(HOOK_NOTICE) - left) / f32::from(PAN_TICKS)).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
/// 끊긴 자리로 다가가는 동안 화면을 건너편으로 미는 몫(0~1). 폰에서 기둥이 버튼에 가리지 않는다.
/// 자리로만 정해 건너는 중에도, 돌려준 뒤에도 화면이 튀지 않는다.
pub fn lookout(r: &Route, x: f32) -> f32 {
    if r.chapter < Echo || !r.gate {
        return 0.;
    }
    let near = GAP.start as f32 * TILE;
    let ramp = |from: f32, to: f32| ((x - from) / (to - from)).clamp(0., 1.);
    let k = ramp(near - 230., near - 90.).min(1. - ramp(near + 60., near + 400.));
    k * k * (3. - 2. * k)
}
/// 승강장과 수하물선은 발견 단계와 무관하다. 출입·복구와 처음 도착이 공유한다.
fn transfer(map: &mut Map) {
    for x in 1..=20 {
        for y in 22..46 {
            let solid = y == (crate::opening::PLATFORM / TILE) as i32 && x < 16
                || y == 42 && x >= 4
                || y == 22
                || x == 20;
            map.set(Cell(x, y), if solid { Tile::Stone } else { Tile::Air });
        }
    }
    // 동쪽 환승참. 승강기의 정비단을 오르거나 서쪽 창구로 간다.
    for x in 20..=26 {
        for y in 36..=42 {
            let step = 42 - ((x - 20) / 2).min(2);
            map.set(
                Cell(x, y),
                if x == 26 || y >= step {
                    Tile::Stone
                } else {
                    Tile::Air
                },
            );
        }
    }
    // 낮은 분류로에서 바로 올라타거나 끝까지 걸어간 뒤 뛰어오른다.
    // 동쪽의 화물 회랑은 시장 처마와 연결되지 않는 독립된 층이다.
    use crate::opening::{BRIDGE_END, BRIDGE_START, DOCK, QUAY_END, QUAY_START};
    let deck = (DOCK / TILE) as i32;
    for x in 26..QUAY_START {
        for y in 30..=42 {
            let tile = if y == 30 || y >= 40 {
                Tile::Stone
            } else if y == deck && (BRIDGE_START..BRIDGE_END).contains(&x) {
                Tile::Plank
            } else {
                Tile::Air
            };
            map.set(Cell(x, y), tile);
        }
    }
    for x in QUAY_START..=QUAY_END {
        for y in 30..=deck {
            let solid = y == 30 || y == deck || x == QUAY_END;
            map.set(Cell(x, y), if solid { Tile::Stone } else { Tile::Air });
        }
    }
    for y in deck + 1..=40 {
        map.set(Cell(QUAY_START, y), Tile::Stone);
    }
    // 하역장 오른쪽은 시장으로 내려가는 지붕 보행로다. 끊어진 널을
    // 한 줄로 잇고 동쪽 마지막 한 단에서 위로 이어진다.
    for x in 42..48 {
        for y in 41..44 {
            map.set(
                Cell(x, y),
                if y == 43 || (x == 47 && y == 41) {
                    Tile::Plank
                } else {
                    Tile::Air
                },
            );
        }
    }
    // 옛 창구 앞 연습용 돌단과 가판대 위 허공의 두 칸을 비운다.
    for x in 11..13 {
        for y in 52..54 {
            map.set(Cell(x, y), Tile::Air);
        }
    }
    for x in 53..55 {
        map.set(Cell(x, 47), Tile::Air);
    }
    for x in LOFT {
        map.set(Cell(x, (FABRIC.y / TILE) as i32), Tile::Plank);
    }
    // 하역장 보와 다락 지붕 사이의 채광 틈. 창구의 통로 위는 석재 인방,
    // 아래 세 칸만 실제로 베어 걷어낼 수 있는 파손된 벽이다.
    for x in 28..37 {
        for y in 43..45 {
            map.set(Cell(x, y), Tile::Air);
        }
    }
    for y in 48..51 {
        map.set(Cell(16, y), Tile::Stone);
    }
    // 서쪽 환승벽(20열)에서 시장 쪽 처마까지 이어진 지붕. 빗장 상태에 따라 생기지 않는다.
    for x in 21..42 {
        map.set(Cell(x, 45), Tile::Stone);
    }
    // 다락과 인쇄실 바닥은 시장 종이 울리기 전부터 있다. 23열은 수하물 문과 겹친다.
    for x in 24..34 {
        map.set(Cell(x, 49), Tile::Plank);
    }
    // 시장 하역구에서 역쪽 발권대까지. 바로 아래 집수장 점검로는 관통하지 않는다.
    for x in PRESS_BAY {
        let floor = if PRESS_WELL.contains(&x) {
            PRESS_FLOOR
        } else {
            57
        };
        for y in 55..floor {
            map.set(Cell(x, y), Tile::Air);
        }
        for y in floor..=PRESS_FLOOR {
            map.set(Cell(x, y), Tile::Stone);
        }
    }
    for x in OUTLET {
        map.set(Cell(x, 54), Tile::Stone);
    }
    // 창구 뒤로 내려가는 통로. 점프로 옆 지붕에 걸리지 않는다.
    for y in 43..50 {
        map.set(Cell(4, y), Tile::Stone);
    }
}
impl World {
    /// 같은 역의 위층에서 내린다. 부서진 계단은 오른쪽으로, 아래층의 불빛은 왼쪽으로 이어진다.
    pub fn arrival() -> Self {
        let mut w = Self::story();
        w.route.opening.beat = crate::opening::Beat::Walk;
        w.route.opening.arriving = true;
        w.stand(vec2(
            crate::opening::INSIDE,
            crate::opening::PLATFORM - 200.,
        ));
        w.player.grounded = false;
        w.player.vy = 4.;
        w.line.start(&w.player);
        w
    }
    pub fn story() -> Self {
        let mut w = Self::fresh();
        w.route.continuous = true;
        w.route.chapter = Search;
        w.station();
        w.player.face = 1.;
        w.player.body.x = crate::opening::INSIDE - w.player.body.w * 0.5;
        w.line.start(&w.player);
        w
    }
    /// 첫 거리와 넓은 도시의 경계는 실제 벽이다. 되살아날 때도 같은 길을 만든다.
    pub(crate) fn station(&mut self) {
        self.route.returning = false;
        self.route.steam_help = None;
        let chapter = self.route.chapter;
        if self.route.continuous {
            self.concourse();
            return;
        }
        if chapter != Hook {
            self.enemies.clear();
            // 갈고리를 던지는 디딤돌은 갈고리를 얻은 뒤에 있다. 그 전에는 장갑이 놓인 평평한 거리다.
            for x in 18..23 {
                for y in 52..54 {
                    self.line.map.set(Cell(x, y), Tile::Air);
                }
            }
            for y in 45..54 {
                self.line.map.set(Cell(23, y), Tile::Stone);
            }
            // 창구 왼쪽의 널은 지하 길로 내려가는 옆문이다. 갈고리 없이 내려가면 올라오지 못한다.
            for x in 1..3 {
                self.line.map.set(Cell(x, 54), Tile::Stone);
            }
        }
        if chapter != Search {
            for y in 51..54 {
                self.line.map.set(Cell(16, y), Tile::Air);
            }
        }
    }
    /// 세 길 중 어느 쪽에서든 빗장을 풀면 검표구에 한 명만 선다.
    pub(super) fn staff_gate(&mut self) {
        let r = &self.route;
        if r.side_paths()
            && r.shortcut
            && !r.gate
            && !r.ability
            && r.chapter < Hook
            && self.enemies.is_empty()
        {
            let mut guard = Enemy::at(Kind::Patrol, vec2(2320., 2160.));
            guard.posted = true;
            self.enemies.push(guard);
        }
    }
    /// 같은 지도 위에 끊긴 선로를 잇는다. 거점 복구와 현장 변화가 같은 칸을 쓴다.
    fn concourse(&mut self) {
        let r = &self.route;
        let map = &mut self.line.map;
        transfer(map);
        let free = r.chapter == Hook;
        for x in 1..3 {
            map.set(Cell(x, 54), if free { Tile::Plank } else { Tile::Stone });
        }
        // 신고를 듣고 나서는 길에서 처음 벤다.
        if r.chapter > Filed {
            for y in 51..54 {
                map.set(Cell(16, y), Tile::Air);
            }
        }
        for x in 18..27 {
            for y in 52..54 {
                map.set(Cell(x, y), Tile::Air);
            }
        }
        // 선로 위를 지나는 화물칸. 원래 틈은 아래쪽 길과 이어져 있다.
        for x in 26..34 {
            map.set(Cell(x, 54), if free { Tile::Plank } else { Tile::Stone });
        }
        for x in 64..74 {
            map.set(Cell(x, 54), if free { Tile::Plank } else { Tile::Stone });
        }
        if !free {
            broken(map, r.lending());
        }
        for x in [35, 36, 53, 54] {
            for y in 48..54 {
                map.set(Cell(x, y), Tile::Air);
            }
        }
        for y in 46..54 {
            map.set(
                Cell(23, y),
                if r.chapter < Filed || (r.chapter == Filed && r.news > HEARD) {
                    Tile::Stone
                } else {
                    Tile::Air
                },
            );
            map.set(Cell(63, y), if r.gate { Tile::Air } else { Tile::Stone });
            map.set(
                Cell(80, y),
                if free && y < 51 {
                    Tile::Air
                } else {
                    Tile::Stone
                },
            );
        }
        if map.get(Cell(23, 49)) == Tile::Air {
            map.set(Cell(23, 49), Tile::Plank);
        }
        if r.bell.is_some() {
            for x in 24..30 {
                map.set(Cell(x, 52), Tile::Plank);
            }
        }
        r.paths(map);
        r.waterway(map);
        if !free {
            // 검표판을 밟아도 순찰의 준비·빈틈·쓰러진 자세를 끊지 않는다.
            self.enemies.retain(|e| e.posted && r.gate);
            if r.gate {
                let at = vec2(KEEPER, 2160.);
                self.enemies.insert(
                    0,
                    if r.ability {
                        Enemy::at(Kind::Boss, at)
                    } else {
                        Enemy::gatekeeper(at)
                    },
                );
            } else {
                self.staff_gate();
            }
        } else {
            self.enemies = self.line.dwellers();
            if r.works_open() {
                let mut watch = Enemy::at(Kind::Patrol, vec2(1140., pump::WALK));
                watch.posted = true;
                self.enemies.push(watch);
            }
        }
    }
    /// 줄로 감아올리는 동안. 틈에 빠지면 올이 이쪽 끝에 다시 세우고, 건너편 턱에 걸리면 턱 위로 올라선다.
    /// 다치지 않는다. 먼저 위로, 난간을 넘으면 옆으로 가고, 그동안 벽과 다투지 않게 자리를 바로 옮긴다.
    pub(crate) fn hoist(&mut self) -> bool {
        let Some(side) = self.route.hoist else {
            return false;
        };
        let floor = self.line.map.start.y;
        let p = &mut self.player;
        let lip = FAR as f32 * TILE;
        let (edge, high) = match side {
            Hoist::Over => (lip + 6., floor - p.body.h),
            Hoist::Back => (GAP.start as f32 * TILE - 90., floor - p.body.h - 40.),
        };
        (p.vx, p.vy, p.dash, p.grounded) = (0., 0., 0, false);
        if p.body.y != high {
            p.body.y += (high - p.body.y).clamp(-13., 13.);
        } else {
            p.body.x += (edge - p.body.x).clamp(-12., 12.);
            if p.body.x == edge {
                self.route.hoist = None;
            }
        }
        true
    }
    /// 틈을 건너 땅을 밟으면 줄이 올에게 되감기고, 화물칸이 틈을 메운다.
    pub(crate) fn give_back(&mut self) {
        let p = &mut self.player;
        let floor = self.line.map.start.y;
        if !self.route.lending() {
            return;
        }
        let ledge = self.line.anchor().is_some()
            && p.body.right() > FAR as f32 * TILE - 6.
            && p.body.bottom() > floor;
        // 빌린 줄로는 지붕에 올라 문지기를 넘어가지 못한다.
        // 그 규칙은 틈 곁에서만 본다. 멀리 시장의 뜬 돌에서 높이 뛴 몸은 끌어오지 않는다.
        let away =
            p.body.bottom() > floor + 200. || p.body.y < 46. * TILE && p.body.x >= BORROW - 200.;
        if ledge || away {
            self.route.hoist = Some(if ledge { Hoist::Over } else { Hoist::Back });
            self.line.rope = Rope::Idle;
            p.tethered = false;
            return;
        }
        if !p.grounded || p.body.x < FAR as f32 * TILE || p.body.bottom() != floor {
            return;
        }
        self.route.lent = true;
        self.route.returning = true;
        self.route.news = 150;
        self.line.rope = Rope::Idle;
        self.line.focus.cancel();
        p.tethered = false;
        self.pending = Actions::default();
        self.echo.forget();
        self.events.push(Event::Lift);
        let enemies = std::mem::take(&mut self.enemies);
        self.concourse();
        self.enemies = enemies;
    }
    pub(crate) fn lesson_input(&self, mut a: Actions) -> Actions {
        // 한 화면 안에서 당김이 끝나도 남은 고정 틱에는 조향을 넘기지 않는다.
        if self.route.continuous && self.telling() {
            if !self.awaiting_report() {
                return Actions::default();
            }
            a.attack = false;
        }
        let ch = self.route.chapter;
        if ch < Dodge {
            a.dodge = false;
            a.aim = 0;
            a.drop = false;
            a.attack &= self.player.attack_age.is_none();
        }
        if !self.route.permits(3) {
            a.echo = false;
        }
        if !ch.permits(4) && !self.lent_here() {
            a.hook = false;
            a.hook_held = false;
        } else if ch < Hook {
            // 빌린 것은 앞으로만 쏜다. 겨누는 법은 제 것을 얻고 배운다.
            a.lean = macroquad::math::Vec2::ZERO;
        }
        a
    }
    /// 빌린 갈고리를 쓸 수 있는 자리인가. 시장으로 되돌아간 몸이 줄에 끌려오지 않는다.
    pub fn lent_here(&self) -> bool {
        self.route.lending() && self.player.body.x >= BORROW
    }
    pub fn pending_transfer_here(&self) -> bool {
        let r = &self.route;
        r.side_paths()
            && (r.chapter == Dodge || (r.chapter == Echo && !r.gate && !r.ability))
            && !r.finds.transfer
            && (975. ..1340.).contains(&self.player.body.mid())
            && (2000. ..=2160.).contains(&self.player.body.bottom())
    }
    /// 신호소의 매듭을 벨 수 있는 자리인가. 발판 위에 섰거나 매듭 아래에서 뛰었다.
    pub fn at_knot(&self) -> bool {
        let p = &self.player;
        p.body.bottom() <= 2080. && (p.grounded || (p.body.mid() - KNOT.mid()).abs() < 110.)
    }
    /// 나루가 아직 말하는 중인가. 그동안은 위를 누르고 있어도 문으로 들어가지 않는다.
    pub fn awaiting_report(&self) -> bool {
        self.route.continuous && self.telling() && self.route.news == HEARD + 1
    }
    /// 사고가 일어난 것만으로는 접수되지 않는다. 일기와 창구가 같은 기록을 본다.
    pub fn report_filed(&self) -> bool {
        let r = &self.route;
        r.continuous && r.room.open() && r.chapter >= Filed && !self.telling()
    }
    pub fn telling(&self) -> bool {
        let r = &self.route;
        r.room == Room::City && r.chapter == Filed && r.news > HEARD
    }
    /// 문지기의 갈고리를 얻고도 아직 넓은 도시에 나가 보지 않았는가. 그동안은 어디서나 도시로 가는 문을 먼저 알린다.
    /// 방에서 시작하던 때의 진행도 같다. 그때는 도시가 없었으니 이 사람들도 처음 본다.
    pub fn city_waits(&self) -> bool {
        let r = &self.route;
        r.boss && r.chapter == Hook && r.rang == 0 && !r.trail.left_street()
    }
    /// 첫 거리의 벽돌이 아직 길을 막는가.
    pub fn bricked(&self) -> bool {
        self.shutter_panels().into_iter().any(|closed| closed)
    }
    pub(crate) fn shutter_panels(&self) -> [bool; 2] {
        [52, 53].map(|y| self.line.map.get(Cell(16, y)) == Tile::Brick)
    }
    /// 시장의 증기가 아직 길을 막는가.
    pub fn steamed(&self) -> bool {
        let r = &self.route;
        (r.room == Room::B || r.continuous && r.room.open()) && r.chapter <= Dodge && !r.slipped
    }
    /// 증기를 막 지난 몸이 숨을 고를 만큼 적을 뒤로 물린다.
    pub(crate) fn hold_back(&mut self) {
        for (e, x) in self.enemies.iter_mut().zip([700., 860.]) {
            e.body.x = x;
            e.home = x;
        }
    }
    /// 회피한 몸만 지난다. 한 번 지나면 증기가 멎어 돌아올 때 다시 묻지 않는다.
    pub(crate) fn steam(&mut self, was: Aabb) {
        let jet = if self.route.room.open() { PIPE } else { STEAM };
        let city_pipe = self.route.continuous
            && self.route.room == Room::City
            && self.route.chapter == Dodge
            && !self.route.slipped;
        if city_pipe {
            if !self.by_pipe() {
                self.route.news = 0;
            }
            // 접촉을 푼 직후에는 경계에 맞닿을 뿐 겹치지 않는다. 한 칸 물러나야 다시 알린다.
            if self.player.body.right() <= PIPE.x - TILE || self.player.body.bottom() < PIPE.y {
                self.route.steam_help = None;
            } else if let Some(left) = &mut self.route.steam_help {
                *left = left.saturating_sub(1);
            }
        }
        if !self.steamed() || !self.player.body.overlaps(jet) {
            return;
        }
        let p = &mut self.player;
        if p.dash > 0 && p.evade != Evade::Lunge {
            self.route.steam_help = None;
            self.route.slipped = true;
            self.route.news = 150;
            self.events.push(Event::Unlock);
            return;
        }
        if city_pipe {
            self.route.news = 0; // 막혔을 때는 올의 첫말보다 조작 안내가 우선이다.
            self.route.steam_help.get_or_insert(210);
        }
        p.body.x = if was.mid() < jet.mid() {
            jet.x - p.body.w
        } else {
            jet.right()
        };
        p.vx = 0.;
    }
    /// 배우는 거리에서 처음 몇 번은, 줄을 타고 건너가 땅을 밟으면 줄이 저절로 놓인다.
    /// 놓는 법을 모르는 손이 진자처럼 틈으로 되돌아가지 않는다.
    pub(crate) fn touch_down(&mut self) {
        let p = &mut self.player;
        let Some(at) = self.line.anchor() else {
            return;
        };
        let past = (p.body.mid() - at.x) * p.vx.signum();
        if self.route.room.open()
            && self.line.hooks <= 3
            && p.grounded
            && p.vx.abs() > 3.
            && past > 20.
            && self.line.map.nursery(at)
        {
            self.line.rope = Rope::Idle;
            p.tethered = false;
        }
    }
    /// 문지기가 비운 자리에 도시의 적이 들어선다. 쓰러진 문지기는 그림이 이어지도록 맨 앞에 그대로 두고,
    /// 화면에 드는 자리의 적은 다음에 도시를 지을 때 선다. 눈앞에서 갑자기 생기지 않는다.
    fn succeed(&mut self, fallen: Vec<Enemy>) {
        let here = self.player.body.mid();
        let coming = std::mem::take(&mut self.enemies);
        let keeper = fallen
            .into_iter()
            .filter(|e| e.kind == Kind::Boss && e.hp == 0);
        self.enemies = keeper
            .chain(
                coming
                    .into_iter()
                    .filter(|e| (e.body.mid() - here).abs() > VISTA),
            )
            .collect();
    }
    pub(crate) fn finish_report(&mut self) {
        self.route.news = HEARD;
        self.milestone();
    }
    pub(crate) fn by_pipe(&self) -> bool {
        (1230. ..PIPE.right()).contains(&self.player.body.mid())
            && self.player.body.bottom() >= PIPE.y
    }
    pub(crate) fn milestone(&mut self) {
        self.route.transfer_left = self.route.transfer_left.saturating_sub(1);
        if self.route.continuous
            && self.route.chapter == Filed
            && !self.telling()
            && !self.bricked()
        {
            self.route.unspool = self.route.unspool.saturating_add(1).min(36);
        }
        let interact = self.route.opening.engage == Some(18);
        self.discover(interact);
        self.draw_weight();
        self.service_mirror(interact);
        let pump = interact && self.at_device();
        let learn = interact && self.by_mechanic();
        let r = &mut self.route;
        let p = &self.player;
        let x = p.body.mid();
        if r.continuous && r.room.open() {
            if pump {
                r.ability = true;
                r.news = 240;
                self.events.push(Event::Unlock);
            }
            if r.chapter == Filed && r.news == HEARD {
                for y in 46..54 {
                    self.line
                        .map
                        .set(Cell(23, y), if y == 49 { Tile::Plank } else { Tile::Air });
                }
                self.events.push(Event::Lift);
            }
            if r.chapter >= Dodge
                && r.side_paths()
                && !r.finds.transfer
                && p.aim < 0
                && p.strike(self.weapon.tune(Default::default()))
                    .is_some_and(|hit| hit.overlaps(KNOT))
            {
                r.finds.transfer = true;
                r.transfer_left = TRANSFER_TICKS;
                self.events.push(Event::Lift);
                if !r.shortcut {
                    r.shortcut = true;
                    self.concourse();
                } else {
                    r.paths(&mut self.line.map);
                }
                return;
            }
            if r.chapter == Echo
                && !r.gate
                && (if r.ability {
                    self.echo.ghost.is_some_and(|g| g.body.overlaps(SENSOR))
                } else {
                    r.shortcut && p.grounded && p.body.overlaps(SENSOR)
                })
            {
                r.gate = true;
                // 회수한 표로 화물칸을 부른다. 새 여정에는 대여 조작이 없다.
                if !r.ability {
                    r.lent = true;
                }
                r.news = OPENED;
                self.events.push(Event::Unlock);
                self.concourse();
                return;
            }
            if r.chapter == Echo
                && r.gate
                && self
                    .enemies
                    .iter()
                    .any(|e| e.kind == Kind::Boss && e.hp == 0)
            {
                r.boss = true;
                r.wins |= 1 << Room::D as u16;
                self.projectiles.clear();
            }
        }
        let next = match (r.room, r.chapter) {
            (Room::City, Filed) if learn => Dodge,
            (Room::City, Dodge)
                if r.continuous
                    && r.slipped
                    && r.shortcut
                    && (self.line.bell_near(p.body).is_some()
                        // 하역대·거리·직물층 모두 귀환이다. 종의 저장과 회복은 종 앞에서만 한다.
                        || (r.bell.is_some() && p.grounded && x>=CHIME && matches!(
                           ((x/TILE).floor() as i32,p.body.bottom()),
                           (44..=47,2080.) | (48..=50,2120.) | (51..=55,2160.) | (48..=51,2000.)
                        ))) =>
            {
                Echo
            }
            (Room::City, Echo) if r.continuous && r.boss => Hook,
            (Room::B, Filed) if x >= 130. => Dodge,
            (Room::C, Dodge) if r.ability => Echo,
            (Room::D, Echo) if r.boss => Hook,
            _ => return,
        };
        r.chapter = next;
        r.news = match next {
            // 올의 첫말만 대화 시점에 시작한다.
            Dodge if learn => 90,
            Dodge => 0,
            Hook => HOOK_NOTICE,
            _ => 180,
        };
        if next == Hook && self.route.continuous {
            let fallen = std::mem::take(&mut self.enemies);
            self.station();
            self.succeed(fallen);
            // 싸우며 버틴 시간은 쉰 시간이 아니다. 이긴 자리의 땅이 곧바로 울려 몸을 띄우지 않는다.
            if let Some(ruin) = &mut self.line.ruin {
                ruin.idle = 0;
            }
            // 화물칸이 틈을 메우고 동쪽 벽이 열리는 것이 한 장에 바뀐다. 무너지는 먼지로 잇는다.
            let floor = self.line.map.start.y;
            for (x, up, k) in [(68.5, 0., 0.5), (76., 0., 0.4), (80.5, 200., 0.8)] {
                let at = vec2(x * TILE, floor - up);
                self.line.events.push(crate::hook::Event::Crash(at, k));
            }
        }
        if self.route.continuous || !matches!(next, Echo | Dodge) {
            self.events.push(Event::Unlock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        guide::{Guide, Step},
        route::Room::*,
        tuning::Tuning,
    };
    use macroquad::math::vec2;

    /// 쓰러진 문지기는 갈고리를 얻은 뒤에도 같은 자리의 그림으로 남고, 새 적은 눈앞에 생기지 않는다.
    #[test]
    fn the_keeper_falls_in_sight_and_nobody_pops_in() {
        let mut w = World::story();
        w.route.chapter = Echo;
        (w.route.gate, w.route.lent) = (true, true);
        w.station();
        let floor = w.line.map.start.y;
        w.stand(vec2(KEEPER - 90., floor));
        w.step(Default::default(), Tuning::default());
        assert!(settled(&w.route, 0.) == 0. && w.enemies[0].kind == Kind::Boss);
        w.enemies[0].hp = 0;
        w.step(Default::default(), Tuning::default());
        assert_eq!(w.route.chapter, Hook);
        assert_eq!(w.line.ruin.as_ref().map(|r| r.idle), Some(0));
        let mut was = settled(&w.route, 1.);
        assert!(was < 0.01, "{was}");
        for tick in 1..=200 {
            let e = &w.enemies[0];
            assert!(e.kind == Kind::Boss && e.hp == 0);
            let here = w.player.body.mid();
            assert!(w.enemies[1..]
                .iter()
                .all(|e| (e.body.mid() - here).abs() > 700.));
            w.step(Default::default(), Tuning::default());
            let now = settled(&w.route, 1.);
            // smoothstep의 최대 기울기는 1.5. 15틱에 절반, 30틱에 도착한다.
            assert!(now >= was && now - was <= 1.5 / 30. + 0.0001);
            if tick == 15 {
                assert!((settled(&w.route, 0.) - 0.5).abs() < 0.001);
            }
            if tick >= 30 {
                assert_eq!(settled(&w.route, 0.), 1.);
            }
            was = now;
        }
        assert!(was == 1. && w.enemies.len() > 1);
        // 도시를 다시 지으면 모두 제자리에 서고, 쓰러진 몸은 남지 않는다.
        w.station();
        assert_eq!(w.enemies.len(), w.line.dwellers().len());
    }
    #[test]
    fn mashing_through_the_first_scene_does_not_bypass_the_station() {
        let mut w = World::story();
        let mut g = Guide::default();
        g.learned = u8::MAX;
        let floor = w.line.map.start.y;
        for tick in 0..600 {
            let a = Actions {
                vertical: -1,
                aim: -1,
                dodge: true,
                hook: true,
                hook_held: true,
                echo: true,
                attack: tick > 40,
                ..Default::default()
            };
            assert_eq!(w.heed(&a, 1. / 60., false), 1. / 60.);
            w.step(a, Tuning::default());
            assert_eq!(w.player.body.bottom(), floor);
            assert_eq!((w.player.dash, w.player.aim, w.echo.uses), (0, 0, 0));
            assert!(!w.line.hanging() && !w.echo.ready());
            assert_eq!(g.step(&w), Step::Route);
        }
        assert_eq!((w.route.room, w.route.chapter), (City, Search));
        assert!(!w.route.at_gate(&w.player.body, &w.line));
    }
    #[test]
    fn street_to_gatekeeper_in_order() {
        let mut w = crate::opening::dragged();
        assert_eq!(w.route.chapter, Filed);
        w.wake();
        for _ in 0..60 {
            w.step(
                Actions {
                    vertical: -1,
                    ..Default::default()
                },
                Tuning::default(),
            );
            assert_eq!(w.route.room, City);
        }
        let mut saw_pipe = false;
        for i in 0..1100 {
            let x = w.player.body.x;
            let learn = w.by_mechanic() && x > 1300.;
            let back = w.route.bell.is_some() && !w.route.shortcut;
            let loft = back && x <= 1080.;
            let jump = loft || (360. ..410.).contains(&x) || (1660. ..1720.).contains(&x);
            let a = Actions {
                vertical: if learn && w.route.opening.engage.is_some() {
                    -1
                } else {
                    0
                },
                axis: if loft || learn {
                    0.
                } else if back {
                    -1.
                } else {
                    1.
                },
                aim: if loft { -1 } else { 0 },
                attack: loft && w.player.grounded && w.player.body.bottom() == 2080.
                    || w.route.chapter == Filed && x > 580. && w.bricked(),
                jump: jump && w.player.grounded && w.player.body.bottom() == 2160.,
                jump_held: true,
                dodge: x > 1400. && !w.route.slipped && i % 20 == 0,
                echo: x > 2370. && w.echo.ready() && w.echo.uses == 0,
                ..Default::default()
            };
            w.heed(&a, 1. / 60., false);
            w.step(a, Tuning::default());
            assert_eq!(w.route.room, City);
            assert!(!w.route.chapter.permits(4));
            saw_pipe |= w.route.chapter == Dodge && !w.route.slipped;
            if w.route.gate && w.player.body.x > 2600. {
                break;
            }
        }
        assert!(
            saw_pipe
                && w.route.shortcut
                && w.route.slipped
                && w.route.gate
                && w.route.chapter == Echo,
            "{:?} {:?} {}",
            w.route,
            w.player,
            w.echo.uses
        );
        assert_eq!(w.enemies.len(), 2);
        assert!(w.enemies[1].posted);
        assert!(!w.route.permits(3) && !w.route.lending() && w.echo.uses == 0);
        w.respawn();
        assert_eq!(w.player.body.mid(), CHIME);
        assert!(w.route.gate && w.enemies[0].kind == Kind::Boss);
        for foe in &mut w.enemies {
            foe.hp = 0;
        }
        w.step(Actions::default(), Tuning::default());
        assert!(w.route.boss && w.route.chapter.permits(4));
        w.respawn();
        assert!(w.route.chapter.permits(4));
        w.enter(City, 0.);
        assert_eq!(w.line.map.get(Cell(23, 50)), Tile::Air);
        assert_eq!(w.line.map.get(Cell(1, 54)), Tile::Stone);
        assert_eq!(w.line.map.get(Cell(32, 57)), Tile::Plank);
        assert!(!w.enemies.is_empty());
    }
    /// 접수 전에는 역을 벗어나지 않고, 접수 후에도 갈고리 없이 지하에 빠지지 않는다.
    #[test]
    fn no_escape_before_filing_or_through_the_side_shaft() {
        use crate::open_tests::Dice;
        let far = |w: &World| {
            let b = w.player.body;
            let in_press = w.route.side_paths()
                && b.x >= PRESS_BAY.start as f32 * TILE
                && b.right() <= PRESS_BAY.end as f32 * TILE;
            let limit = if !in_press {
                54
            } else if b.x >= PRESS_WELL.start as f32 * TILE
                && b.right() <= PRESS_WELL.end as f32 * TILE
            {
                PRESS_FLOOR
            } else {
                57
            };
            b.bottom() > limit as f32 * TILE + 1.
                || b.y < 45. * TILE
                || b.right()
                    > if w.route.chapter < Filed {
                        23. * TILE + 1.
                    } else {
                        80. * TILE + 1.
                    }
        };
        let leaks = |chapter: Chapter, seed: u32| {
            let mut dice = Dice(seed * 7919 + 13);
            let mut w = World::story();
            w.route.chapter = chapter;
            w.route.ability = chapter == Echo;
            w.enter(City, 0.);
            let mut a = Actions::default();
            (0..60 * 180).any(|_| {
                let mut on = |k: f32| dice.unit() < k;
                let jump = on(0.06);
                a = Actions {
                    axis: match (on(0.06), on(0.5)) {
                        (true, left) => 1. - 2. * f32::from(left),
                        _ => a.axis,
                    },
                    vertical: if on(0.3) { 1 } else { 0 },
                    aim: i8::from(on(0.3)) - i8::from(on(0.3)),
                    jump,
                    jump_held: on(0.8),
                    drop: jump && on(0.4),
                    attack: on(0.05),
                    dodge: on(0.03),
                    echo: on(0.01),
                    hook: on(0.02),
                    ..a
                };
                w.heed(&a, 1. / 60., false);
                w.step(a, Tuning::default());
                w.events.clear();
                if w.route.chapter == Hook {
                    assert!(w.route.boss && w.route.gate);
                    return false;
                }
                // 빌린 갈고리로는 매달리고, 틈에 빠지면 올이 감아올린다.
                if w.route.lending() {
                    assert!(w.route.room == City);
                    let b = w.player.body;
                    return b.bottom() > 62. * TILE
                        || b.y < 45. * TILE
                        || b.right() > 80. * TILE + 1.;
                }
                assert!(w.route.room == City && !w.line.hanging());
                far(&w)
            })
        };
        std::thread::scope(|s| {
            for chapter in [Search, Filed, Dodge, Echo] {
                s.spawn(move || {
                    for seed in 0..24 {
                        assert!(!leaks(chapter, seed), "{chapter:?} {seed}");
                    }
                });
            }
        });
        // 창구 아래 귀환문은 갈고리를 얻은 뒤에도 배수 전에는 닫혀 있다.
        for (chapter, opens) in [(Dodge, false), (Echo, false), (Hook, false), (Hook, true)] {
            let mut w = World::story();
            w.route.chapter = chapter;
            if chapter == Hook {
                w.route.slipped = true;
                w.route.bell = Some(11);
                w.route.boss = true;
                w.route.gate = true;
                w.route.finds.drained = opens;
            }
            w.enter(City, 0.);
            w.enemies.clear();
            w.stand(vec2(1.6, 54.) * TILE);
            for i in 0..60 {
                let a = Actions {
                    vertical: 1,
                    jump: i == 5,
                    drop: i == 5,
                    ..Default::default()
                };
                w.step(a, Tuning::default());
            }
            assert_eq!(far(&w), opens, "{chapter:?}");
        }
    }
    /// 이미 갇힌 채 저장된 진행은 먼 종이 아니라 창구에서 다시 선다.
    #[test]
    fn a_far_bell_rung_without_the_hook_wakes_at_the_counter() {
        for (chapter, home) in [(Echo, true), (Hook, false)] {
            let mut w = World::story();
            w.route.chapter = chapter;
            w.route.bell = Some(12);
            w.wake();
            assert_eq!(w.route.room, City);
            assert_eq!(w.player.body.mid() == w.line.map.start.x, home);
        }
    }
    /// 시장의 증기는 회피로만 지난다. 걷기, 점프, 베기로는 못 지나고, 다치지도 않고, 그동안 적도 오지 않는다.
    #[test]
    fn only_an_evade_passes_the_steam() {
        let set = || {
            let mut w = World::story();
            w.route.chapter = Filed;
            w.route.checkpoint = B;
            w.wake();
            assert!(w.steamed());
            w
        };
        for how in 0..4 {
            let mut w = set();
            let foes: Vec<_> = w.enemies.iter().map(|e| e.body.x).collect();
            for i in 0..60 * 8 {
                let a = Actions {
                    axis: 1.,
                    jump: how != 0 && i % 40 == 0,
                    jump_held: true,
                    attack: how == 2 && i % 25 == 0,
                    // 물러나는 회피와 이어 파고드는 베기로도 지나지 못한다.
                    ..Default::default()
                };
                let back = Actions {
                    dodge: i % 60 == 0,
                    attack: i % 60 == 20,
                    ..Default::default()
                };
                w.step(if how == 3 && i > 90 { back } else { a }, Tuning::default());
                assert!(w.player.body.right() <= STEAM.x, "{how} {i}");
            }
            assert_eq!((w.player.hp, w.route.chapter), (6, Dodge));
            assert!(w.enemies.iter().map(|e| e.body.x).eq(foes.iter().copied()));
        }
        // 어디에 서서 눌러도 그 회피 한 번으로 지난다.
        for x in [200., 230., 250., 271.] {
            let mut w = set();
            w.step(Actions::default(), Tuning::default());
            w.player.body.x = x;
            for i in 0..40 {
                let a = Actions {
                    axis: if i < 12 { 1. } else { 0. },
                    dodge: i == 0,
                    ..Default::default()
                };
                w.step(a, Tuning::default());
            }
            assert!(w.route.slipped && w.player.body.x > STEAM.right(), "{x}");
            // 막 지난 자리는 적과 떨어져 있다. 돌아올 때는 막지 않는다.
            let gap = w.enemies[0].body.x - w.player.body.right();
            assert!(gap > 120., "{x} {gap}");
            for _ in 0..60 * 3 {
                let a = Actions {
                    axis: -1.,
                    ..Default::default()
                };
                w.step(a, Tuning::default());
                if w.route.room == A {
                    break;
                }
            }
            assert_eq!(w.route.room, A);
            w.enter(B, 80.);
            assert!(!w.steamed());
        }
    }
    /// 문을 지난 뒤 위를 놓은 프레임에 틱이 없었어도, 다시 올리면 되돌아 나간다.
    #[test]
    fn letting_go_between_ticks_still_opens_the_door() {
        let up = Actions {
            axis: 0.2,
            vertical: -1,
            ..Default::default()
        };
        for let_go in [false, true] {
            let mut w = World::story();
            w.route.chapter = Filed;
            w.enter(A, crate::route::TO_CITY - 14.);
            let straight = Actions { axis: 0., ..up };
            for _ in 0..60 {
                w.heed(&straight, 1. / 60., false);
                w.step(straight, Tuning::default());
            }
            assert_eq!(w.route.room, A);
            if let_go {
                w.heed(&Actions::default(), 0.001, false);
            }
            for _ in 0..60 {
                w.heed(&up, 1. / 60., false);
                w.step(up, Tuning::default());
            }
            assert_eq!(w.route.room == City, let_go);
        }
    }
}
