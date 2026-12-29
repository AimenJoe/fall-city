//! 놀이 중의 안내를 고르는 표. 위에 있는 줄이 먼저다. 까닭은 docs/decisions/0024-nothing-covered.md.
//!
//! 안내 하나가 한 줄이다. 언제, 무슨 말을, 어느 버튼과 함께, 얼마나 두는지가 모두 그 줄에 있다.
//! 줄을 더하면 `tells/tests.rs`가 그 안내가 정말로 화면에 나오는 상황을 물으며, 답하지 않으면 빌드되지 않는다.
//! 앞의 줄이 늘 이겨 한 번도 안 나오는 안내는 거기서 걸린다.
use super::HOOK;
use crate::{
    combat::{Motion, Move},
    enemy::Kind,
    guide::{Guide, Step},
    hook::{Mark, Rope},
    route::Room::{self, *},
    words::{Say, Words},
    world::World,
};
#[cfg(test)]
pub(super) mod tests;

/// 안내를 얼마나 두는가.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stay {
    /// 상황이 끝나면 바로 사라진다. 늦게까지 남으면 이미 한 일을 시키는 말이 된다.
    Now,
    /// 순식간에 지나가는 상황이다. 한 번 뜨면 읽을 만큼 남는다. 앞줄의 안내는 바로 자리를 가져간다.
    Read,
    /// 급하지 않다. 상황이 잠깐이라도 이어져야 뜬다. 줄과 줄 사이에 스치지 않는다.
    Calm,
}
/// 안내를 고를 때 보는 것.
#[derive(Clone, Copy)]
pub(super) struct Sit<'a> {
    pub w: &'a World,
    pub guide: &'a Guide,
    pub step: Step,
    /// 첫 거리에서 배우는 중인가. 새 공격이나 쳐내기, 못 막는 공격의 안내가 끼어들지 않는다.
    /// 회피는 누르는 버튼이 같다.
    lesson: bool,
}
impl<'a> Sit<'a> {
    pub fn new(w: &'a World, guide: &'a Guide) -> Self {
        let step = guide.step(w);
        let lesson = w.route.room.open() && !matches!(step, Step::Route | Step::Return);
        Self {
            w,
            guide,
            step,
            lesson,
        }
    }
    fn alive(&self, f: impl Fn(&crate::enemy::Enemy) -> bool) -> bool {
        self.w.enemies.iter().any(|e| e.hp > 0 && f(e))
    }
    fn towed(&self) -> bool {
        matches!(self.w.line.rope, Rope::Stuck { foe: Some(_), .. })
    }
    /// 눌러 겨눈 적에게 줄을 건 뒤 쓸 공격.
    fn eyed(&self) -> Option<Move> {
        let l = &self.w.line;
        if !l.focus.steady() || l.hero.holding.is_some() {
            return None;
        }
        match l.aim().mark {
            Mark::Crab(_) => Some(Move::Swat),
            Mark::Guard(_) => Some(Move::Pierce),
            _ => None,
        }
    }
    /// 연습장이나 시장에서 걷는 적과 마주한 때. 아직 안 해 본 기술을 하나씩 권한다.
    /// 시장에서는 공격과 회피, 잔상을 먼저 배운다.
    fn spars(&self, next: Move) -> bool {
        let spar = self.w.training || self.w.route.room == B && self.step == Step::Route;
        let foe = self.alive(|e| matches!(e.kind, Kind::Patrol | Kind::Leaper));
        !self.lesson && spar && foe && !learned(self.w, next)
    }
    /// 날아오는 탄을 벨 때.
    fn shot(&self) -> bool {
        let w = self.w;
        let drill = w.training && !self.alive(|e| matches!(e.kind, Kind::Patrol | Kind::Leaper));
        let near = |p: &crate::enemy::Projectile| {
            !p.reflected && (p.body.mid() - w.player.body.mid()).abs() < 180.
        };
        let r = &w.route;
        let hall = r.room == C && r.ability && r.notice == 0 && w.projectiles.iter().any(near);
        !self.lesson && (drill || hall)
    }
    /// 종탑에서 종과 잔상으로 문을 여는 자리.
    fn belfry(&self) -> bool {
        let (w, r) = (self.w, &self.w.route);
        r.room == F
            && !r.gate
            && w.echo.ready()
            && !w.echo_opens()
            && (r.rung || w.player.body.x < 175.)
    }
}
/// 한 번이라도 써 본 기술인가.
pub(super) fn learned(w: &World, skill: Move) -> bool {
    w.fight.knows(skill)
}
/// 처음 몇 번 겨누는 동안인가. 이때는 쏘지 않고 거두는 회피 버튼도 함께 빛난다.
pub(super) fn first_aims(w: &World) -> bool {
    let first = w.route.room == A || w.route.room.open();
    first && w.line.hooks < 3 && w.line.focus.steady()
}
/// 위로 난 문 앞에 서 있는가. 도시에서는 종을 하나라도 울린 뒤에 알린다. 막 들어선 사람에게는 종이 먼저다.
fn at_gate(w: &World) -> bool {
    let r = &w.route;
    let told = r.room == A || r.room == City && r.bell.is_some();
    told && r.at_gate(&w.player.body, &w.line)
}

