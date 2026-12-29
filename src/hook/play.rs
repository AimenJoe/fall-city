use super::{
    draw::Show,
    foe::{Mood, Way, AGAIN, DROPS},
    sound::Sounds,
    Event, Stage,
};
use crate::{
    combat::{Motion, Move},
    cue,
    enemy::{Enemy, Kind, Pattern, Phase},
    world::World,
};
use macroquad::math::{vec2, Vec2};
use std::f32::consts::{PI, TAU};
/// 방의 적에게서 앞 틱에 본 것. 맞고 쓰러지는 그림은 규칙이 지운 뒤에도 이어진다.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    hp: u8,
    flash: u8,
    fallen: u16,
    flung: bool,
    /// 이번 공격의 별을 이미 알렸다.
    glinted: bool,
}
pub struct Play {
    pub show: Show,
    sounds: Sounds,
    seen: Vec<Seen>,
}
/// 규칙의 적을 그림의 적에 옮긴다. 규칙은 읽기만 하고, 그림에 알릴 일을 돌려준다.
fn cast(seen: &mut Vec<Seen>, enemies: &[Enemy], s: &mut Stage) -> Vec<Event> {
    let mut events = vec![];
    if seen.len() != enemies.len() {
        *seen = enemies
            .iter()
            .map(|e| Seen {
                hp: e.hp,
                fallen: if e.hp == 0 { u16::MAX } else { 0 },
                ..Seen::default()
            })
            .collect();
    }
    for ((e, f), old) in enemies.iter().zip(&mut s.foes).zip(seen) {
        f.notice = e.tell_ticks().into();
        f.springs = e.kind == Kind::Leaper;
        f.way = match e.pattern {
            Pattern::Rush => Way::Rush,
            Pattern::Slam => Way::Drop,
            Pattern::Double => Way::Twice,
            Pattern::Leap => Way::Leap,
            Pattern::Swipe | Pattern::Shot => Way::Bite,
        };
        let struck = e.hp < old.hp;
        old.flash = if struck {
            7
        } else {
            old.flash.saturating_sub(1)
        };
        f.flash = old.flash;
        let drawn = matches!(e.kind, Kind::Patrol | Kind::Leaper | Kind::Boss);
        if !drawn {
            // 허수아비와 나는 적은 제 그림이 따로 있다.
            f.age = u16::MAX;
        } else if e.hp == 0 {
            if struck {
                events.push(Event::Burst(f.mid(), e.kind == Kind::Boss));
            } else {
                old.fallen = old.fallen.saturating_add(1);
            }
            (f.mood, f.age) = (Mood::Dead, old.fallen);
        } else if struck && old.flung && !e.flung() {
            events.push(Event::Smash(f.mid()));
        }
        if f.mood == Mood::Stunned && e.motion == Motion::Free && e.light() {
            // 한 대 맞고 움찔한 것이다. 뒤집히는 것은 떠오른 몸뿐이다.
            f.mood = Mood::Rest;
        }
        // 추가 바닥에 닿는 틱. 규칙이 아프게 하는 틱과 같다.
        let blow = match f.way {
            Way::Twice => e.age == 0 || u16::from(e.age) == AGAIN,
            Way::Drop => u16::from(e.age) == DROPS,
            _ => false,
        };
        if blow && e.hp > 0 && e.phase == Phase::Attack {
            events.push(Event::Slam(f.at + f.size() * vec2(0.5 + 0.9 * f.face, 1.)));
        }
        (old.hp, old.flung) = (e.hp, e.flung());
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
    pub fn tick(&mut self, w: &mut World, quiet: bool) {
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
        let stars: Vec<bool> = (0..w.enemies.len())
            .map(|i| cue::beckons(w, i).is_some())
            .collect();
        let s = &mut w.line;
        s.freeze = w.freeze;
        if s.ticks == 0 {
            self.show.reset(s);
            self.seen.clear();
        }
        for ((e, old), star) in w.enemies.iter().zip(&mut self.seen).zip(stars) {
            let at = vec2(e.body.mid(), e.body.y);
            if e.hp > 0 && cue::dread(e).is_some_and(cue::thumps) {
                s.events.push(Event::Dread(at));
            }
            if !e.parries() {
                old.glinted = false;
            } else if !old.glinted && star {
                old.glinted = true;
                s.events.push(Event::Glint(at));
            }
        }
        // 소리는 규칙이 내던 것만 낸다.
        for e in cast(&mut self.seen, &w.enemies, s) {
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
            s.events.push(Event::Land(feet, w.player.impact));
        }
        if !rewinding && !h.ground && h.was.y > h.at.y && stood {
            s.events.push(Event::Jump(feet));
        }
        if w.player.attack_age == Some(0) {
            s.events.push(Event::Slash);
        }
        if h.hurt == 45 {
            s.events.push(Event::Hurt(h.chest()));
        }
        for e in s.events.drain(..) {
            self.show.feel(e);
            if !quiet {
                self.sounds.play(e);
            }
        }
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
        self.show.dodge(s, p.dash, p.dash_invul > 0, back, wary);
        // 검을 휘둘러 맞부딪친 것은 베는 몸짓이 있다.
        let caught = w.fight.just(Move::Parry) || w.fight.just(Move::Reflect);
        if caught && p.attack_age.is_none() {
            self.show.deflect();
        }
        self.show.recall(s, w.echo.rewind());
        self.show.tick(s);
        self.show.crumbs(s);
        self.show.watch(&w.enemies);
        w.echo.paint(self.show.imprint(s));
    }
    /// 맞고 때린 멈춤 동안. 몸은 서 있고 불꽃과 흔들림만 흐른다.
    pub fn still(&mut self, w: &mut World) {
        let s = &mut w.line;
        if s.ticks == 0 {
            // 쓰러져 거점으로 돌아왔다. 흩어졌던 실이 모여 몸이 된다.
            self.show.reset(s);
            self.seen.clear();
            self.show.feel(Event::Wake(s.hero.chest()));
        }
        s.freeze = w.freeze.max(1);
        s.hero.was = s.hero.at;
        for f in &mut s.foes {
            f.was = f.at;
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
    use crate::{input::Actions, scene::Scene, tuning::Tuning};
    /// 규칙이 아프게 하기 시작하는 틱에 추도 바닥에 닿는다.
    #[test]
    fn the_weight_lands_on_the_tick_that_hurts() {
        let mut w = World::new(Scene::Boss);
        w.player.body.x = 520.;
        let (mut seen, mut armed, mut blows) = (vec![], false, 0);
        for _ in 0..600 {
            w.player.hurt = 250;
            w.step(Actions::default(), Tuning::default());
            let lands = cast(&mut seen, &w.enemies, &mut w.line)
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
        w.step(Actions::default(), t);
        cast(&mut seen, &w.enemies, &mut w.line);
        w.enemies[0].hp -= 1;
        assert!(cast(&mut seen, &w.enemies, &mut w.line).is_empty());
        assert_eq!(w.line.foes[0].flash, 7);
        w.enemies[0].hp = 0;
        let events = cast(&mut seen, &w.enemies, &mut w.line);
        assert!(matches!(events[..], [Event::Burst(_, true)]));
        for age in 1..200 {
            w.step(Actions::default(), t);
            assert!(cast(&mut seen, &w.enemies, &mut w.line).is_empty());
            let f = &w.line.foes[0];
            assert_eq!((f.mood, f.age), (Mood::Dead, age));
        }
    }
}
