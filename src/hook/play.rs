use super::{
    draw::{Imprint, Show},
    foe::{Foe, Way, AGAIN, DROPS},
    sound::Sounds,
    Event, Stage,
};
use crate::{
    combat::Move,
    cue,
    enemy::{Enemy, Kind, Phase},
    world::World,
};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::{PI, TAU};
/// 앞 틱에 적에게서 본 것. 소리와 불꽃을 한 번만 낸다.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    flung: bool,
    /// 이번 공격의 별을 이미 알렸다.
    glinted: bool,
}
pub struct Play {
    pub show: Show,
    sounds: Sounds,
    seen: Vec<Seen>,
}
/// 검표판이 올라올 때 같은 순찰과 같은 공격이 두 번째 칸으로 이동한다.
fn warnings(seen: &mut Vec<Seen>, w: &World, events: &mut Vec<Event>) {
    if let [boss, watch] = w.enemies.as_slice() {
        if seen.len() == 1 && boss.kind == Kind::Boss && watch.posted {
            seen.insert(0, Seen::default());
        }
    }
    for (e, old) in w.enemies.iter().zip(seen.iter_mut()) {
        let at = vec2(e.body.mid(), e.body.y);
        if e.hp > 0 && cue::dread(e).is_some_and(cue::thumps) {
            events.push(Event::Dread(at));
        }
        if !e.parries() {
            old.glinted = false;
        } else if !old.glinted
            && cue::glint(e, w.player.body, w.route.ground(&w.line.map)).is_some()
        {
            old.glinted = true;
            events.push(Event::Glint(at));
        }
    }
}
/// 적이 맞고 부서지고 내리친 것을 그림에 알릴 일로 바꾼다.
fn cast(seen: &mut Vec<Seen>, enemies: &[Enemy], foes: &[Foe]) -> Vec<Event> {
    let mut events = vec![];
    if seen.len() != enemies.len() {
        *seen = vec![Seen::default(); enemies.len()];
    }
    for ((e, f), old) in enemies.iter().zip(foes).zip(seen) {
        if e.crawls() && f.struck() {
            if e.hp == 0 {
                events.push(Event::Burst(f.mid(), e.kind == Kind::Boss));
            } else if old.flung && !e.flung() {
                events.push(Event::Smash(f.mid()));
            }
        }
        // 추가 바닥에 닿는 틱. 규칙이 아프게 하는 틱과 같다.
        let blow = match f.way {
            Way::Twice => e.age == 0 || u16::from(e.age) == AGAIN,
            Way::Drop => u16::from(e.age) == DROPS,
            Way::Smash | Way::Bite | Way::Leap | Way::Rush => false,
        };
        if blow && e.hp > 0 && e.phase == Phase::Attack {
            events.push(Event::Slam(f.at + f.size() * vec2(0.5 + 0.9 * f.face, 1.)));
        }
        old.flung = e.flung();
    }
    events
}
/// 주인공에게서 `to`가 있는 쪽의 각도.
fn bearing(w: &World, to: Vec2) -> f32 {
    let b = &w.player.body;
    (to - vec2(b.mid(), b.y + 20.)).to_angle()
}
impl Play {
    pub async fn new(s: &Stage) -> Self {
        Self {
            show: Show::new(s),
            sounds: Sounds::load().await,
            seen: vec![],
        }
    }
    /// 한 틱을 보고 듣는다. 이 틱에 그린 모습을 돌려주면 앱이 자취에 끼워 둔다.
    #[must_use]
    pub fn tick(&mut self, w: &World, quiet: bool) -> Imprint {
        // 거점에서 다시 서면 멀리서 가리키던 종은 잊는다.
        if w.line.ticks == 0 {
            self.show.goal = None;
        }
        // 온 도시의 길을 재므로 1초에 세 번만 한다.
        if w.ticks.is_multiple_of(20) || self.show.goal.is_none() || !w.route.room.open() {
            let old = self.show.goal;
            self.show.goal = w.way(old.map(|g| g.bell));
            if old.is_none() {
                self.show.point = self.show.goal.map_or(0., |g| bearing(w, g.turn));
            }
        }
        if let Some(g) = self.show.goal {
            let gap = (bearing(w, g.turn) - self.show.point + PI).rem_euclid(TAU) - PI;
            self.show.point += gap * 0.12;
        }
        let s = &w.line;
        // 규칙이 낸 일 뒤에, 여기서 알아본 일을 잇는다.
        let mut events = s.events.clone();
        if s.ticks == 0 {
            self.show.reset(s);
            self.seen.clear();
        }
        warnings(&mut self.seen, w, &mut events);
        // 소리는 규칙이 내던 것만 낸다.
        for e in cast(&mut self.seen, &w.enemies, &s.foes) {
            self.show.feel(e);
        }
        self.show.follow(s);
        let h = &s.hero;
        // 앞 틱에 바닥을 딛고 있었는가.
        let was = crate::collision::Aabb::new(h.was.x + 1., h.was.y + 14., 28., 48.);
        let stood = w.route.ground(&s.map).stands(&was);
        let feet = h.at + vec2(15., 62.);
        // 되짚어 가는 것은 뛰거나 내려앉는 것이 아니다.
        let rewinding = w.echo.rewind().is_some();
        if !rewinding && h.ground && h.was.y < h.at.y {
            events.push(Event::Land(feet, w.player.impact));
        }
        if !rewinding && !h.ground && h.was.y > h.at.y && stood {
            events.push(Event::Jump(feet));
        }
        if w.player.attack_age == Some(0) {
            events.push(Event::Slash);
        }
        if h.hurt == 45 {
            events.push(Event::Hurt(h.chest()));
        }
        for e in events {
            self.show.feel(e);
            if !quiet {
                self.sounds.play(e);
            }
        }
        if !quiet {
            if let Some(o) = w.opening() {
                self.sounds.laundry(o);
            }
        }
        self.show.bare = w.opening().is_some();
        self.show.arms(!w.unarmed());
        self.show.hauling = w
            .opening()
            .filter(|o| o.beat == crate::opening::Beat::Pull)
            .map(|o| o.pull);
        let p = &w.player;
        let back = p.evade != crate::player::Evade::Lunge && p.vx * p.face < 0.;
        let ground = w.route.ground(&s.map);
        let wary = p.dash > 0
            && w.enemies
                .iter()
                .any(|e| cue::nears(e, p.body, p.face, ground))
            || w.projectiles
                .iter()
                .any(|b| cue::flies_at(b, p.body, p.face));
        self.show.dodge(
            s,
            p.dash,
            p.dash_invul > 0,
            back,
            wary,
            p.evade == crate::player::Evade::Back && p.grounded,
        );
        // 검을 휘둘러 맞부딪친 것은 베는 몸짓이 있다.
        let caught = w.fight.just(Move::Parry) || w.fight.just(Move::Reflect);
        if caught && p.attack_age.is_none() {
            self.show.deflect();
        }
        self.show.recall(s, w.echo.rewind());
        self.show.tick(s);
        self.show.crumbs(s);
        self.show.watch(&w.enemies);
        self.show.imprint(s)
    }
    /// 맞고 때린 멈춤 동안. 몸은 서 있고 불꽃과 흔들림만 흐른다.
    pub fn still(&mut self, w: &World) {
        let s = &w.line;
        if s.ticks == 0 {
            // 쓰러져 거점으로 돌아왔다. 흩어졌던 실이 모여 몸이 된다.
            self.show.reset(s);
            self.seen.clear();
            self.show.feel(Event::Wake(s.hero.chest()));
        }
        self.show.tick(s);
    }
    #[cfg(target_arch = "wasm32")]
    pub fn publish(&self, s: &Stage, panel: &crate::interface::Panel) {
        #[link(wasm_import_module = "env")]
        extern "C" {
            fn fall_city_hook(
                tick: u32,
                x: f32,
                y: f32,
                vx: f32,
                vy: f32,
                ground: u32,
                hanging: u32,
                hooks: u32,
                flings: u32,
                throws: u32,
                bells: u32,
                hp: u32,
                holding: u32,
                paused: u32,
                pose: u32,
                chain: u32,
            );
        }

        unsafe {
            fall_city_hook(
                s.ticks as u32,
                s.hero.at.x,
                s.hero.at.y,
                s.hero.v.x,
                s.hero.v.y,
                s.hero.ground as u32,
                s.hanging() as u32,
                s.hooks,
                s.flings,
                s.throws,
                s.rung() as u32,
                s.hero.hp as u32,
                s.hero.holding.is_some() as u32,
                (panel.page != crate::interface::Page::Play
                    || macroquad::prelude::screen_height() > macroquad::prelude::screen_width())
                    as u32,
                self.show.pose(s, 1.) as u32,
                s.hero.chain as u32,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enemy::Pattern, hook::foe::Mood, input::Actions, scene::Scene, tuning::Tuning};
    #[test]
    fn one_chime_per_swipe_even_as_the_gate_opens() {
        let mut w = World::story();
        w.player.body.x = 2240.;
        w.player.body.y = 2112.;
        let mut watch = Enemy::at(Kind::Patrol, vec2(2320., 2160.));
        watch.posted = true;
        watch.face = -1.;
        watch.phase = Phase::Tell;
        watch.age = 17;
        w.enemies = vec![watch];
        let mut seen = vec![Seen::default()];
        let mut events = vec![];
        warnings(&mut seen, &w, &mut events);
        assert_eq!(events.len(), 1);
        w.enemies.insert(0, Enemy::gatekeeper(vec2(3080., 2160.)));
        warnings(&mut seen, &w, &mut events);
        assert!(seen[1].glinted && !seen[0].glinted);
        for x in [2297.92, 2302.42, 2306.92, 2311.42] {
            w.player.body.x = x;
            assert_eq!(
                cue::glint(&w.enemies[1], w.player.body, w.route.ground(&w.line.map)),
                None
            );
            warnings(&mut seen, &w, &mut events);
        }
        assert_eq!(events.len(), 1);
        w.enemies[1].phase = Phase::Recover;
        warnings(&mut seen, &w, &mut events);
        w.enemies[1].phase = Phase::Tell;
        w.player.body.x = 2240.;
        warnings(&mut seen, &w, &mut events);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Glint(_)))
                .count(),
            2
        );
    }
    /// 규칙이 아프게 하기 시작하는 틱에 추도 바닥에 닿는다.
    #[test]
    fn the_weight_lands_on_the_tick_that_hurts() {
        let mut w = World::new(Scene::Boss);
        w.player.body.x = 520.;
        let (mut seen, mut armed, mut blows) = (vec![], false, 0);
        for _ in 0..600 {
            w.player.hurt = 250;
            w.step(Actions::default(), Tuning::default());
            let lands = cast(&mut seen, &w.enemies, &w.line.foes)
                .iter()
                .any(|e| matches!(e, Event::Slam(_)));
            let e = &w.enemies[0];
            let hurts = e.danger().is_some() && e.pattern != Pattern::Rush;
            assert_eq!(lands, hurts && !armed, "{:?} {}", e.pattern, e.age);
            (armed, blows) = (hurts, blows + u32::from(lands));
            assert_eq!(w.line.foes[0].tell(), u16::from(e.tell_ticks()));
        }
        assert!(blows >= 6, "{blows}");
    }
    /// 규칙이 지운 적도 그림에서는 맞고, 부서지고, 마저 쓰러진다.
    #[test]
    fn a_beaten_foe_flashes_and_falls() {
        let mut w = World::new(Scene::Boss);
        let t = Tuning::default();
        let mut seen = vec![];
        let mut look = |w: &mut World| {
            w.line.dress(&w.enemies, 0);
            cast(&mut seen, &w.enemies, &w.line.foes)
        };
        w.step(Actions::default(), t);
        w.enemies[0].hp -= 1;
        assert!(look(&mut w).is_empty());
        assert_eq!(w.line.foes[0].flash, 7);
        w.enemies[0].hp = 0;
        let events = look(&mut w);
        assert!(matches!(events[..], [Event::Burst(_, true)]));
        for age in 1..200 {
            // 판이 끝나면 틱도 멎는다. 여기서는 마저 쓰러지는 것을 본다.
            w.cleared = false;
            w.step(Actions::default(), t);
            assert!(cast(&mut vec![], &w.enemies, &w.line.foes).is_empty());
            let f = &w.line.foes[0];
            assert_eq!((f.mood, f.age), (Mood::Dead, age));
        }
    }
    /// 틱을 마친 월드에는 그림이 읽을 멈춤이 이미 적혀 있다. 게임만 아는 상태는 없다.
    #[test]
    fn the_rules_leave_nothing_for_the_screen_to_write() {
        let mut w = World::new(Scene::Dummy);
        w.player.body.x = 275.;
        let (mut stopped, mut ran) = (0, 0);
        for n in 0..90 {
            let before = w.ticks;
            let a = Actions {
                attack: n % 30 == 0,
                ..Default::default()
            };
            w.step(a, Tuning::default());
            if w.ticks == before {
                assert_eq!(w.line.freeze, w.freeze.max(1));
                assert_eq!(w.line.hero.was, w.line.hero.at);
                stopped += 1;
            } else {
                assert_eq!(w.line.freeze, w.freeze);
                ran += 1;
            }
        }
        assert!(stopped > 5 && ran > 50, "{stopped} {ran}");
    }
}