/// 줄마다 `이름: 글 => 상황;`이나 `이름: 버튼, 머무는 법, 글 => 상황;`. 적은 차례가 곧 앞서는 차례다.
macro_rules! table {
    ($kind:ident($arg:ty) { $($(#[$doc:meta])* $name:ident: $key:expr, $stay:ident, $say:expr => $when:expr;)* }) => {
        table!($kind($arg) { $($(#[$doc])* $name: $say => $when;)* });
        impl $kind {
            /// 글과 함께 빛날 버튼.
            pub fn key(self) -> Option<usize> {
                match self {
                    $(Self::$name => $key,)*
                }
            }
            pub fn stay(self) -> Stay {
                match self {
                    $(Self::$name => Stay::$stay,)*
                }
            }
        }
    };
    ($kind:ident($arg:ty) { $($(#[$doc:meta])* $name:ident: $say:expr => $when:expr;)* }) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
        pub(super) enum $kind {
            $($(#[$doc])* $name,)*
        }
        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];
            /// 지금 나올 한 줄.
            pub fn pick(s: &$arg) -> Option<Self> {
                Self::ALL.iter().copied().find(|t| t.holds(s))
            }
            pub fn holds(self, s: &$arg) -> bool {
                match self {
                    $(Self::$name => {
                        let when: fn(&$arg) -> bool = $when;
                        when(s)
                    })*
                }
            }
            /// `hand`는 손에 쥔 것이다.
            pub fn say(self, s: &$arg, t: &Words, hand: usize) -> Say {
                match self {
                    $(Self::$name => {
                        let say: fn(&$arg, &Words, usize) -> Say = $say;
                        say(s, t, hand)
                    })*
                }
            }
        }
    };
}
const CUT: Option<usize> = Some(0);
const JUMP: Option<usize> = Some(1);
const EVADE: Option<usize> = Some(2);
const ECHO: Option<usize> = Some(3);
const ROPE: Option<usize> = Some(HOOK);
/// 버튼이 아니라 스틱.
const WAY: Option<usize> = Some(5);

table!(Tell(Sit) {
    /// 처음 몇 번 겨누는 동안에는 쏘지 않고 거두는 법도 함께 보인다.
    Aiming: ROPE, Now, |_, t, hand| t.aiming[hand] => |s| first_aims(s.w);
    /// 닿는 것은 0.3초 만에 지나간다. 천천히 겨누는 동안 미리 알려야 때를 맞춰 누른다.
    Eyed: ROPE, Calm, |_, t, _| t.try_tow
        => |s| !s.lesson && s.eyed().is_some_and(|m| !learned(s.w, m));
    Fallen: None, Now, |_, t, _| t.reset => |s| s.w.line.hero.down > 0;
    /// 큰 적에게 끌려가는 줄은 닿으면 저절로 풀린다. 놓는 법보다 닿을 때 할 일이 먼저다.
    TowOut: CUT, Read, |_, t, _| t.tow_out
        => |s| s.towed() && s.w.line.hanging() && !s.lesson && !learned(s.w, Move::Pierce);
    /// 적이 끌려오는 동안에는 줄을 탄 공격을 알린다. 끌려오는 것은 0.2초라 다 온 뒤에도 남는다.
    /// 그래서 다 온 뒤의 `Holding`과 `Strike`보다 앞이다. 누를 버튼은 셋이 같다.
    TowIn: CUT, Read, |_, t, _| t.tow_in => |s| {
        !s.lesson && matches!(s.w.line.rope, Rope::Yank { .. }) && !learned(s.w, Move::Swat)
    };
    LetGo: JUMP, Now, |_, t, hand| t.let_go[hand] => |s| s.w.line.hanging();
    /// 든 적은 검으로 던지는 것이 가장 쉽다. 던져 본 뒤에는 갈고리로 겨누어 던지는 법을 알린다.
    Holding: CUT, Now, |_, t, _| t.holding => |s| s.w.holding() && !learned(s.w, Move::Throw);
    Throw: ROPE, Now, |_, t, hand| t.throw[hand] => |s| s.w.holding();
    /// 거점에 선 까닭을 먼저 알린다. 방의 안내는 그다음이다.
    Return: None, Now, |_, t, _| t.reset => |s| s.step == Step::Return;
    /// 세 번 맞힌 바로 그때 한 번 알려 준다. 써 보면 더 띄우지 않는다.
    Shade: ECHO, Now, |_, t, hand| t.shade[hand] => |s| {
        let full = s.w.echo.shade.marks() == crate::shade::MARKS;
        full && !learned(s.w, Move::Shade) && s.w.echo_hunts()
    };
    /// 갈고리로 끌어온 적은 이미 검 앞에 있다. 뛰면 오히려 못 벤다.
    Strike: CUT, Now, |_, t, _| t.strike
        => |s| !s.lesson && s.w.player.grounded && s.alive(|e| e.waits(&s.w.player));
    Leap: JUMP, Now, |_, t, _| t.leap => |s| aloft(s) && s.w.player.grounded;
    /// 이미 뜬 몸에게 점프를 시키지 않는다.
    AirCombo: CUT, Now, |_, t, _| t.air_combo => |s| aloft(s);
    Dread: EVADE, Read, |_, t, _| t.dread
        => |s| !s.lesson && s.w.enemies.iter().any(|e| crate::cue::dread(e).is_some());
    Gleam: EVADE, Now, |_, t, _| t.gleam => |s| !s.lesson && s.guide.parries(s.w);
    TryLaunch: CUT, Calm, |_, t, _| t.try_launch => |s| s.spars(Move::Launch);
    TryGrip: CUT, Calm, |_, t, _| t.try_grip => |s| s.spars(Move::Grip);
    TryThrow: CUT, Calm, |_, t, _| t.try_throw => |s| s.spars(Move::Crash);
    TryTow: ROPE, Calm, |_, t, _| t.try_tow => |s| s.spars(Move::Swat);
    /// 감시자의 탄은 선 사람의 머리 위로 지나간다. 뛰어올라 정면으로 베어야 닿는다.
    ShotJump: JUMP, Read, |_, t, _| t.shot => |s| s.shot() && s.w.player.grounded;
    ShotCut: CUT, Read, |_, t, _| t.shot => |s| s.shot();
    BossChoice: JUMP, Calm, |_, t, _| t.boss_choice => |s| {
        let (r, b) = (&s.w.route, &s.w.player.body);
        r.room == D && !r.boss && b.x > 510. && b.y > 300.
    };
    Latch: CUT, Calm, |_, t, _| t.f_latch => |s| {
        let r = &s.w.route;
        r.room == F && !r.gate && !s.w.echo_opens() && s.w.player.body.x > 430.
    };
    /// 처음 한 번만 나오는 안내를 가리지 않게, 헛쏠 때마다 나오는 이것은 그 아래에 둔다.
    High: ROPE, Calm, |_, t, hand| t.high[hand] => |s| s.guide.high(s.w);
    Gate: WAY, Calm, |s, t, _| goal(s.w, t) => |s| at_gate(s.w);
    EchoNow: ECHO, Now, |_, t, hand| t.echo_now[hand]
        => |s| s.belfry() && s.w.route.chime > 0 && s.w.echo_would_open();
    Chime: CUT, Calm, |s, t, _| goal(s.w, t) => |s| s.belfry() && s.w.player.body.x <= 300.;
    LearnMove: WAY, Calm, |_, t, hand| t.learn_move[hand] => |s| s.step == Step::Move;
    LearnJump: JUMP, Calm, |_, t, hand| t.learn_jump[hand] => |s| s.step == Step::Jump;
    /// 도시에서 베기를 묻는 것은 길을 막은 벽돌이다.
    LearnBrick: CUT, Calm, |_, t, hand| t.learn_brick[hand]
        => |s| s.step == Step::Attack && s.w.route.room.open();
    LearnCut: CUT, Calm, |_, t, hand| t.learn_cut[hand] => |s| s.step == Step::Attack;
    LearnDodge: EVADE, Now, |_, t, hand| t.learn_dodge[hand] => |s| s.step == Step::Dodge;
    LearnEcho: ECHO, Calm, |_, t, hand| t.learn_echo[hand] => |s| s.step == Step::Echo;
    LearnHook: ROPE, Calm, |_, t, hand| t.learn_hook[hand] => |s| s.step == Step::Hook;
    LearnAim: ROPE, Calm, |_, t, hand| t.learn_aim[hand] => |s| s.step == Step::Aim;
    /// 갈 곳. 도시에서 첫 종을 울린 뒤로는 화살표만으로 충분하다. 할 일은 멈춘 화면에 있다.
    Way: None, Calm, |s, t, _| goal(s.w, t) => |s| {
        let quiet = s.w.route.room.open() && s.w.route.rang != 0 || s.guide.between(s.w);
        !quiet && Goal::pick(s.w).is_some()
    };
});
/// 뜬 적을 따라갈 때인가. 되감는 동안에는 그림자가 띄운 적이 아직 멀다.
fn aloft(s: &Sit) -> bool {
    !s.lesson && s.w.echo.rewind().is_none() && s.alive(|e| e.motion == Motion::Air)
}
impl Tell {
    /// 읽을 만큼 남는 동안에도 아직 쓸모 있는 말인가. 해 본 기술을 시키지 않는다.
    pub fn wanted(self, w: &World) -> bool {
        match self {
            Self::TowOut => !learned(w, Move::Pierce),
            Self::TowIn => !learned(w, Move::Swat),
            _ => true,
        }
    }
}

table!(Goal(World) {
    ToCity: |_, t, _| t.to_city => |w| w.route.room == A && at_gate(w);
    ToHall: |_, t, _| t.to_hall => |w| w.route.room == City && at_gate(w);
    RingFirst: |_, t, _| t.ring_first => |w| w.route.room == City && w.route.rang == 0;
    RangAll: |_, t, _| t.rang_all
        => |w| w.route.room == City && w.route.rang.count_ones() as usize == w.line.bells.len();
    NextBell: |_, t, _| t.next_bell => |w| w.route.room == City;
    AUpper: |_, t, _| t.a_upper => |w| opened(w) && w.player.body.y < 260.;
    ABounce: |_, t, _| t.a_bounce => |w| opened(w);
    ALocked: |_, t, _| t.a_locked => |w| w.route.room == A && w.player.body.x < 56.;
    ABelfry: |_, t, _| t.a_belfry => |w| w.route.room == A && w.route.ability;
    AMarket: |_, t, _| t.a_market => |w| w.route.room == A;
    BBelfry: |_, t, _| t.b_belfry => |w| w.route.room == B && w.route.ability;
    BEngine: |_, t, _| t.b_engine => |w| w.route.room == B;
    CDevice: |_, t, _| t.c_device => |w| w.route.room == C && !w.route.ability;
    CSpring: |_, t, _| t.c_spring => |w| w.route.room == C && w.route.notice > 0;
    CBelfry: |_, t, _| t.c_belfry => |w| w.route.room == C;
    FOpen: |_, t, _| t.f_open => |w| w.route.room == F && w.route.gate;
    FRun: |_, t, _| t.f_run => |w| w.route.room == F && w.echo_opens();
    FWait: |_, t, _| t.f_wait => |w| rings(w) && !w.echo.ready();
    FNow: |_, t, _| t.f_now => |w| rings(w) && w.echo_would_open();
    FLatch: |_, t, _| t.f_latch => |w| w.route.room == F && w.player.body.x > 300.;
    FLatchBell: |_, t, _| t.f_latch_bell => |w| w.route.room == F && !w.echo.ready();
    FBellLatch: |_, t, _| t.f_bell_latch => |w| w.route.room == F;
    DUpper: |_, t, _| t.d_upper => |w| w.route.room == D && w.player.body.y < 260.;
    DBack: |_, t, _| t.d_back => |w| w.route.room == D && w.player.body.x > 560.;
    DBounce: |_, t, _| t.d_bounce => |w| w.route.room == D;
    ELit: |_, t, _| t.e_lit => |w| w.route.room == E && w.route.reward;
    EChoice: |_, t, _| t.e_choice => |w| w.route.room == E;
    LabSpring: |_, t, _| t.lab_spring => |w| w.route.room == Room::Lab;
    Drill: |_, t, _| t.drill => |w| w.route.room == Room::Drill;
});
fn opened(w: &World) -> bool {
    w.route.room == A && w.route.shortcut
}
fn rings(w: &World) -> bool {
    w.route.room == F && w.route.chime > 0
}
/// 다음에 갈 곳. 놀이 중의 안내와 멈춤, 지도가 같은 말을 쓴다.
pub(super) fn goal(w: &World, t: &Words) -> Say {
    Goal::pick(w).map_or("", |g| g.say(w, t, 0))
}
