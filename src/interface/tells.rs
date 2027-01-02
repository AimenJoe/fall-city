//! 놀이 중의 안내를 고르는 표. 위에 있는 줄이 먼저다. 까닭은 docs/decisions/0024-nothing-covered.md.
//!
//! 안내 하나가 한 줄이다. 언제, 무슨 말을, 어느 버튼과 함께, 얼마나 두는지가 모두 그 줄에 있다.
//! 줄을 더하면 `tells/tests.rs`가 그 안내가 정말로 화면에 나오는 상황을 물으며, 답하지 않으면 빌드되지 않는다.
//! 앞의 줄이 늘 이겨 한 번도 안 나오는 안내는 거기서 걸린다.
use super::HOOK;
use crate::opening::{Beat, Opening};
use crate::{
    combat::{Motion, Move},
    cue,
    enemy::Kind,
    guide::{skill, Guide, Step},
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
    /// 순식간에 지나가는 상황이다. 아직 맞는 말인 동안(`Tell::stands`) 읽을 만큼 남는다.
    /// 앞줄의 안내와 피하라는 안내는 바로 자리를 가져간다.
    Read,
    /// 새로 읽기에는 너무 짧은 상황이다. 같은 말이 이미 떠 있으면 잇고, 아니면 글 없이 버튼만 빛난다.
    Tail,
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
    /// 눌러 겨눴거나 고리가 날아가는 적에게 줄이 걸린 뒤 쓸 공격.
    fn eyed(&self) -> Option<Move> {
        let l = &self.w.line;
        let aim = match l.rope {
            Rope::Fly { aim, .. } => aim,
            _ if l.focus.steady() && l.hero.holding.is_none() => l.aim(),
            _ => return None,
        };
        match aim.mark {
            Mark::Crab(_) => Some(Move::Swat),
            Mark::Guard(_) => Some(Move::Pierce),
            _ => None,
        }
    }
    /// 줄을 탄 공격을 권할 만한 몸인가. 배우는 중이거나 맞아 밀리는 동안에는 아니다.
    fn fresh(&self) -> bool {
        !self.lesson && self.w.player.hurt == 0
    }
    /// 곁의 적이 치려 들거나 치는 중인가.
    fn menaced(&self) -> bool {
        let me = self.w.player.body;
        let near = |e: &crate::enemy::Enemy| {
            (e.body.mid() - me.mid()).abs() < 320. && (e.body.bottom() - me.bottom()).abs() < 120.
        };
        self.guide.gleams() || self.alive(|e| near(e) && (e.parries() || cue::dread(e).is_some()))
    }
    /// 그 공격을 쓸 만한 적이 줄을 걸 만한 거리에 있는가. 코앞에서는 줄을 탈 틈이 없다.
    fn within_line(&self, m: Move) -> bool {
        let x = self.w.player.body.mid();
        let kind = |e: &crate::enemy::Enemy| (e.kind == Kind::Boss) == (m == Move::Pierce);
        self.alive(|e| {
            kind(e) && e.kind != Kind::Dummy && (120. ..420.).contains(&(e.body.mid() - x).abs())
        })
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
    /// 줄을 타고 닿는 데는 0.3초도 안 걸린다. 천천히 겨누는 동안 미리 알려야 때를 맞춰 누른다.
    /// 적이 치려 들면 피하는 것이 먼저라 권하지 않는다. 아래의 `TowOut`, `TowIn`, `Retry`까지 말이 같아
    /// 겨눌 때부터 닿을 때까지 글은 그대로고 빛나는 버튼만 바뀐다.
    Eyed: ROPE, Calm, |_, t, _| t.try_tow
        => |s| s.fresh() && !s.menaced() && s.eyed().is_some_and(|m| !learned(s.w, m));
    Fallen: None, Now, |_, t, _| t.reset => |s| s.w.line.hero.down > 0;
    /// 큰 적에게 끌려가는 줄은 닿으면 저절로 풀린다. 놓는 법보다 닿을 때 할 일이 먼저다.
    /// 그 적이 치려 들면 비켜난다. 별은 피하라는데 글이 치라고 하면 안 된다. 누르지 않은 채 끌려가면 맞는다.
    TowOut: CUT, Tail, |_, t, _| t.try_tow => |s| {
        s.fresh() && !learned(s.w, Move::Pierce) && s.towed() && s.w.line.hanging() && !s.menaced()
    };
    TowIn: CUT, Tail, |_, t, _| t.try_tow => |s| {
        s.fresh() && matches!(s.w.line.rope, Rope::Yank { .. }) && !learned(s.w, Move::Swat)
    };
    LetGo: JUMP, Now, |_, t, hand| t.let_go[hand] => |s| {
        // 적에게 끌려가는 줄은 저절로 풀리므로, 그때의 공격을 배울 때까지는 놓으라고 하지 않는다.
        let ride = s.towed() && !s.lesson && !learned(s.w, Move::Pierce);
        s.w.line.hanging() && !ride && !s.guide.knows(skill::DROP)
    };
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
        => |s| !s.lesson && s.alive(|e| cue::dread(e).is_some());
    Gleam: EVADE, Now, |_, t, _| t.gleam => |s| !s.lesson && s.guide.parries(s.w);
    /// 톡 쏘아 글을 못 본 사람에게, 놓치고 난 뒤 곁에 적이 남아 있으면 다시 권한다.
    Retry: ROPE, Calm, |_, t, _| t.try_tow
        => |s| s.fresh() && !s.menaced() && s.guide.missed_ride().is_some_and(|m| s.within_line(m));
    TryLaunch: CUT, Calm, |_, t, _| t.try_launch => |s| s.spars(Move::Launch);
    TryGrip: CUT, Calm, |_, t, _| t.try_grip => |s| s.spars(Move::Grip);
    TryThrow: CUT, Calm, |_, t, _| t.try_throw => |s| s.spars(Move::Crash);
    TryTow: ROPE, Calm, |_, t, _| t.try_tow => |s| s.spars(Move::Swat);
    /// 감시자의 탄은 선 사람의 머리 위로 지나간다. 뛰어올라 정면으로 베어야 닿는다.
    ShotJump: JUMP, Read, |_, t, _| t.shot => |s| s.shot() && s.w.player.grounded;
    ShotCut: CUT, Read, |_, t, _| t.shot => |s| s.shot();
    BossChoice: JUMP, Calm, |s, t, _| if guards(s.w) { t.boss_fight } else { t.boss_choice } => |s| {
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
    /// 상황이 끝난 뒤에도 남겨 둘 만한 말인가. 맞은 뒤이거나 그 공격을 할 적이 없으면 지난 일이다.
    pub fn stands(self, s: &Sit) -> bool {
        let of = |kind| s.alive(|e| e.kind == kind);
        s.w.player.hurt == 0
            && match self {
                Self::Dread => of(Kind::Boss),
                Self::ShotJump | Self::ShotCut => of(Kind::Flyer),
                _ => false,
            }
    }
    /// 지금 피하라는 말인가. 남아 있는 다른 말을 밀어낸다.
    pub fn urgent(self) -> bool {
        matches!(self, Self::Dread | Self::Gleam)
    }
}

table!(Goal(World) {
    ToCity: |_, t, _| t.to_city => |w| w.route.room == A && at_gate(w);
    ToHall: |_, t, _| t.to_hall => |w| w.route.room == City && at_gate(w);
    RingFirst: |_, t, _| t.ring_first => |w| w.route.room == City && w.route.rang == 0;
    RangAll: |_, t, _| t.rang_all
        => |w| w.route.room == City && w.route.rang.count_ones() as usize == w.line.bells.len();
    NextBell: |_, t, _| t.next_bell => |w| w.route.room == City;
    /// 등을 켜러 밀고 온 손은 한 번 떼야 옆문으로 나간다.
    ERelease: |_, t, _| t.e_release => |w| w.route.room == E && w.route.reward && w.route.grips();
    /// 갈고리를 얻으면 넓은 도시가 열린다. 한 번 나가 볼 때까지 전망대와 지름길보다 먼저 알린다.
    CityOut: |_, t, _| t.city_out => |w| w.route.room == A && w.city_waits();
    CityBack: |_, t, _| t.city_back
        => |w| matches!(w.route.room, B | C | E | F) && w.city_waits();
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
    /// 갈고리를 얻기 전에는 문지기가 살아 있는 동안 윗길이 닫혀 있다.
    DGuard: |_, t, _| t.d_guard => |w| guards(w);
    DUpper: |_, t, _| t.d_upper => |w| w.route.room == D && w.player.body.y < 260.;
    DBack: |_, t, _| t.d_back => |w| w.route.room == D && w.player.body.x > 560.;
    DBounce: |_, t, _| t.d_bounce => |w| w.route.room == D;
    ELit: |_, t, _| t.e_lit => |w| w.route.room == E && w.route.reward;
    EChoice: |_, t, _| t.e_choice => |w| w.route.room == E;
    LabSpring: |_, t, _| t.lab_spring => |w| w.route.room == Room::Lab;
    Drill: |_, t, _| t.drill => |w| w.route.room == Room::Drill;
});
/// 문지기가 아직 윗길을 막는가. 갈고리를 이미 가진 사람에게는 문지기가 선택이다.
fn guards(w: &World) -> bool {
    w.route.room == D && !w.route.boss && !w.route.chapter.permits(4)
}
fn opened(w: &World) -> bool {
    w.route.room == A && w.route.shortcut
}
fn rings(w: &World) -> bool {
    w.route.room == F && w.route.chime > 0
}
pub(super) fn use_label(target: crate::opening::Target, t: &Words) -> Say {
    use crate::opening::Target::*;
    t.use_button[match target {
        Return => return t.glove[8],
        Basket => 5,
        Guest | Mechanic => 0,
        Door => 1,
        Lift => return t.landing[0],
        Lower => return t.landing[1],
        Grab => return t.landing[2],
        Report => 0,
        Device => 2,
        Lever => 3,
        Winch => 4,
        Bag => 5,
        Send => 6,
        Ledger | Fold => 7,
    }]
}
pub(super) fn touch_hint(target: crate::opening::Target, t: &Words, line: Say) -> Say {
    use crate::opening::Target::*;
    match target {
        Lift | Lower | Grab | Report if t.landing[3..7].contains(&line) => "",
        Basket if line == t.glove[4] => t.glove[5],
        Return if line == t.glove[7] => t.near_name[0],
        Guest if line == t.meet[0] => t.near_name[0],
        Mechanic if line == t.meet[1] => t.near_name[1],
        Device if line == t.meet[2] => t.near_name[2],
        Winch if line == t.east[1] => t.near_name[4],
        Bag if line == t.east[4] => t.near_name[5],
        Send if line == t.east[6] => t.near_name[6],
        Ledger if line == t.inspect[2] => t.inspect[0],
        Fold if line == t.inspect[3] => t.inspect[1],
        Lever if line == t.paths[1] => t.near_name[3],
        _ => line,
    }
}
/// 첫 장면에서 지금 들리는 말. 지도와 멈춤은 일기에서 확인한 사건만 쓴다.
fn opening(w: &World, t: &Words) -> Say {
    match w.route.opening {
        Opening {
            beat: Beat::Walk, ..
        } => "",
        Opening {
            beat: Beat::Match,
            age,
            ..
        } if age < crate::opening::STAMP => "",
        Opening {
            beat: Beat::Match, ..
        } => t.station[2],
        Opening {
            beat: Beat::Scarf, ..
        } => t.opening[0],
        Opening {
            beat: Beat::Pull,
            pull,
            ..
        } => {
            if pull > 0. {
                t.opening[1]
            } else {
                ""
            }
        }
    }
}
/// 현장에서만 들리는 말과 다음에 갈 곳.
pub(super) fn goal(w: &World, t: &Words) -> Say {
    use crate::station::Chapter::*;
    if w.route.continuous && w.route.room == City {
        let x = w.player.body.mid();
        return match w.route.chapter {
            Search if w.route.opening.beat == crate::opening::Beat::Scarf => t.opening[7],
            Search => opening(w, t),
            Filed if w.telling() => t.landing[7],
            Filed if x > 930. => t.thread[1],
            Filed => t.station[5],
            Dodge if !w.route.slipped => t.counter[9],
            Dodge | Echo if w.pending_transfer_here() => t.thread[10],
            Dodge if w.route.shortcut => t.thread[11],
            Dodge if w.route.bell.is_some() && x < 1340. => t.thread[10],
            Dodge if w.route.bell.is_some() => t.thread[9],
            Dodge => t.thread[3],
            Echo if !w.route.ability && !w.route.gate => t.return_device[0],
            Echo if w.route.lending() => t.counter[10],
            Echo if w.route.gate && x > 2640. => t.thread[7],
            Echo if w.route.gate => t.thread[6],
            Echo if x > 2280. => t.thread[5],
            Echo => t.thread[4],
            Hook if w.route.news > 0 => t.thread[8],
            Hook => Goal::pick(w).map_or("", |g| g.say(w, t, 0)),
        };
    }
    match (w.route.room, w.route.chapter) {
        (City, Search) => opening(w, t),
        (City, c) if c < Hook => t.station[5],
        (A, Filed) => t.station[6],
        _ => Goal::pick(w).map_or("", |g| g.say(w, t, 0)),
    }
}

/// 첫 접수와 습득 장소에서만 쓰는 안내. 조작을 가려도 의뢰는 남는다.
pub(super) fn station_hint(
    w: &World,
    guide: &Guide,
    t: &Words,
    h: usize,
    hide: bool,
) -> Option<(Say, Option<usize>)> {
    use crate::station::Chapter::*;
    let r = &w.route;
    let lines = t.station;
    let tell = |i| (lines[i], None);
    let quiet = ("", None);
    let tip = |s, key| {
        if hide {
            quiet
        } else {
            (s, Some(key))
        }
    };
    if r.continuous && r.room == City {
        let x = w.player.body.mid();
        use crate::opening::Target;
        if let Some(i) = match w.nearby() {
            Some(Target::Lift) if r.opening.beat == Beat::Scarf && r.opening.age < 150 => None,
            Some(Target::Lift) => Some(3),
            Some(Target::Lower) => Some(4),
            Some(Target::Grab) => Some(5),
            Some(Target::Report) => Some(6),
            _ => None,
        } {
            return (!hide).then_some((t.landing[i], None));
        }
        if w.awaiting_report() {
            return Some((t.landing[7], None));
        }
        let cue = |s, k| (s, (!hide).then_some(k));
        // 나루의 증언은 신고창과 일기에서 읽는다. 첫 거리에서는 덧문까지 실제 줄을 따른다.
        let story = if r.chapter == Filed && x <= 930. {
            quiet
        } else {
            (goal(w, t), None)
        };
        // 검표구에서 길 안내가 눈앞의 공격을 덮지 않는다. 글을 꺼도 몸의 신호는 남는다.
        if r.chapter == Echo && !r.ability && !hide {
            for e in w.enemies.iter().filter(|e| e.hp > 0) {
                if cue::dread(e).is_some() {
                    return Some(tip(t.dread, 2));
                }
                if e.posted
                    && e.parries()
                    && !learned(w, Move::Parry)
                    && cue::glint(e, w.player.body, r.ground(&w.line.map)).is_some()
                {
                    return Some(tip(t.gleam, 2));
                }
            }
        }
        if !hide {
            if let Some(i) = w.east_hint() {
                return Some((t.east[i], None));
            }
        }
        if r.works_open() && !r.ability && w.player.grounded && !hide {
            let foot = w.player.body.bottom();
            let hint = match (foot, x) {
                (2160., 1240. ..1600.) if !r.finds.drained => Some(0),
                (2280. | 2400., 1240. ..1360.) | (2520., 972. ..1068.) => Some(1),
                (2720., 920. ..1120.) if !r.finds.drained => Some(2),
                (2720. | 2800., 700. ..1120.) if r.finds.drained => Some(3),
                _ => None,
            };
            if let Some(i) = hint {
                return Some((t.sluice[i], None));
            }
        }
        if let Some(place) = w.place() {
            use crate::station::Place::*;
            let n = match place {
                Press if r.finds.ticket => 2 + usize::from(r.finds.chart),
                Press => usize::from(w.press_lever()),
                Attic if r.finds.chart => 5 + usize::from(r.finds.ticket),
                Attic => 4,
                Ledger if !r.finds.ledger => return w.nearby().map(|_| (t.inspect[2], None)),
                Fold if !r.finds.fold => return w.nearby().map(|_| (t.inspect[3], None)),
                Ledger => 7,
                Fold => 8,
                Trap => 9,
                Bridge => 10,
                Letters if r.transfer_left > 0 => return Some((t.thread[14], None)),
                Letters => 11,
            };
            return Some((t.paths[n], None));
        }
        if r.chapter >= Dodge
            && r.finds.transfer
            && (975. ..1210.).contains(&x)
            && (2000. ..=2160.).contains(&w.player.body.bottom())
        {
            return Some((t.thread[14], None));
        }
        return Some(match r.chapter {
            Search => match r.opening {
                Opening {
                    beat: Beat::Walk,
                    still,
                    ..
                } => {
                    use crate::opening::{Claim, Target};
                    let o = r.opening;
                    if w.nearby() == Some(Target::Basket) {
                        return Some((t.glove[4], None));
                    }
                    if o.claim.has_blue()
                        && !o.speaking
                        && (48..168).contains(&o.age)
                        && w.player.body.bottom() == crate::opening::GALLERY
                        && (260. ..810.).contains(&x)
                    {
                        return Some((t.opening[2], None));
                    }
                    if w.at_guest() && o.claim == Claim::Paired {
                        return Some((t.glove[7], None));
                    }
                    if w.at_guest() {
                        return Some((t.meet[0], None));
                    }
                    if o.claim.has_blue() && o.age < 180 {
                        return Some((t.glove[6], None));
                    }
                    // 빈 승강장과 창구에선 걷기만으로 충분하다. 첫 디딤판 앞에서만 점프를 돕는다.
                    if !hide
                        && still > 35
                        && (810. ..880.).contains(&x)
                        && w.player.grounded
                        && w.player.body.bottom() == crate::opening::GALLERY
                        && !guide.knows(skill::JUMP)
                    {
                        return Some(tip(t.learn_jump[h], 1));
                    }
                    if o.claim == Claim::Asked && still > 55 {
                        return Some((t.glove[9], None));
                    }
                    if w.player.body.bottom() == w.line.map.start.y {
                        return if still < 45 {
                            None
                        } else if x < 120. {
                            Some((t.meet[4], None))
                        } else if x < 500. {
                            Some((t.meet[3], None))
                        } else {
                            Some((t.meet[5], None))
                        };
                    }
                    if hide || still < 150 {
                        return None;
                    }
                    if w.player.body.bottom() > 1500. && o.claim != Claim::Asked {
                        return Some((t.walk_back, None));
                    }
                    if x < 180. && !guide.knows(skill::MOVE) {
                        tip(t.learn_move[h], 5)
                    } else {
                        return None;
                    }
                }
                // 단의 말을 다 듣고도 서 있으면 걷는 법을 알린다.
                Opening {
                    beat: Beat::Scarf,
                    age,
                    ..
                } if age >= 150 => return None,
                Opening {
                    beat: Beat::Scarf, ..
                } => (t.opening[0], None),
                Opening {
                    beat: Beat::Pull,
                    age,
                    dan_left,
                    ..
                } if age < dan_left => (t.opening[0], None),
                // 이 줄을 당겨야 이야기가 이어진다. 조작 안내를 꺼도 남는다.
                Opening {
                    beat: Beat::Pull,
                    pull,
                    still,
                    age,
                    dan_left,
                    ..
                } if (pull == 0. && age >= dan_left + 12) || still > crate::opening::STILL => {
                    (t.learn_pull[h], None)
                }
                _ => story,
            },
            // 줄을 자르는 손과 떨어지는 집을 글로 가리지 않는다.
            Filed if crate::station::FILED - r.news < crate::opening::CUT + 16 => return None,
            Filed if r.news > 175 => (t.thread[0], None),
            // 신고는 main에서 시간을 멈추고 읽는다. 그 밑에서 같은 말을 흘려보내지 않는다.
            Filed if w.telling() => return None,
            // 신고를 듣고 나서야 뛰고 벤다. 갈 까닭이 먼저다.
            Filed if w.by_mechanic() => (t.meet[1], None),
            Filed if !hide && guide.lingering() => match guide.step(w) {
                Step::Move => tip(t.learn_move[h], 5),
                Step::Jump => tip(t.learn_jump[h], 1),
                Step::Attack => tip(t.learn_brick[h], 0),
                _ => story,
            },
            Filed if (530. ..650.).contains(&x) && w.bricked() && !guide.knows(skill::CUT) => {
                tip(t.learn_brick[h], 0)
            }
            Filed => story,
            Dodge if !r.slipped && r.news > 0 && w.by_pipe() => story,
            Dodge
                if !r.slipped
                    && r.steam_help.is_some_and(|left| left > 0)
                    && !hide
                    && !guide.knows(skill::EVADE) =>
            {
                tip(t.learn_slip[h], 2)
            }
            Dodge if !r.slipped => quiet,
            Dodge | Echo
                if w.pending_transfer_here()
                    || (r.chapter == Dodge && !r.shortcut && r.bell.is_some() && x < 1340.) =>
            {
                if !w.at_knot() {
                    cue(t.thread[10], 1)
                } else if hide {
                    story
                } else {
                    tip(t.learn_knot[h], 0)
                }
            }
            Dodge if r.shortcut => (t.thread[11], None),
            Dodge if r.bell.is_some() => quiet,
            Dodge if r.slipped && !hide => cue(t.thread[3], 1),
            Dodge => story,
            Echo if !r.ability && !r.gate => (t.return_device[0], None),
            Echo if !r.ability && x <= 2640. && r.freight_rise(0.) < 1. => {
                (t.return_device[1], None)
            }
            Echo if !r.ability && x <= 2640. => (t.thread[6], None),
            Echo if r.lending()
                && !hide
                && (x >= crate::station::BRINK || r.news == 0 && x >= crate::station::REACH) =>
            {
                tip(t.learn_hook[h], 4)
            }
            // 올이 다 내려온 뒤에 말한다.
            Echo if r.lending() && r.news > crate::station::LANDED => return None,
            Echo if w.by_lender() => (t.meet[1], None),
            Echo if r.lending() => quiet,
            Echo if r.returning && r.news > 0 => (t.thread[13], None),
            Echo if r.ability && r.news > 100 => tell(8),
            Echo if !r.gate && x > 2280. && w.echo.ready() && !hide => tip(t.learn_echo[h], 3),
            Echo if r.gate && x > 2640. => return None,
            Echo => story,
            Hook if w.at_device() => (t.meet[2], None),
            Hook if r.ability && w.player.body.y > 2600. && x < 480. && r.news > 0 => {
                if r.news > 115 || hide {
                    (t.return_device[2], None)
                } else {
                    tip(t.learn_echo[h], 3)
                }
            }
            Hook if !r.ability
                && !r.finds.drained
                && x < 300.
                && w.player.body.bottom() == 2160. =>
            {
                (t.return_device[3], None)
            }
            Hook if r.news > 115 => tell(9),
            Hook if r.news > 0 && !hide => tip(t.learn_aim[h], 4),
            Hook => return None,
        });
    }
    Some(match (r.room, r.chapter) {
        (Room::City, Search) => tell(0),
        (Room::City, Filed) if r.news > 145 => tell(2),
        (Room::City, Filed) if r.news > 75 => tell(3),
        // 문 앞에 이미 서 있다. 말이 끝나 문이 열리면 위로 미는 스틱이 먼저 빛난다.
        (Room::City, Filed) if r.news > 0 => (lines[4], (!hide && !w.telling()).then_some(5)),
        (Room::City, c) if c < Hook => tip(lines[5], 5),
        (Room::A, Filed) => tell(6),
        // 길을 막은 것을 지나는 법이라, 조작 안내를 꺼도 글은 남는다.
        (Room::B, _) if w.steamed() => (t.learn_slip[h], (!hide).then_some(2)),
        (Room::B, Dodge) if r.news > 0 => tell(7),
        (Room::C, Echo) if r.news > 125 => tell(8),
        (Room::C, Echo) if r.news > 0 => tip(t.learn_echo[h], 3),
        (Room::D, Hook) if r.news > 125 => tell(9),
        (Room::D, Hook) if r.news > 0 => tip(t.learn_aim[h], 4),
        (_, c) if c < Echo => {
            if hide {
                quiet
            } else {
                (goal(w, t), None)
            }
        }
        _ => return None,
    })
}
