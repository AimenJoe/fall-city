use crate::{collision::Aabb, ground::Ground};
use macroquad::math::vec2;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dummy,
    Patrol,
    Leaper,
    Flyer,
    Boss,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Approach,
    Tell,
    Attack,
    Recover,
    Stagger,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Swipe,
    Leap,
    Shot,
    Rush,
    Slam,
    Double,
}
#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub body: Aabb,
    pub vx: f32,
    pub life: u8,
    pub reflected: bool,
}
/// 적 하나의 몸과 걸음. 새 적은 `Kind`에 이름을 더하고 `Kind::spec`에 한 갈래를 채운다.
pub struct Body {
    pub size: (f32, f32),
    pub hp: u8,
    /// 발이 닿는 높이. 나는 적만 바닥에서 떨어져 있다.
    pub foot: f32,
    /// 이만큼 다가오면 공격을 고른다.
    pub notice: f32,
    pub walk: f32,
    /// 끌어오고 들고 던질 수 있다.
    pub light: bool,
    /// 맞으면 하던 준비가 끊긴다.
    pub flinches: bool,
}
impl Kind {
    pub const fn spec(self) -> Body {
        match self {
            Self::Dummy => Body {
                size: (36., 56.),
                hp: 99,
                foot: 480.,
                notice: 0.,
                walk: 0.,
                light: false,
                flinches: false,
            },
            Self::Patrol => Body {
                size: (36., 48.),
                hp: 4,
                foot: 480.,
                // 칼끝은 중심에서 96까지 닿는다. 더 멀리서 멈추면 가만히 선 사람을 늘 놓친다.
                notice: 90.,
                walk: 2.15,
                light: true,
                flinches: true,
            },
            Self::Leaper => Body {
                size: (38., 42.),
                hp: 4,
                foot: 480.,
                notice: 185.,
                walk: 2.15,
                light: true,
                flinches: true,
            },
            Self::Flyer => Body {
                size: (42., 34.),
                hp: 3,
                foot: 384.,
                notice: 340.,
                walk: 1.8,
                light: false,
                flinches: true,
            },
            Self::Boss => Body {
                size: (62., 78.),
                hp: 20,
                foot: 480.,
                notice: 250.,
                walk: 1.65,
                light: false,
                flinches: false,
            },
        }
    }
}
/// 공격 하나가 준비, 공격, 회수에 쓰는 틱.
pub struct Timing {
    pub tell: u8,
    pub attack: u8,
    pub recovery: u8,
}
impl Pattern {
    pub const fn timing(self) -> Timing {
        let (tell, attack, recovery) = match self {
            Self::Swipe => (30, 8, 34),
            Self::Leap => (33, 36, 36),
            Self::Shot => (36, 8, 32),
            Self::Rush => (32, 22, 39),
            Self::Slam => (40, 30, 44),
            Self::Double => (28, 32, 46),
        };
        Timing {
            tell,
            attack,
            recovery,
        }
    }
}
/// 나는 적이 사람을 못 볼 때 제자리 둘레를 오가는 거리.
const HOVER: f32 = 40.;
/// 맞고 움찔하는 틱.
pub const FLINCH: u8 = 12;
#[derive(Clone)]
pub struct Enemy {
    pub kind: Kind,
    pub body: Aabb,
    pub hp: u8,
    pub max_hp: u8,
    pub phase: Phase,
    pub age: u8,
    pub pattern: Pattern,
    pub face: f32,
    pub last_attack: u64,
    pub last_echo: u64,
    /// 떠 있는 동안 공중에서 맞은 수.
    pub juggled: u8,
    /// 떠 있는 동안 체력이 다했다. 부딪히거나 떨어지면 쓰러진다.
    pub doomed: bool,
    /// 떠 있는 동안 한 번 꿰뚫렸다.
    pub pierced: bool,
    /// 딱 맞춰 되날린 몸. 부딪히면 이 몸도 부딪힌 적도 한 대 더 맞는다.
    pub bowl: bool,
    pub contacted: bool,
    /// 비틀거리는 틱.
    pub daze: u8,
    /// 벽에 몰린 몸이 피해 냈다. 두 번 휘두르는 공격의 둘째도 닿지 않는다.
    pub slipped: bool,
    pub target: f32,
    pub vx: f32,
    pub vy: f32,
    /// 마지막으로 발을 디딘 높이. 뛰어올라 찍는 자리를 여기에 그린다.
    pub floor: f32,
    cycle: u8,
    /// 검표구를 지키는 순찰은 손님과 상인이 있는 시장으로 쫓아오지 않는다.
    pub posted: bool,
    /// 나는 적이 머무는 높이. 끌려 내려가면 여기로 돌아온다.
    pub roost: f32,
    /// 나는 적이 지키는 자리의 x. 멀리 끌려가면 여기로 돌아온다.
    pub home: f32,
    /// 제 몸을 못 가누는 중인가. 나는 적은 갈고리에 끌린 뒤 제 높이로 돌아올 때까지만 작은 적처럼 가볍다.
    pub loose: bool,
    /// 갈고리에 다 끌려와 검 앞에 떠 있는가. 위 베기로 띄운 몸과 안내가 다르다.
    pub reeled: bool,
    pub motion: crate::combat::Motion,
}
impl Enemy {
    /// 땅을 기며 싸우는 적인가. 허수아비와 나는 적은 그림도 쓰러지는 모습도 따로다.
    pub fn crawls(&self) -> bool {
        match self.kind {
            Kind::Patrol | Kind::Leaper | Kind::Boss => true,
            Kind::Dummy | Kind::Flyer => false,
        }
    }
    pub fn new(kind: Kind, x: f32) -> Self {
        let spec = kind.spec();
        let (w, h) = spec.size;
        let (hp, y) = (spec.hp, spec.foot - h);
        Self {
            kind,
            body: Aabb::new(x, y, w, h),
            hp,
            max_hp: hp,
            phase: Phase::Approach,
            age: 0,
            pattern: Pattern::Swipe,
            face: -1.,
            last_attack: 0,
            last_echo: 0,
            juggled: 0,
            doomed: false,
            pierced: false,
            bowl: false,
            contacted: false,
            daze: FLINCH,
            slipped: false,
            target: x,
            vx: 0.,
            vy: 0.,
            floor: spec.foot,
            cycle: 0,
            posted: false,
            roost: y,
            home: x,
            loose: false,
            reeled: false,
            motion: Default::default(),
        }
    }
    /// 발을 `foot`에 놓고 선다.
    pub fn at(kind: Kind, foot: macroquad::math::Vec2) -> Self {
        let mut e = Self::new(kind, foot.x);
        e.body.x -= e.body.w * 0.5;
        e.body.y = foot.y - e.body.h;
        e.floor = foot.y;
        (e.roost, e.home) = (e.body.y, e.body.x);
        e
    }
    pub fn gatekeeper(foot: macroquad::math::Vec2) -> Self {
        let mut keeper = Self::at(Kind::Boss, foot);
        // 첫 주기를 찍기부터 시작한다. 이후에는 원래의 체력별 순환을 따른다.
        keeper.cycle = 1;
        keeper
    }
    pub fn squad(foes: &[(Kind, f32)]) -> Vec<Self> {
        foes.iter().map(|&(kind, x)| Self::new(kind, x)).collect()
    }
    pub fn take_strike(&mut self, id: u64) -> bool {
        if self.hp == 0 || self.last_attack == id {
            return false;
        }
        self.last_attack = id;
        self.damage()
    }
    pub fn damage(&mut self) -> bool {
        self.hp -= 1;
        if self.kind.spec().flinches && self.phase != Phase::Attack {
            self.stun(FLINCH);
        }
        true
    }
    /// `n`틱 비틀거린다. 이미 더 오래 비틀거리는 중이면 맞아도 먼저 깨지 않는다.
    pub(crate) fn stun(&mut self, n: u8) {
        let left = match self.phase {
            Phase::Stagger => self.daze.saturating_sub(self.age),
            _ => 0,
        };
        self.enter(Phase::Stagger);
        self.daze = n.max(left);
    }
    /// 쳐낼 수 있는 공격을 하는 중인가. 위에서 찍는 것은 피해야 한다.
    pub fn parries(&self) -> bool {
        !matches!(self.pattern, Pattern::Slam | Pattern::Shot)
            && matches!(self.phase, Phase::Tell | Phase::Attack)
    }
    /// `me`가 그대로 있으면 이 공격이 몇 틱 뒤에 닿는가. 이번 틱이면 0이고, `max` 안에 닿지 않으면 없다.
    pub fn due(&self, me: Aabb, max: u8, ground: &dyn Ground) -> Option<u8> {
        if self.hp == 0 || !matches!(self.phase, Phase::Tell | Phase::Attack) || self.contacted {
            return None;
        }
        let mut e = self.clone();
        (0..=max).find(|_| {
            let hit = e.danger().is_some_and(|d| d.overlaps(me));
            e.tick(me, ground);
            hit
        })
    }
    /// 예고 중이거나, 이번 공격에 맞을 틱이 남았는가. 헛치고 난 뒤의 빈틈은 아니다.
    pub fn striking(&self, me: Aabb, ground: &dyn Ground) -> bool {
        let mut e = self.clone();
        self.phase == Phase::Tell
            || (0..=self.attack_ticks()).any(|_| {
                let left = e.phase == Phase::Attack && e.danger().is_some();
                e.tick(me, ground);
                left
            })
    }
    fn enter(&mut self, p: Phase) {
        self.phase = p;
        self.age = 0;
        self.contacted = false;
        self.slipped = false;
    }
    fn choose_pattern(&mut self) {
        self.pattern = match self.kind {
            Kind::Dummy | Kind::Patrol => Pattern::Swipe,
            Kind::Leaper => Pattern::Leap,
            Kind::Flyer => Pattern::Shot,
            Kind::Boss => {
                let seq = if self.hp * 2 > self.max_hp {
                    [Pattern::Rush, Pattern::Slam, Pattern::Double]
                } else {
                    [Pattern::Double, Pattern::Rush, Pattern::Slam]
                };
                let p = seq[(self.cycle % 3) as usize];
                self.cycle = self.cycle.wrapping_add(1);
                p
            }
        }
    }
    pub fn tell_ticks(&self) -> u8 {
        self.pattern.timing().tell
    }
    pub fn attack_ticks(&self) -> u8 {
        self.pattern.timing().attack
    }
    pub fn recovery_ticks(&self) -> u8 {
        self.pattern.timing().recovery
    }
    fn forward(&self, w: f32, h: f32) -> Aabb {
        Aabb::new(
            if self.face > 0. {
                self.body.right() - 6.
            } else {
                self.body.x - w + 6.
            },
            self.body.bottom() - h,
            w,
            h,
        )
    }
    pub fn danger(&self) -> Option<Aabb> {
        if self.phase != Phase::Attack {
            return None;
        }
        match self.pattern {
            Pattern::Swipe => Some(self.forward(70., 42.)),
            Pattern::Leap => Some(self.body),
            Pattern::Shot => None,
            Pattern::Rush => Some(self.body),
            Pattern::Slam if self.age >= 20 && (self.body.bottom() - self.floor).abs() < 0.01 => {
                Some(Aabb::new(
                    self.body.mid() - 84.,
                    self.body.bottom() - 22.,
                    168.,
                    22.,
                ))
            }
            Pattern::Double if self.age < 7 || (self.age >= 17 && self.age < 25) => {
                Some(self.forward(92., 57.))
            }
            _ => None,
        }
    }
    /// 뛰어올라 찍을 자리.
    pub fn landing(&self) -> Aabb {
        Aabb::new(self.target - 84., self.floor - 22., 168., 22.)
    }
    pub fn telegraph(&self) -> Option<Aabb> {
        if self.phase != Phase::Tell {
            return None;
        }
        Some(match self.pattern {
            Pattern::Swipe => self.forward(70., 42.),
            Pattern::Double => self.forward(92., 57.),
            Pattern::Rush => Aabb::new(
                if self.face > 0. {
                    self.body.x
                } else {
                    self.body.x - 198.
                },
                self.body.y,
                260.,
                self.body.h,
            ),
            Pattern::Leap => Aabb::new(self.target - 45., self.floor - 32., 90., 32.),
            Pattern::Slam => self.landing(),
            Pattern::Shot => Aabb::new(
                if self.face > 0. {
                    self.body.mid()
                } else {
                    self.body.mid() - 720.
                },
                self.body.y + 12.,
                720.,
                10.,
            ),
        })
    }
    /// 사람이 보이지 않으면 제자리에서 느리게 오간다.
    fn stroll(&mut self, ground: &dyn Ground) {
        if self.kind == Kind::Flyer {
            let away = self.body.x - self.home;
            if away.abs() > HOVER || self.vx == 0. && self.age > 40 {
                self.face = if away > 0. { -1. } else { 1. };
                self.age = 0;
            }
            self.vx = self.face * self.kind.spec().walk * 0.4;
            return;
        }
        if self.vx == 0. && self.age > 40 || ground.brink(&self.body, self.face) {
            self.face = -self.face;
            self.age = 0;
        }
        self.vx = self.face * self.kind.spec().walk * 0.4;
    }
    pub fn tick(&mut self, player: Aabb, ground: &dyn Ground) -> Option<Projectile> {
        if self.hp == 0 || self.kind == Kind::Dummy {
            return None;
        }
        self.age = self.age.saturating_add(1);
        let mut shot = None;
        let distance = player.mid() - self.body.mid();
        match self.phase {
            Phase::Approach
                if self.posted
                    && ((player.mid() - self.home - self.body.w * 0.5).abs()
                        >= self.kind.spec().notice
                        || !ground.level(&self.body, &player)
                        || !ground.notices(&self.body, &player)) =>
            {
                let walk = self.kind.spec().walk;
                self.vx = (self.home - self.body.x).clamp(-walk, walk);
                if self.vx != 0. {
                    self.face = self.vx.signum();
                } else {
                    self.face = if distance < 0. { -1. } else { 1. };
                }
            }
            Phase::Approach if !ground.notices(&self.body, &player) => self.stroll(ground),
            Phase::Approach => {
                self.face = if distance >= 0. { 1. } else { -1. };
                let spec = self.kind.spec();
                self.vx = self.face * spec.walk;
                if self.kind == Kind::Flyer && !ground.flies(&self.body, self.face, self.home) {
                    self.vx = 0.;
                }
                // 나는 적은 제 높이로 돌아온 뒤에 겨눈다.
                let aloft = self.kind != Kind::Flyer || (self.roost - self.body.y).abs() < 1.;
                self.loose &= !aloft;
                if aloft
                    && distance.abs() < spec.notice
                    && (self.kind != Kind::Flyer || ground.level(&self.body, &player))
                {
                    self.choose_pattern();
                    let limit = match self.pattern {
                        Pattern::Slam => 96.,
                        Pattern::Leap => 168.,
                        _ => 960.,
                    };
                    let (left, right) = ground.span();
                    self.target = (self.body.mid() + distance.clamp(-limit, limit))
                        .clamp(left + self.body.w * 0.5, right - self.body.w * 0.5);
                    self.enter(Phase::Tell);
                    self.vx = 0.;
                }
            }
            Phase::Tell => {
                self.vx = 0.;
                if self.age >= self.tell_ticks() {
                    self.enter(Phase::Attack);
                    match self.pattern {
                        Pattern::Leap => {
                            self.vx = ((self.target - self.body.mid()) / 24.).clamp(-7., 7.);
                            self.vy = -10.;
                        }
                        Pattern::Slam => {
                            self.vx = ((self.target - self.body.mid()) / 12.).clamp(-8., 8.);
                            self.vy = -6.;
                        }
                        Pattern::Rush => {
                            self.vx = self.face * 9.;
                        }
                        Pattern::Shot => {
                            shot = Some(Projectile {
                                body: Aabb::new(self.body.mid(), self.body.y + 12., 16., 10.),
                                vx: self.face * 6.8,
                                life: 120,
                                reflected: false,
                            });
                        }
                        _ => {}
                    }
                }
            }
            Phase::Attack => {
                if self.pattern == Pattern::Leap && self.age >= 24 {
                    self.vx = 0.;
                }
                if self.pattern == Pattern::Slam && self.age >= 12 {
                    self.vx = 0.;
                    self.vy = 15.;
                }
                if self.pattern == Pattern::Double && self.age == 17 {
                    self.contacted = self.slipped;
                }
                if self.age >= self.attack_ticks() {
                    self.enter(Phase::Recover);
                    self.vx = 0.;
                }
            }
            Phase::Recover => {
                self.vx = 0.;
                if self.age >= self.recovery_ticks() {
                    self.enter(Phase::Approach);
                }
            }
            Phase::Stagger => {
                self.vx = 0.;
                if self.age >= self.daze {
                    self.enter(Phase::Approach);
                }
            }
        }
        if self.kind != Kind::Flyer {
            self.vy = (self.vy + 0.50).min(18.);
        } else {
            self.vy = if self.phase == Phase::Stagger {
                0.
            } else {
                (self.roost - self.body.y).clamp(-3., 3.)
            };
        }
        // 걷거나 달리는 발은 벼랑 앞에서 멈춘다. 뛰어오른 몸은 떨어질 수 있다.
        if self.vy > 0. && ground.stands(&self.body) && ground.brink(&self.body, self.vx.signum()) {
            self.vx = 0.;
        }
        let (was, lift) = (self.body.y, self.vy);
        let hit = ground.carry(&mut self.body, vec2(self.vx, self.vy));
        if hit.0 {
            self.vx = 0.;
        }
        if hit.2 {
            self.floor = self.body.bottom();
        }
        if hit.1 {
            self.vy = 0.;
        }
        // 제 높이로 돌아가는 길이 돌에 막히면 거기서 난다.
        if self.kind == Kind::Flyer && lift != 0. && self.body.y == was {
            self.roost = self.body.y;
        }
        shot
    }
}
