//! 정해 둔 입력으로 장면과 방을 돌려, 지금의 규칙이 내는 결과를 `golden.txt`와 견준다.
//! 구조만 바꾸는 커밋은 이 파일을 건드리지 않는다. 동작을 일부러 바꿨을 때만
//! `GOLDEN_WRITE=1 cargo test golden`으로 다시 쓰고, 바뀐 줄의 까닭을 커밋에 적는다.
use crate::{
    combat::Weapon,
    enemy::Enemy,
    input::Actions,
    route::Room::{self, *},
    scene::Scene,
    tuning::Tuning,
    world::{Event, World},
};
use macroquad::math::{vec2, Vec2};
use std::fmt::Write;

const TICKS: u64 = 600;
const EVERY: u64 = 60;

#[derive(Clone, Copy, Debug)]
enum Script {
    Roam,
    Fight,
    Hook,
}

/// 삼각함수를 쓰지 않는 여덟 방향.
const AROUND: [Vec2; 8] = [
    vec2(0., -1.),
    vec2(0.7, -0.7),
    vec2(1., 0.),
    vec2(0.7, 0.7),
    vec2(-0.7, -0.7),
    vec2(-1., 0.),
    vec2(0., 0.),
    vec2(-0.7, 0.7),
];

fn press(script: Script, n: u64, w: &World) -> Actions {
    let mut a = Actions::default();
    match script {
        Script::Roam => {
            a.axis = [1., 1., 1., 0., -1., 1.][(n / 70 % 6) as usize];
            a.jump = n % 50 == 20;
            a.jump_held = n % 50 >= 20 && n % 50 < 36;
            a.drop = n % 150 == 70;
            a.dodge = n % 170 == 90;
            a.echo = n % 230 == 200;
            a.attack = n % 45 == 5;
        }
        Script::Fight => {
            let x = w.player.body.mid();
            let gap = w
                .enemies
                .iter()
                .filter(|e| e.hp > 0)
                .map(|e| e.body.mid() - x)
                .min_by(|a, b| a.abs().total_cmp(&b.abs()));
            a.axis = gap.map_or(1., |g| if g.abs() > 46. { g.signum() } else { 0. });
            a.attack = n.is_multiple_of(13);
            a.aim = [0, 0, 0, -1, 0, 1][(n / 26 % 6) as usize];
            a.jump = n % 110 == 60;
            a.jump_held = n % 110 >= 60 && n % 110 < 75;
            a.dodge = n % 140 == 120;
        }
        Script::Hook => {
            a.axis = [1., 0., 1., -1.][(n / 80 % 4) as usize];
            a.hook = n % 44 == 4;
            a.hook_held = n % 44 >= 4 && n % 44 < 34;
            a.lean = AROUND[(n / 44 % 8) as usize];
            a.attack = n % 31 == 25;
            a.jump = n % 97 == 50;
        }
    }
    a
}

fn foe(e: &Enemy) -> String {
    format!(
        "{:?}/{:?}/{:?}/{:?} hp{} {:.2} {:.2}",
        e.kind, e.phase, e.motion, e.pattern, e.hp, e.body.x, e.body.y
    )
}

fn run(out: &mut String, name: &str, mut w: World, script: Script) {
    let mut seen = [0_u32; 6];
    let mut felt = 0;
    let mut trail = 0_f64;
    writeln!(out, "# {name} {script:?} {:?}", w.weapon).unwrap();
    for n in 0..TICKS {
        w.step(press(script, n, &w), Tuning::default());
        for e in w.events.drain(..) {
            seen[match e {
                Event::Hit => 0,
                Event::Hurt => 1,
                Event::Parry => 2,
                Event::Win => 3,
                Event::Lift | Event::Rewind => 4,
                Event::Unlock => 5,
            }] += 1;
        }
        felt += w.line.events.len();
        let p = &w.player;
        // 표본 사이에서 달라진 것도 드러나게, 지나온 자리를 틱마다 더한다.
        trail += f64::from(p.body.x + p.body.y);
        if (n + 1) % EVERY != 0 {
            continue;
        }
        // 도시에서는 화면 가까이의 적만 적는다. 한 화면 방에서는 모두다.
        let near = |e: &&Enemy| (e.body.x - p.body.x).abs() <= 960.;
        let foes: Vec<_> = w.enemies.iter().filter(near).map(foe).collect();
        writeln!(
            out,
            "{} {:?} {:.2} {:.2} {:.2} {:.2} hp{} chain{} at{:?} | {:?} felt{felt} {} {} {} | {} | {trail:.0}",
            w.ticks,
            w.route.room,
            p.body.x,
            p.body.y,
            p.vx,
            p.vy,
            p.hp,
            p.chain,
            w.route.checkpoint,
            seen,
            w.fight.seen,
            w.echo.uses,
            w.line.hooks,
            foes.join(", "),
        )
        .unwrap();
    }
}

fn resting(room: Room) -> World {
    let mut w = World::new(Scene::Explore);
    w.route.checkpoint = room;
    w.route.ability = room != A;
    w.route.shortcut = matches!(room, D | E);
    w.wake();
    w
}

fn traces() -> String {
    let mut out = String::new();
    for (s, scene) in Scene::ALL.into_iter().enumerate() {
        for script in [Script::Roam, Script::Fight, Script::Hook] {
            run(&mut out, &format!("scene {s}"), World::new(scene), script);
        }
    }
    for room in [A, B, C, D, E, F] {
        for (script, weapon) in [
            (Script::Roam, Weapon::Sword),
            (Script::Fight, Weapon::Spear),
            (Script::Fight, Weapon::Hammer),
            (Script::Hook, Weapon::Sword),
        ] {
            let mut w = resting(room);
            w.weapon = weapon;
            run(&mut out, &format!("room {room:?}"), w, script);
        }
    }
    out
}

/// 소수는 조금 달라도 같다고 본다. 삼각함수의 끝자리는 기계마다 다를 수 있다.
fn same(a: &str, b: &str) -> bool {
    let (a, b): (Vec<_>, Vec<_>) = (a.split(' ').collect(), b.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(a, b)| {
            let number = |s: &str| s.trim_end_matches(',').parse::<f64>().ok();
            a == b
                || a.contains('.')
                    && matches!((number(a), number(b)), (Some(a), Some(b)) if (a - b).abs() <= 0.05)
                || matches!((number(a), number(b)), (Some(a), Some(b)) if a > 9999. && (a - b).abs() <= 5.)
        })
}

#[test]
fn golden_traces_hold() {
    let now = traces();
    if std::env::var_os("GOLDEN_WRITE").is_some() {
        std::fs::write("src/golden.txt", &now).unwrap();
        return;
    }
    let old = include_str!("golden.txt");
    let mut title = "";
    for (now, old) in now.lines().zip(old.lines()) {
        if now.starts_with('#') {
            title = now;
        }
        assert!(same(now, old), "{title}\n지금 {now}\n전에 {old}");
    }
    assert_eq!(now.lines().count(), old.lines().count());
}
