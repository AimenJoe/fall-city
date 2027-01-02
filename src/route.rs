use crate::{
    collision::Aabb,
    combat::Weapon,
    enemy::{Enemy, Kind},
    ground::Ground,
    hook::{Cell, Map, Stage, TILE},
    input::Actions,
    player::Player,
    tuning::Tuning,
    world::{Event, World, TERRAIN},
};
use macroquad::math::{vec2, Vec2};
pub const PAD: Aabb = Aabb::new(300., 480., 180., 6.);
/// 종탑에 들어와 종을 등지고 서는 자리.
pub const BELFRY_DOOR: f32 = 190.;
/// 종에서 문까지는 열린 동안 달려서 닿지 못하고, 잔상이 대신 쳐야 닿는다.
pub const BELL: Aabb = Aabb::new(124., 404., 34., 62.);
pub const LATCH: Aabb = Aabb::new(555., 365., 72., 18.);
pub const GATE: Aabb = Aabb::new(674., 0., 16., 480.);
const GATED: [Aabb; 4] = [TERRAIN[0], TERRAIN[1], TERRAIN[2], GATE];
#[derive(Default, Copy, Clone, PartialEq, Debug)]
#[repr(u8)]
pub enum Room {
    #[default]
    Arena,
    Lab,
    A,
    B,
    C,
    D,
    E,
    Drill,
    F,
    /// 문 없이 이어진 큰 도시(docs/decisions/0014-open-city.md).
    City,
}
use Room::*;
/// 도시에서 가 본 곳. 네 칸 네모 하나가 한 비트다.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Trail(pub [u64; Trail::ROWS]);
impl Trail {
    pub const STEP: i32 = 4;
    pub const COLS: i32 = 60;
    pub const ROWS: usize = 20;
    /// 한 줄에 쓰는 비트 모두.
    pub const ALL: u64 = (1 << Self::COLS) - 1;
    pub fn been(&self, c: Cell) -> bool {
        let (x, y) = (c.0.max(0) / Self::STEP, c.1.max(0) / Self::STEP);
        self.0.get(y as usize).is_some_and(|r| r & (1 << x) != 0)
    }
    /// 이 칸에 섰을 때 화면에 보이는 만큼을 가 본 곳으로 적는다.
    pub fn walk(&mut self, c: Cell) {
        let near = |v: i32, d: i32, most: i32| {
            (v - d).max(0) / Self::STEP..=((v + d) / Self::STEP).min(most - 1)
        };
        let row = near(c.0, 11, Self::COLS).fold(0, |r, x| r | 1u64 << x);
        for y in near(c.1, 6, Self::ROWS as i32) {
            self.0[y as usize] |= row;
        }
    }
    /// 첫 거리를 벗어나 봤는가. 거리의 끝에 서도 화면에 보여 적히는 곳은 9칸째 네모 앞, 10~14줄까지다.
    pub fn left_street(&self) -> bool {
        let street = |y: usize| if (10..15).contains(&y) { 0x1ff } else { 0 };
        self.0.iter().enumerate().any(|(y, r)| r & !street(y) != 0)
    }
    pub fn count(&self) -> u32 {
        self.0.iter().map(|r| r.count_ones()).sum()
    }
}
#[derive(Default, Clone, Debug)]
pub struct Route {
    pub continuous: bool,
    /// 검표 후 화물칸이 들어왔다. 도보와 실제 대여 종료 모두 포함한다.
    pub lent: bool,
    /// 실제 대여가 끝난 순간의 발화. 도보 검표나 이어하기에서는 발생하지 않는다.
    pub returning: bool,
    /// 줄로 감아올리는 중이면 어느 쪽 끝인가.
    pub hoist: Option<crate::station::Hoist>,
    pub chapter: crate::station::Chapter,
    /// 첫 장면의 어디까지 왔는가. 끝나면 읽지 않고, 저장하지 않는다.
    pub opening: crate::opening::Opening,
    pub news: u16,
    /// 시장의 증기를 회피로 지났다. 그 뒤로는 새지 않는다.
    pub slipped: bool,
    /// 증기 앞 한 번의 막힘. None은 접근 전, Some(0)은 같은 자리에서 안내가 끝난 뒤.
    pub steam_help: Option<u8>,
    /// 첫 덧문이 열린 뒤 줄이 풀리는 시간. 모양만 바꾸므로 저장하지 않는다.
    pub unspool: u8,
    /// 막 뒤집힌 환승표. 읽은 사실은 Finds만 저장한다.
    pub transfer_left: u8,
    pub finds: crate::station::Finds,
    pub room: Room,
    pub ability: bool,
    pub shortcut: bool,
    pub reward: bool,
    pub boss: bool,
    /// 종탑의 문을 한 번이라도 지났다. 그 뒤로는 늘 열려 있다.
    pub gate: bool,
    /// 문이 닫히기까지 남은 틱.
    pub chime: u8,
    /// 이 방에 들어와 종을 친 적이 있다.
    pub rung: bool,
    /// 마지막으로 종을 울린 것이 잔상인가.
    by_echo: bool,
    pub wins: u16,
    pub deaths: u32,
    pub lifts: u32,
    pub speed: f32,
    pub apex: f32,
    pub impact: f32,
    /// 바닥의 바람을 이미 탔다. 바람이 없는 땅에 서면 다시 탈 수 있다.
    pub spent: bool,
    /// 방에 내릴 때 바로 곁의 문 쪽으로 누르고 있던 방향. 한 번 뗄 때까지 그 문을 받지 않는다.
    held: f32,
    pub checkpoint: Room,
    /// 도시에서 마지막으로 닿은 종. 쓰러지면 그 곁에서 다시 선다.
    pub bell: Option<u8>,
    /// 한 번이라도 울린 종의 비트. 아직 안 간 종을 가리키는 화살표와 지도가 읽는다.
    pub rang: u32,
    /// 도시에서 가 본 곳. 지도가 읽는다.
    pub trail: Trail,
    /// 지금 종 곁에 있다. 떠났다가 다시 와야 체력이 또 찬다.
    at_bell: bool,
    /// 위로 난 문을 막 지나왔다. 위를 놓을 때까지 그 문을 다시 받지 않는다.
    risen: bool,
    pub notice: u8,
    pub unlock_tick: u64,
    pub return_tick: u64,
    pub beacon_tick: u64,
    /// 추와 수면을 움직이는 동안만 쓴다. 복원 시 배수가 끝난 모습이다.
    pub sluice_tick: Option<u64>,
    /// 발권 롤러의 시작 시각만 기억한다. 재접속은 이미 배출된 표를 보여준다.
    pub press_tick: Option<u64>,
    pub service: crate::station::east::Service,
}
/// 방 하나의 내용. 새 방은 `Room`에 이름을 더하고 `Room::spec`에 한 갈래를 채운다.
pub struct Spec {
    /// 이기기 전까지 서 있는 적.
    foes: &'static [(Kind, f32)],
    /// 아래에서 뚫고 올라서는 발판.
    ledge: Option<Aabb>,
    /// 능력을 얻으면 튀어 오르는 바닥이 있다.
    pad: bool,
    /// 들어서면 거점이 된다.
    refuge: bool,
    /// 위에서부터 먼저 맞는 문으로 나간다.
    exits: &'static [Exit],
}
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
    /// 발판 왼쪽 끝.
    Upper,
    /// 방 가운데로 난 문. 앞에 서서 위를 누르고 있으면 들어간다.
    Gate(f32),
}
#[derive(Clone, Copy, PartialEq)]
enum Need {
    Nothing,
    Ability,
    Shortcut,
    /// 지름길을 열고 관측등까지 켰다.
    Beacon,
}
struct Exit {
    side: Side,
    need: Need,
    to: Room,
    /// 다음 방에 서는 자리.
    at: f32,
}
const fn exit(side: Side, need: Need, to: Room, at: f32) -> Exit {
    Exit { side, need, to, at }
}
const WEST: f32 = 80.;
const EAST: f32 = 850.;
/// 거점에서 다시 서는 자리.
const REST: f32 = 140.;
/// 회랑에서 도시로 나가는 문과, 도시에서 회랑으로 돌아오는 문의 가운데.
pub const TO_CITY: f32 = 620.;
pub const TO_HALL: f32 = 220.;
/// 문 앞으로 치는 너비의 절반.
const STEP: f32 = 34.;
/// 이보다 느리면 문 앞에 멈춰 선 것으로 본다. 위로 민 엄지가 조금 기울면 이만큼은 흐른다.
pub const STROLL: f32 = 2.5;
const HIGH: Aabb = Aabb::new(185., 290., 385., 12.);
const EMPTY: Spec = Spec {
    foes: &[],
    ledge: None,
    pad: false,
    refuge: false,
    exits: &[],
};
impl Room {
    /// 한 화면을 넘어 이어진 방인가. 땅은 칸 지도가 주고 카메라가 따라간다.
    pub fn open(self) -> bool {
        self == City
    }
    pub const fn spec(self) -> Spec {
        use Need::*;
        use Side::*;
        match self {
            Arena => EMPTY,
            Lab => Spec {
                ledge: Some(HIGH),
                pad: true,
                ..EMPTY
            },
            Drill => Spec {
                ledge: Some(Aabb::new(350., 390., 260., 10.)),
                ..EMPTY
            },
            A => Spec {
                ledge: Some(HIGH),
                pad: true,
                exits: const {
                    &[
                        exit(Upper, Shortcut, E, 360.),
                        exit(Left, Shortcut, D, REST),
                        exit(Right, Nothing, B, WEST),
                        exit(Gate(TO_CITY), Nothing, City, TO_HALL - 14.),
                    ]
                },
                ..EMPTY
            },
            B => Spec {
                foes: &[(Kind::Patrol, 460.), (Kind::Leaper, 760.)],
                refuge: true,
                exits: const { &[exit(Left, Nothing, A, EAST), exit(Right, Nothing, C, WEST)] },
                ..EMPTY
            },
            C => Spec {
                foes: &[(Kind::Flyer, 770.)],
                ledge: Some(Aabb::new(265., 320., 260., 12.)),
                pad: true,
                exits: const {
                    &[
                        exit(Left, Nothing, B, EAST),
                        exit(Right, Ability, F, BELFRY_DOOR),
                    ]
                },
                ..EMPTY
            },
            F => Spec {
                exits: const { &[exit(Left, Nothing, C, EAST), exit(Right, Nothing, D, REST)] },
                ..EMPTY
            },
            D => Spec {
                foes: &[(Kind::Boss, 640.)],
                ledge: Some(HIGH),
                pad: true,
                refuge: true,
                exits: const { &[exit(Upper, Nothing, A, REST), exit(Left, Nothing, F, EAST)] },
            },
            City => Spec {
                refuge: true,
                exits: const { &[exit(Gate(TO_HALL), Nothing, A, TO_CITY - 14.)] },
                ..EMPTY
            },
            E => Spec {
                refuge: true,
                exits: const { &[exit(Left, Beacon, A, REST)] },
                ..EMPTY
            },
        }
    }
}
impl Route {
    /// 들어온 쪽으로 아직 밀고 있어 문이 열리지 않는가.
    pub fn grips(&self) -> bool {
        self.held != 0.
    }
    pub fn new(room: Room) -> Self {
        Self {
            room,
            ability: room == Lab,
            checkpoint: if room == Lab { Lab } else { A },
            ..Self::default()
        }
    }
    /// 이 방의 땅. 큰 도시는 칸 지도가 곧 땅이다.
    pub fn ground<'a>(&self, map: &'a Map) -> &'a dyn Ground {
        if self.room.open() {
            map
        } else if self.room == F && !self.gate && self.chime == 0 {
            &GATED
        } else {
            &TERRAIN
        }
    }
    /// 위로 난 문 앞에 서 있는가.
    pub fn at_gate(&self, b: &Aabb, line: &Stage) -> bool {
        // 도시에서는 문 위아래로도 다른 땅이 있다.
        let level = !self.room.open() || (b.bottom() - line.map.start.y).abs() < 60.;
        let near = |e: &Exit| matches!(e.side, Side::Gate(g) if (b.mid() - g).abs() < STEP);
        !(self.continuous && self.room.open())
            && self.chapter >= crate::station::Chapter::Filed
            && level
            && self.room.spec().exits.iter().any(near)
    }
    pub fn can_enter(&self, b: &Aabb, line: &Stage) -> bool {
        self.at_gate(b, line)
            && self.room.spec().exits.iter().any(|e| {
                matches!(e.side,Side::Gate(x) if (b.mid()-x).abs()<STEP) && self.meets(e.need)
            })
    }
    /// 문으로 들어온 뒤에는 위를 한 번 놓아야 되돌아간다.
    pub fn gate_armed(&self) -> bool {
        !self.risen
    }
    /// 위를 놓았는가. 틱이 돌지 않은 짧은 프레임에 놓고 다시 올려도 놓은 것으로 친다.
    pub fn rest_look(&mut self, vertical: i8) {
        self.risen &= vertical < 0;
    }
    pub fn active(&self) -> bool {
        self.room != Arena
    }
    pub fn pad(&self) -> bool {
        self.room.spec().pad
    }
    pub fn ledge(&self) -> Option<Aabb> {
        self.room.spec().ledge
    }
    fn meets(&self, need: Need) -> bool {
        match need {
            Need::Nothing => true,
            Need::Ability => self.ability,
            Need::Shortcut => self.shortcut,
            Need::Beacon => self.shortcut && self.reward,
        }
    }
}
/// 종이 `n`틱 뒤에 울리면 문은 이만큼 뒤에 닫힌다.
fn gate_shuts(n: usize) -> usize {
    n + Tuning::default().gate as usize
}
/// 회피 없이 오른쪽으로 달리기만 해서 `ticks`틱 안에 문턱에 닿는가. 안내가 지킬 수 있는 말만 하게 한다.
/// 하던 공격이 끝날 때까지는 느리므로 무기의 수치로 센다.
fn runs_to_gate(mut p: Player, weapon: Weapon, ticks: usize) -> bool {
    let t = weapon.tune(Tuning::default());
    let run = Actions {
        axis: 1.,
        ..Default::default()
    };
    (0..ticks).any(|_| {
        p.tick(run, t, &TERRAIN);
        p.body.right() > GATE.x
    })
}
impl World {
    pub(crate) fn enter(&mut self, room: Room, x: f32) {
        self.route.service = Default::default();
        self.line = if room.open() {
            Stage::city()
        } else {
            Stage::street()
        };
        self.echo = Default::default();
        self.tow = Default::default();
        self.fight.timer = 0;
        self.visited |= 1 << room as u16;
        let r = &mut self.route;
        r.room = room;
        r.news = 0;
        r.steam_help = None;
        r.notice = 0;
        r.spent = false;
        r.held = 0.;
        r.chime = 0;
        r.rung = false;
        r.by_echo = false;
        r.risen = true;
        r.at_bell = false;
        // 수직로에 있다면 문을 이미 지난 것이다. 문이 없던 때의 저장도 여기서 맞는다.
        r.gate |= room == D;
        self.pending = Actions::default();
        self.freeze = 0;
        self.projectiles.clear();
        self.enemies.clear();
        let hp = self.player.hp;
        self.player = Player::new();
        self.player.body.x = x;
        self.player.face = if x > 500. { -1. } else { 1. };
        self.player.hp = hp;
        if r.checkpoint != room && room.spec().refuge {
            r.checkpoint = room;
            self.player.hp = 6;
            r.notice = 90;
        }
        if r.wins & (1 << room as u16) == 0 {
            self.enemies = Enemy::squad(room.spec().foes);
            if room.open() {
                self.enemies = self.line.dwellers();
            }
            if self.steamed() {
                self.hold_back();
            }
        }
        if room.open() {
            self.player.face = 1.;
            self.stand(self.line.map.start);
            if self.route.continuous
                || self.route.chapter != crate::station::Chapter::Hook
                || self.route.boss
            {
                self.station();
            }
            for (i, b) in self.line.bells.iter_mut().enumerate() {
                b.rung = self.route.rang & (1 << i) != 0;
            }
        }
        self.line.sync(
            &self.player,
            &self.enemies,
            &self.route,
            self.weapon,
            self.weapon.tune(Tuning::default()),
        );
        self.line.hero.was = self.line.hero.at;
    }
    /// 발을 `foot`에 놓는다.
    pub(crate) fn stand(&mut self, foot: Vec2) {
        let b = &mut self.player.body;
        (b.x, b.y) = (foot.x - b.w * 0.5, foot.y - b.h);
    }
    /// 방에 막 내렸을 때 부른다. 누르던 방향의 문이 가까운 쪽이면 떼기 전까지 닫아 둔다.
    /// 그러지 않으면 0.5초 만에 왔던 길로 되돌아간다.
    pub fn land(&mut self, axis: f32) {
        let near = if self.player.body.mid() < 480. {
            -1.
        } else {
            1.
        };
        self.route.held = if axis * near > 0. { near } else { 0. };
    }
    pub fn respawn(&mut self) {
        self.route.deaths += 1;
        self.wake();
    }
    /// 체크포인트에서 다시 선다. 이어하기도 되살아날 때와 같은 규칙을 쓴다.
    pub fn wake(&mut self) {
        self.player.hp = 6;
        self.enter(self.route.checkpoint, REST);
        self.route.notice = 90;
        // 갈고리를 얻기 전에 닿은 먼 종에서는 돌아올 길이 없다. 창구에서 다시 선다.
        let bell = self.route.bell.map(usize::from);
        let bell = bell.filter(|&i| {
            self.route.chapter.permits(4)
                || self.route.continuous
                    && self
                        .line
                        .bells
                        .get(i)
                        .is_some_and(|b| (b.at.x - crate::station::CHIME).abs() < 1.)
        });
        if let Some(b) = bell.and_then(|i| self.line.bells.get_mut(i)) {
            b.rung = true;
            self.route.at_bell = true;
            let foot = b.at + vec2(0., TILE * 0.5);
            self.stand(foot);
            self.line.start(&self.player);
        }
    }
    /// 종탑. 지금의 나와 잔상 누구의 검이든 종을 울린다.
    pub fn toll(&mut self, t: Tuning) {
        let ghost = self.echo.ghost.and_then(|g| g.hit);
        let r = &mut self.route;
        if r.room != F || r.gate {
            return;
        }
        if self.player.aim > 0
            && !self.player.grounded
            && self.player.strike(t).is_some_and(|b| b.overlaps(LATCH))
        {
            r.gate = true;
            self.events.push(Event::Unlock);
            return;
        }
        // 문턱에 들어선 순간 열어 두어 몸 위로 닫히지 않는다.
        if self.player.body.right() > GATE.x {
            r.gate = true;
            self.events.push(Event::Unlock);
            return;
        }
        r.chime = r.chime.saturating_sub(1);
        let hit = |h: Aabb| h.overlaps(BELL);
        let by_echo = ghost.is_some_and(hit);
        if self.player.strike(t).is_some_and(hit) || by_echo {
            // 한 번 휘두르는 동안에는 한 번만 울린다.
            if r.chime.saturating_add(t.active) < t.gate {
                self.events.push(Event::Lift);
            }
            r.chime = t.gate;
            r.rung = true;
            r.by_echo = by_echo;
        }
    }
    /// 잔상이 종을 칠 예정이거나 방금 쳐서, 지금 문으로 달리면 닫히기 전에 닿는가.
    pub fn echo_opens(&self) -> bool {
        if self.echo.rewind().is_some() {
            return self.reaches_gate(self.echo.landing(BELL));
        }
        let r = &self.route;
        let rung = (r.by_echo && r.chime > 0).then_some(r.chime as usize);
        let open = self.echo.last_strike(BELL).map(gate_shuts).or(rung);
        open.is_some_and(|n| runs_to_gate(self.player.clone(), self.weapon, n))
    }
    /// 지금 잔상을 쓰고 곧장 달리면 문이 닫히기 전에 닿는가.
    pub fn echo_would_open(&self) -> bool {
        self.reaches_gate(self.echo.next_strike(BELL))
    }
    fn reaches_gate(&self, landing: Option<(crate::echo::Pose, usize)>) -> bool {
        landing.is_some_and(|(pose, n)| {
            let mut p = self.player.clone();
            p.resume_pose(&pose);
            // 누른 다음 틱부터 달린다고 친다.
            runs_to_gate(p, self.weapon, gate_shuts(n) - 1)
        })
    }
    /// 도시의 종. 닿으면 울리고, 체력이 차고, 쓰러졌을 때 다시 서는 자리가 된다.
    fn refuge(&mut self) {
        let at = Cell::at(vec2(self.player.body.mid(), self.player.body.y));
        self.route.trail.walk(at);
        let near = self.line.bell_near(self.player.body);
        let r = &mut self.route;
        // 떨어진 돌이나 폭발이 울린 종도 울린 것이다.
        for (k, b) in self.line.bells.iter().enumerate() {
            r.rang |= u32::from(b.rung) << k;
        }
        let came = !std::mem::replace(&mut r.at_bell, near.is_some());
        let Some(i) = near else {
            return;
        };
        let fresh = r.bell != Some(i as u8);
        if fresh || came && self.player.hp < 6 {
            if fresh && r.continuous && r.bell.is_none() {
                for x in 24..30 {
                    self.line.map.set(Cell(x, 52), crate::hook::Tile::Plank);
                }
                self.events.push(Event::Lift);
            }
            r.bell = Some(i as u8);
            if fresh {
                r.paths(&mut self.line.map);
            }
            r.checkpoint = r.room;
            r.notice = 90;
            self.player.hp = 6;
            // 울렸던 종도 쉬게 해 줄 때는 다시 울린다.
            self.line.bells[i].rung = false;
        }
        self.route.rang |= 1 << i;
        self.line.toll(i);
    }
    pub fn surface(&mut self, t: Tuning, before: f32) {
        let r = &mut self.route;
        let p = &mut self.player;
        r.notice = r.notice.saturating_sub(1);
        if let Some(s) = r.ledge() {
            if before <= s.y
                && p.body.bottom() >= s.y
                && p.body.x < s.right()
                && p.body.right() > s.x
                && p.vy >= 0.
            {
                p.body.y = s.y - p.body.h;
                p.grounded = true;
                p.jumping = false;
                p.vy = 0.;
            }
        }
        let over = (PAD.x..=PAD.right()).contains(&p.body.mid());
        if p.grounded && (!over || p.body.bottom() < 480.) {
            r.spent = false;
        }
        if p.grounded
            && p.body.bottom() == 480.
            && r.pad()
            && r.ability
            && before < 480.
            && p.impact > 0.
            && !r.spent
            && p.dash == 0
            && over
        {
            r.impact = p.impact.max(0.);
            r.speed = (t.launch
                + if t.variable {
                    (r.impact - 1.).max(0.) * 0.18
                } else {
                    0.
                })
            .min(18.);
            p.lift(r.speed);
            r.lifts += 1;
            r.spent = true;
            r.apex = 0.;
            self.events.push(Event::Lift);
        }
        if p.rising {
            r.apex = r.apex.max(480. - p.body.bottom());
        }
    }
    pub fn travel(&mut self, a: Actions, steer: f32) {
        if self.route.room.open() {
            self.refuge();
            if self.route.continuous {
                if !self.awaiting_report() {
                    self.route.news = self.route.news.saturating_sub(1);
                }
                self.route.returning &= self.route.news > 0;
                self.house_falls();
                self.milestone();
                return;
            }
        }
        let p = &self.player;
        let x = p.body.mid();
        let raised =
            p.grounded && (p.look() < 0. || a.use_near == Some(crate::opening::Target::Door));
        let gate = raised && self.route.at_gate(&p.body, &self.line);
        let r = &mut self.route;
        if !self.enemies.is_empty()
            && self.enemies.iter().all(|e| e.hp == 0)
            && r.wins & (1 << r.room as u16) == 0
        {
            r.wins |= 1 << r.room as u16;
            self.projectiles.clear();
            r.boss |= r.room == D;
            self.events.push(Event::Win);
        }
        if r.room == C && !r.ability && x >= 226. {
            r.unlock_tick = self.ticks;
            r.ability = true;
            r.checkpoint = C;
            r.notice = 90;
            self.player.hp = 6;
            self.events.push(Event::Unlock);
        }
        self.route.news = self.route.news.saturating_sub(1);
        self.milestone();
        let r = &mut self.route;
        let upper =
            self.player.grounded && self.player.body.bottom() == 290. && x < 290. && a.axis < 0.;
        if steer * r.held <= 0. {
            r.held = 0.;
        }
        // 오래 올려다본 때에만 들어간다. 위로 겨누려고 잠깐 민 스틱은 문을 열지 않는다.
        // 문 앞을 달려 지나거나 뛰는 동안에는 세던 것을 처음으로 돌린다. 잠그지는 않는다. 조금 기운 엄지나,
        // 달려와 떼지 않고 위로 돌린 엄지도 멈춰 서면 그때부터 센다.
        let telling = self.telling();
        let r = &mut self.route;
        r.rest_look(a.vertical);
        let p = &mut self.player;
        // 나루의 말이 끝날 때까지도 세지 않는다. 계속 누르고 있던 손은 말이 끝나면 그대로 들어간다.
        let passing = telling || !p.grounded || steer.abs() > 0.5 || p.vx.abs() > STROLL;
        if passing && r.at_gate(&p.body, &self.line) {
            p.look_ticks = 0;
        }
        let up = raised && !r.risen && !passing;
        let left = x <= 22. && a.axis < 0. && r.held == 0.;
        let right = x >= 938. && a.axis > 0. && r.held == 0.;
        let from = r.room;
        // 먼저 켜고 나서야 나갈 수 있다. 문보다 앞서 본다.
        if from == E && x < 110. && !r.reward {
            r.beacon_tick = self.ticks;
            r.reward = true;
            self.events.push(Event::Unlock);
            // 바로 옆이 나가는 문이다. 등을 켜러 온 걸음 그대로 나가지 않게 한다.
            self.land(steer);
            return;
        }
        if from == E && right {
            self.cleared = true;
            self.events.push(Event::Win);
            return;
        }
        let door = from.spec().exits.iter().find(|e| {
            let at = match e.side {
                Side::Left => left,
                Side::Right => right,
                Side::Upper => upper && (from != D || r.chapter == crate::station::Chapter::Hook),
                Side::Gate(_) => up && gate,
            };
            at && r.meets(e.need)
        });
        let Some(door) = door else {
            return;
        };
        // 수직로 위의 문은 회랑으로 돌아가는 지름길을 연다.
        let opens = from == D && door.side == Side::Upper;
        if opens {
            r.shortcut = true;
            if r.return_tick == 0 {
                r.return_tick = self.ticks;
            }
            self.events.push(Event::Unlock);
        }
        let home = from == E && door.to == A;
        if opens || home {
            r.checkpoint = A;
        }
        self.enter(door.to, door.at);
        if opens {
            self.route.notice = 100;
        } else if home {
            self.route.notice = 90;
        }
        self.land(steer);
    }
}
/// 시험이 종탑을 지나는 길. 문까지 갔다가 돌아와 종을 치고, 잔상으로 문 앞에 돌아간다.
#[cfg(test)]
pub fn cross(w: &mut World, mut seen: impl FnMut(&World)) {
    assert_eq!(w.route.room, F);
    let mut struck = false;
    for _ in 0..900 {
        let x = w.player.body.x;
        let ready = w.echo.ready();
        let near = x < BELL.right() + 30.;
        let mut a = Actions::default();
        if w.route.gate || w.echo.uses > 0 || !ready {
            a.axis = 1.;
        } else if w.route.chime > 0 {
            a.echo = true;
        } else if !near {
            a.axis = -1.;
        } else if !struck {
            a.attack = true;
            struck = true;
        }
        w.step(a, Tuning::default());
        seen(w);
        if w.route.room == D {
            return;
        }
    }
    panic!("stuck in the belfry {:?} {:?}", w.route, w.player);
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;
    fn descend(w: &mut World) {
        drive(w, 1., false, |w| w.route.room == F);
        cross(w, |_| {});
    }
    fn drive(w: &mut World, x: f32, v: bool, done: impl Fn(&World) -> bool) {
        for _ in 0..840 {
            w.step(
                Actions {
                    axis: x,
                    jump: v && w.player.body.x >= 320. && w.player.grounded,
                    ..Default::default()
                },
                Tuning::default(),
            );
            if done(w) {
                return;
            }
        }
        panic!("stalled {:?} {:?}", w.route, w.player);
    }
    #[test]
    fn route_from_inputs_and_optional_reward() {
        for reward in [false, true] {
            let mut w = World::new(Scene::Explore);
            drive(&mut w, -1., false, |w| w.player.body.x == 0.);
            assert_eq!(w.route.room, A);
            drive(&mut w, 1., false, |w| w.route.room == B);
            drive(&mut w, 1., false, |w| w.route.room == C);
            assert!(!w.route.ability);
            descend(&mut w);
            assert!(w.route.ability);
            for room in [A, E] {
                drive(&mut w, 1., true, |w| w.player.rising);
                drive(&mut w, 0., false, |w| w.player.grounded);
                assert_eq!(w.player.body.bottom(), 290.);
                drive(&mut w, -1., false, |w| w.route.room == room);
            }
            if reward {
                drive(&mut w, -1., false, |w| w.route.reward);
            }
            drive(&mut w, 1., false, |w| w.cleared);
            assert_eq!(w.route.reward, reward);
            assert_eq!(w.route.deaths, 0);
            assert_eq!(w.route.lifts, 2);
            assert!(w.route.shortcut);
        }
    }
    /// 표에 적은 문만 따라가도 모든 방에 닿고, 내리는 자리는 어느 문턱에도 걸리지 않는다.
    #[test]
    fn every_door_leads_somewhere_safe() {
        let mut seen = vec![A];
        let mut next = 0;
        while let Some(&room) = seen.get(next) {
            next += 1;
            for e in room.spec().exits {
                let mid = e.at + Player::new().body.w / 2.;
                assert!((23.0..937.).contains(&mid), "{room:?} -> {:?}", e.to);
                if !seen.contains(&e.to) {
                    seen.push(e.to);
                }
            }
            for (kind, x) in room.spec().foes {
                assert!(
                    *x > 0. && x + kind.spec().size.0 < 960.,
                    "{room:?} {kind:?}"
                );
            }
        }
        assert_eq!(seen.len(), 7, "{seen:?}");
    }
    /// 왼쪽을 누른 채 방에 내리면 곁의 왼쪽 문은 한 번 뗄 때까지 열리지 않는다.
    #[test]
    fn arriving_with_the_door_held_waits_for_a_release() {
        let hold = |w: &mut World, room: Room| {
            for _ in 0..600 {
                w.step(
                    Actions {
                        axis: -1.,
                        ..Default::default()
                    },
                    Tuning::default(),
                );
                assert_eq!(w.route.room, room);
            }
            assert_eq!(w.player.body.x, 0.);
        };
        let mut w = World::new(Scene::Explore);
        descend(&mut w);
        drive(&mut w, 1., true, |w| w.player.rising);
        drive(&mut w, 0., false, |w| w.player.grounded);
        // 지름길을 연 회랑, 회랑 왼쪽 문으로 간 수직로에서 모두 멈춘다.
        drive(&mut w, -1., false, |w| w.route.room == A);
        hold(&mut w, A);
        assert_eq!(w.route.checkpoint, A);
        w.step(Actions::default(), Tuning::default());
        drive(&mut w, -1., false, |w| w.route.room == D);
        hold(&mut w, D);
        // 되살아날 때도 같다.
        w.player.hp = 0;
        hold(&mut w, D);
        assert_eq!(w.route.deaths, 1);
        // 떼었다 누르면 지나가고, 먼 쪽 문에 내렸을 때는 누른 채로 방을 가로지른다.
        w.step(Actions::default(), Tuning::default());
        for room in [F, C, B, A] {
            drive(&mut w, -1., false, |w| w.route.room == room);
        }
    }
    #[test]
    fn beacon_can_return_to_the_market_without_erasing_moves() {
        let mut w = World::new(Scene::Explore);
        w.route.ability = true;
        w.route.shortcut = true;
        w.fight.seen = 64;
        w.enter(E, 140.);
        drive(&mut w, -1., false, |w| w.route.reward);
        // 켜러 온 걸음 그대로는 머물고, 한 번 뗐다 다시 가면 회랑이다.
        for _ in 0..300 {
            w.step(
                Actions {
                    axis: -1.,
                    ..Default::default()
                },
                Tuning::default(),
            );
            assert_eq!((w.route.room, w.route.checkpoint), (E, E));
        }
        w.step(Actions::default(), Tuning::default());
        drive(&mut w, -1., false, |w| w.route.room == A);
        assert_eq!(w.route.checkpoint, A);
        drive(&mut w, 1., false, |w| w.route.room == B);
        w.respawn();
        assert_eq!(w.fight.seen, 64);
        assert!(w.route.reward);
    }
    #[test]
    fn two_curves_minimum_and_swept_landing() {
        for variable in [false, true] {
            let mut rises = vec![];
            for impact in [1., 8., 18.] {
                let mut w = World::new(Scene::Shaft);
                w.player.body.x = 360.;
                w.player.body.y -= impact;
                w.player.vy = impact;
                let t = Tuning {
                    variable,
                    launch: 15.,
                    ..Tuning::default()
                };
                for _ in 0..80 {
                    w.step(
                        Actions {
                            ..Default::default()
                        },
                        t,
                    );
                }
                assert_eq!(w.route.lifts, 1);
                assert!(w.route.apex >= 210.);
                assert_eq!(w.player.body.bottom(), 290.);
                rises.push(w.route.apex);
            }
            assert_eq!(rises[2] > rises[0], variable);
        }
    }
    #[test]
    fn top_only_once() {
        let mut w = World::new(Scene::Shaft);
        let t = Tuning::default();
        drive(&mut w, 1., false, |w| w.player.body.x > 330.);
        assert_eq!(w.route.lifts, 0);
        w.step(
            Actions {
                jump: true,
                ..Default::default()
            },
            t,
        );
        assert_eq!(w.route.lifts, 0);
        drive(&mut w, 0., false, |w| w.player.rising);
        for _ in 0..200 {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.route.lifts, 1);
        assert_eq!(w.player.body.bottom(), 290.);
        w.player.dash = 3;
        w.player.impact = 3.;
        w.player.body.y = 432.;
        w.surface(t, 479.);
        assert_eq!(w.route.lifts, 1);
    }
    #[test]
    fn locked_and_ordinary_ground_ignore_lift() {
        for (s, x) in [
            (Scene::Explore, 360.),
            (Scene::Shaft, 100.),
            (Scene::Dummy, 360.),
        ] {
            let mut w = World::new(s);
            w.player.body.x = x;
            for i in 0..60 {
                w.step(
                    Actions {
                        jump: i == 0,
                        jump_held: true,
                        ..Default::default()
                    },
                    Tuning::default(),
                );
                assert!(w.player.body.bottom() > 290.);
            }
            assert_eq!(w.route.lifts, 0);
        }
    }
    #[test]
    fn auto_landing_keeps_attack() {
        let mut w = World::new(Scene::Shaft);
        w.player.body.x = 330.;
        w.player.body.y -= 10.;
        w.player.vy = 2.;
        for i in 0..5 {
            w.step(
                Actions {
                    attack: i == 0,
                    ..Default::default()
                },
                Tuning::default(),
            );
        }
        assert!(w.player.rising);
        assert_eq!(w.player.attack_id, 1);
        assert_eq!(w.route.lifts, 1);
    }
    /// 쓰러져 다시 설 때까지. 걸린 틱을 돌려준다.
    fn revive(w: &mut World, a: Actions) -> u8 {
        let mut n = 0;
        while w.player.hp == 0 {
            assert!(!w.player.can_be_hit() && n < 200);
            w.step(a, Tuning::default());
            n += 1;
        }
        // 마지막은 거점에 서는 틱이다.
        n - 1
    }
    /// 함께 쓰러진 적은 이긴 것이 아니고, 쓰러지는 동안 문도 열리지 않는다. 전부터 그랬다.
    #[test]
    fn falling_with_the_last_foe_wins_nothing() {
        for room in [B, D, F] {
            let mut w = World::new(Scene::Explore);
            w.enter(room, 480.);
            w.route.checkpoint = B;
            w.enemies.iter_mut().for_each(|e| e.hp = 0);
            w.route.chime = 5;
            w.player.hp = 0;
            let (gate, chime) = (w.route.gate, w.route.chime);
            for _ in 0..crate::tuning::FALL {
                w.step(Actions::default(), Tuning::default());
                assert_eq!((w.route.room, w.route.wins), (room, 0));
                assert_eq!((w.route.gate, w.route.chime), (gate, chime));
            }
            w.step(Actions::default(), Tuning::default());
            assert_eq!((w.route.room, w.route.wins, w.player.hp), (B, 0, 6));
            assert!(!w.route.boss && w.enemies.iter().all(|e| e.hp > 0));
        }
    }
    #[test]
    fn respawn_keeps_progress_clears_damage_and_inputs() {
        let mut w = World::new(Scene::Explore);
        descend(&mut w);
        w.player.hp = 1;
        assert!(w.player.hurt_by(0.));
        // 쓰러지는 동안 줄곧 누른 것도 거점에서 튀어나오지 않는다.
        let press = Actions {
            attack: true,
            jump: true,
            dodge: true,
            echo: true,
            hook: true,
            hook_held: true,
            ..Default::default()
        };
        assert_eq!(revive(&mut w, press), crate::tuning::LAID);
        assert!(w.route.ability);
        assert_eq!(w.route.room, D);
        assert_eq!(w.player.hp, 6);
        assert_eq!(w.route.deaths, 1);
        assert!(w.projectiles.is_empty());
        assert_eq!(w.player.body.x, 140.);
        w.step(
            Actions {
                hook_held: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        assert_eq!((w.player.attack_age, w.player.dash), (None, 0));
        assert!(w.player.grounded && !w.line.focus.aiming());
        assert_eq!(w.line.rope, crate::hook::Rope::Idle);
        assert!(!World::new(Scene::Explore).route.ability);
    }
    /// 다 누운 뒤에 새로 누른 공격이나 점프에만 바로 일어난다. 그 전에 누른 것과 쥐고 있던 것,
    /// 다른 버튼은 치지 않는다. 일으킨 누름은 거점에서 베거나 뛰지 않는다.
    #[test]
    fn a_fresh_press_stands_the_laid_body_up_and_goes_no_further() {
        use crate::tuning::{FALL, LAID};
        let held = Actions {
            jump_held: true,
            hook_held: true,
            ..Default::default()
        };
        let (cut, jump) = (
            Actions {
                attack: true,
                ..held
            },
            Actions { jump: true, ..held },
        );
        let rest = Actions {
            dodge: true,
            echo: true,
            hook: true,
            ..held
        };
        for (press, wakes) in [(cut, true), (jump, true), (rest, false), (held, false)] {
            for at in 0..FALL {
                let mut w = World::new(Scene::Explore);
                w.enter(B, 480.);
                w.route.checkpoint = B;
                w.player.hp = 0;
                let mut n = 0;
                while w.player.hp == 0 {
                    w.step(if n == at { press } else { held }, Tuning::default());
                    n += 1;
                }
                let due = if wakes && at >= LAID { at } else { FALL };
                assert_eq!((n - 1, w.route.deaths), (due, 1), "{at}");
                let floor = w.player.body.y;
                for _ in 0..30 {
                    w.step(held, Tuning::default());
                    let p = &w.player;
                    assert_eq!((p.attack_age, p.dash, p.hp), (None, 0, 6), "{at}");
                    assert!(p.grounded && p.body.y == floor && !w.line.focus.aiming());
                    assert_eq!(w.line.rope, crate::hook::Rope::Idle);
                }
            }
        }
    }
    #[test]
    fn deterministic_route_trace() {
        fn run() -> Vec<(Room, u32, u32, u8)> {
            let mut w = World::new(Scene::Explore);
            (0..850)
                .map(|i| {
                    w.step(
                        Actions {
                            axis: if i < 620 { 1. } else { -1. },
                            attack: i % 21 == 0,
                            ..Default::default()
                        },
                        Tuning::default(),
                    );
                    (
                        w.route.room,
                        w.player.body.x.to_bits(),
                        w.player.body.y.to_bits(),
                        w.player.hp,
                    )
                })
                .collect()
        }
        assert_eq!(run(), run());
    }

    #[test]
    fn quick_tap_survives_zero_tick_and_hitstop() {
        let mut l = crate::input::Latch::default();
        l.push(Actions {
            attack: true,
            ..Default::default()
        });
        l.push(Actions::default());
        let mut w = World::new(Scene::Shaft);
        w.player.body.x = 365.;
        w.player.body.y -= 1.;
        w.player.vy = 2.;
        w.freeze = 3;
        for _ in 0..4 {
            w.step(l.take(), Tuning::default());
        }
        assert!(!l.take().attack);
        assert!(w.player.attack_age.is_some());
        assert_eq!(w.route.lifts, 1);
    }
    #[test]
    fn upper_link_persists_after_respawn_and_opens_reverse_route() {
        let mut w = World::new(Scene::Explore);
        descend(&mut w);
        drive(&mut w, 1., true, |w| w.player.rising);
        drive(&mut w, 0., false, |w| w.player.grounded);
        drive(&mut w, -1., false, |w| w.route.room == A);
        w.player.hp = 0;
        revive(&mut w, Actions::default());
        assert!(w.route.shortcut && w.route.ability);
        drive(&mut w, -1., false, |w| w.route.room == D);
        assert!(w.route.return_tick > w.route.unlock_tick);
    }
    /// 문이 열린 동안 잔상 없이 갈 수 있는 가장 먼 곳. 종에 닿는 가장 먼 자리에서,
    /// 대시의 속도와 다시 쓸 수 있는 대시까지 쥐고 떠난다고 후하게 친다.
    #[test]
    fn belfry_gate_outruns_every_move_without_the_echo() {
        // 무기마다 문까지 남는 거리. docs/decisions/0008에 적은 값이다.
        for (weapon, spare) in Weapon::ALL.into_iter().zip([45., 12., 55.]) {
            let reach = farthest(weapon.tune(Tuning::default()));
            assert!(reach + spare < GATE.x, "{weapon:?} {reach}");
        }
    }
    fn farthest(t: Tuning) -> f32 {
        use std::collections::HashMap;
        let ground = [Aabb::new(-2000., 480., 6000., 60.)];
        let mut beam = vec![];
        for face in [-1., 1.] {
            for dash in [0, t.dash_ticks] {
                for cooldown in [0, t.dash_cooldown] {
                    let mut p = Player::new();
                    p.body.x = BELL.right() + t.reach + 16.;
                    p.vx = t.dash_speed;
                    (p.face, p.dash, p.cooldown) = (face, dash, cooldown);
                    beam.push(p);
                }
            }
        }
        for _ in 0..t.gate {
            let mut best: HashMap<_, Player> = HashMap::new();
            for p in &beam {
                for bits in 0..16 {
                    let a = Actions {
                        axis: if bits & 1 == 0 { 1. } else { 0. },
                        jump: bits & 2 != 0,
                        jump_held: true,
                        dodge: bits & 4 != 0,
                        attack: bits & 8 != 0,
                        ..Default::default()
                    };
                    let mut q = p.clone();
                    q.tick(a, t, &ground);
                    let key = (
                        (q.body.y / 16.) as i32,
                        q.vy as i32,
                        q.vx as i32,
                        (q.dash, q.cooldown / 3, q.face > 0.),
                        (q.grounded, q.attack_age.map(|v| v / 3)),
                    );
                    match best.get(&key) {
                        Some(old) if old.body.x >= q.body.x => {}
                        _ => {
                            best.insert(key, q);
                        }
                    }
                }
            }
            beam = best.into_values().collect();
            beam.sort_by(|a, b| b.body.x.total_cmp(&a.body.x));
            beam.truncate(1200);
        }
        beam[0].body.right()
    }
    #[test]
    fn belfry_bell_route_needs_echo() {
        // 종만 치고 곧장 달리면 문이 먼저 닫히고, 대시를 써도 같다.
        for (weapon, dodge) in Weapon::ALL
            .into_iter()
            .flat_map(|w| [(w, false), (w, true)])
        {
            let mut w = World::new(Scene::EchoGate);
            w.weapon = weapon;
            for i in 0..1200 {
                let near = w.player.body.x < BELL.right() + 30.;
                let run = w.route.chime > 0;
                w.step(
                    Actions {
                        axis: if run || i % 400 < 150 {
                            1.
                        } else if near {
                            0.
                        } else {
                            -1.
                        },
                        attack: near && !run,
                        dodge: dodge && run,
                        ..Default::default()
                    },
                    Tuning::default(),
                );
                assert!(!w.route.gate && w.route.room == F);
                assert!(w.player.body.right() <= GATE.x);
            }
            assert!(w.route.rung);
        }
        let mut w = World::new(Scene::EchoGate);
        cross(&mut w, |_| {});
        assert_eq!(w.echo.uses, 0); // 방을 옮겨 새 기록으로 시작했다.
        assert!(w.route.gate);
    }
    /// 종을 친 뒤 잔상을 `wait`틱 늦게 눌러도 대시 없이 걸어서 지난다.
    #[test]
    fn belfry_forgives_a_late_echo() {
        let ok = |weapon, from_gate: bool, wait: i32| {
            let mut w = World::new(Scene::EchoGate);
            w.weapon = weapon;
            let mut since = None;
            for i in 0..900 {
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
                w.step(a, Tuning::default());
                if since.is_none() && w.route.chime > 0 {
                    since = Some(0);
                }
                if w.route.gate {
                    return true;
                }
            }
            false
        };
        for weapon in Weapon::ALL {
            for wait in 1..=45 {
                assert!(ok(weapon, true, wait), "{weapon:?} from gate {wait}");
            }
            for wait in 1..=20 {
                assert!(ok(weapon, false, wait), "{weapon:?} by the bell {wait}");
            }
            assert!(!ok(weapon, false, 80));
        }
    }
    #[test]
    fn belfry_can_always_be_left_and_retried() {
        let mut w = World::new(Scene::Explore);
        drive(&mut w, 1., false, |w| w.route.room == F);
        drive(&mut w, 1., false, |w| w.player.body.right() == GATE.x);
        drive(&mut w, -1., false, |w| w.route.room == C);
        drive(&mut w, 1., false, |w| w.route.room == F);
        assert!(!w.route.rung && !w.route.gate);
        cross(&mut w, |_| {});
        // 지난 문은 거꾸로 와도 열려 있다.
        drive(&mut w, -1., false, |w| w.route.room == C);
        drive(&mut w, 1., false, |w| w.route.room == D);
        assert_eq!(w.route.deaths, 0);
    }
}
