//! 때리기 전의 신호. 쳐낼 수 있으면 누를 때 별이 한 번 번쩍이고, 없으면 준비 내내 가시 테가 맥박 친다.
//! 색보다 모양과 밝기, 움직임이 먼저다. 색을 못 가려도, 흑백이어도 둘이 갈린다.
use crate::{
    collision::Aabb,
    combat::Move,
    enemy::{Enemy, Kind, Pattern, Phase, Projectile, FLINCH},
    ground::Ground,
    hook::Rope,
    tuning::{DEFLECT, GLINT},
    world::World,
};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const INK: Color = Color::new(0.03, 0.04, 0.09, 0.92);
const DREAD: Color = Color::new(1., 0.42, 0.3, 1.);
/// 테의 밝은 심. 흑백에서도 바탕에서 떠오른다.
const CORE: Color = Color::new(1., 0.9, 0.8, 1.);
/// 가시 테가 한 번 뛰는 틱.
const BEAT: u8 = 14;

/// 쳐내려는 몸이 받을 수 있는 자리.
fn reach(me: Aabb) -> Aabb {
    Aabb::new(me.x - 14., me.y, me.w + 28., me.h)
}
/// 별이 뜬 뒤 지난 틱. 쳐낼 수 없거나 아직 멀면 없다.
pub fn glint(e: &Enemy, me: Aabb, ground: &dyn Ground) -> Option<u8> {
    if !e.parries() {
        return None;
    }
    e.due(reach(me), GLINT, ground).map(|due| GLINT - due)
}
/// 화면에 띄울 별. 큰 적에게 처음 끌려가는 동안에는 "닿는 순간 공격"을 알리므로, 회피하라는 별은 참는다.
/// 줄을 탄 공격은 적이 휘둘러도 맞지 않는다. 배운 뒤에는 둘 다 보고 고른다.
pub fn beckons(w: &World, i: usize) -> Option<u8> {
    let tow = matches!(w.line.rope, Rope::Stuck { foe: Some(f), .. } if f == i);
    if tow && !w.fight.knows(Move::Pierce) {
        return None;
    }
    glint(&w.enemies[i], w.player.body, w.route.ground(&w.line.map))
}
/// 앞의 공격이 피하는 동안 닿는가. 그림이 검을 앞에 겨눌지 정한다. 몸이 파고드는 만큼 앞까지 본다.
pub fn nears(e: &Enemy, me: Aabb, face: f32, ground: &dyn Ground) -> bool {
    const RUSH: f32 = 200.;
    let ahead = (e.body.mid() - me.mid()) * face > 0.;
    let path = Aabb::new(
        me.x - if face < 0. { RUSH } else { 0. },
        me.y,
        me.w + RUSH,
        me.h,
    );
    ahead && e.parries() && e.due(path, DEFLECT, ground).is_some()
}
/// 앞에서 오는 탄이 피하는 동안 닿는가.
pub fn flies_at(b: &Projectile, me: Aabb, face: f32) -> bool {
    let gap = (b.body.mid() - me.mid()) * face;
    let level = b.body.y < me.bottom() && b.body.bottom() > me.y;
    !b.reflected
        && level
        && b.vx * face < 0.
        && (0. ..b.vx.abs() * f32::from(DEFLECT) + 160.).contains(&gap)
}
/// 피해야만 하는 공격을 준비한 지 몇 틱인가. 닿는 순간까지 센다.
pub fn dread(e: &Enemy) -> Option<u8> {
    match (e.pattern, e.phase) {
        (Pattern::Slam, Phase::Tell) => Some(e.age),
        (Pattern::Slam, Phase::Attack) if e.danger().is_none() && e.age < 24 => {
            Some(e.tell_ticks() + e.age)
        }
        _ => None,
    }
}
/// 별의 반지름. 처음 세 틱에 터지고, 작게 남아 칠 때를 기다린다.
fn burst(t: u8) -> f32 {
    [20., 40., 52., 46., 38., 31., 25., 21., 18.]
        .get(usize::from(t))
        .copied()
        .unwrap_or(15.)
}
fn star(at: Vec2, long: f32, waist: f32, c: Color) {
    for i in 0..4 {
        let d = Vec2::from_angle(TAU * i as f32 / 4.);
        let side = d.perp() * waist;
        draw_triangle(at + d * long, at + side, at - side, c);
    }
}
pub fn draw_glint(e: &Enemy, t: u8) {
    let b = e.body;
    let lead = if e.kind == Kind::Boss { 16. } else { 8. };
    let at = vec2(b.mid() + e.face * (b.w * 0.5 + lead), b.y + b.h * 0.24);
    let r = burst(t);
    if t < 6 {
        // 옆으로 길게 뻗는 빛줄기.
        let w = r * 2.1;
        draw_line(at.x - w, at.y, at.x + w, at.y, 6., INK);
        draw_line(at.x - w, at.y, at.x + w, at.y, 2.5, WHITE);
    }
    star(at, r + 7., r * 0.26 + 5., INK);
    star(at, r, r * 0.26, WHITE);
}
/// 쳐내어 비틀거리는 작은 적의 머리 위를 도는 별 셋. 큰 적은 제 그림에 있다.
pub fn draw_daze(e: &Enemy, time: f32) {
    if e.phase != Phase::Stagger || e.daze <= FLINCH || !e.kind.spec().light {
        return;
    }
    for i in 0..3 {
        let a = time * 0.13 + i as f32 * TAU / 3.;
        let p = vec2(e.body.mid(), e.body.y - 22.) + vec2(a.cos() * 26., a.sin() * 7.);
        draw_poly(p.x, p.y, 4, 8.5, 0., INK);
        draw_poly(p.x, p.y, 4, 5.5, 0., Color::new(1., 0.93, 0.72, 1.));
    }
}
/// 몸을 두른 가시 테. 뛸 때마다 굵어졌다 가라앉는다. 몸보다 먼저 그린다.
pub fn draw_dread(e: &Enemy, t: u8) {
    let k = beat(t);
    let b = e.body;
    let (mid, size) = (
        vec2(b.mid(), b.bottom() - 78.),
        vec2(92., 88.) * (1. + 0.1 * k),
    );
    let point = |i: usize| {
        let long = if i.is_multiple_of(2) { 1. } else { 1.24 };
        mid + Vec2::from_angle(TAU * i as f32 / 32.) * size * long
    };
    for (wide, c) in [
        (8. + 7. * k, INK),
        (4. + 7. * k, DREAD),
        (1. + 3. * k, CORE),
    ] {
        for i in 0..32 {
            let (a, z) = (point(i), point(i + 1));
            // 발밑의 돌 위로는 두르지 않는다.
            if a.y.max(z.y) > b.bottom() {
                continue;
            }
            draw_line(a.x, a.y, z.x, z.y, wide, c);
            draw_circle(a.x, a.y, wide * 0.5, c);
        }
    }
}
/// 막지 못한다는 굵은 가위표. 쳐낼 수 있는 적의 느낌표 자리에 뜬다.
pub fn draw_cross(e: &Enemy, t: u8) {
    let at = vec2(e.body.mid() + e.face * 40., e.body.bottom() - 166.);
    let r = 13. + 5. * beat(t);
    for (out, wide, c) in [(3., 14., INK), (0., 8., WHITE)] {
        for d in [vec2(1., 1.), vec2(1., -1.)] {
            let d = d.normalize() * (r + out);
            draw_line(at.x - d.x, at.y - d.y, at.x + d.x, at.y + d.y, wide, c);
        }
    }
}
/// 찍힐 자리. 빗금이 그어진 굵은 테라 쳐낼 수 있는 자리의 얇은 받침과 갈린다.
pub fn draw_doom(r: Aabb, t: u8) {
    let k = beat(t);
    let tall = 14. + 8. * k;
    let y = r.bottom() - tall;
    draw_rectangle(r.x - 3., y - 3., r.w + 6., tall + 6., INK);
    let n = (r.w / 14.) as i32;
    for i in 0..n {
        let x = r.x + 14. * i as f32;
        let (a, b) = (vec2(x, r.bottom()), vec2(x + 8., r.bottom()));
        let up = vec2(6., -tall);
        draw_triangle(a, b, a + up, DREAD);
        draw_triangle(b, b + up, a + up, DREAD);
    }
}
/// 맥박. 뛰는 틱에 1이고 다음까지 가라앉는다.
fn beat(t: u8) -> f32 {
    (1. - f32::from(t % BEAT) / f32::from(BEAT)).powi(2)
}
/// 가시 테가 뛰는 틱인가. 소리가 함께 난다.
pub fn thumps(t: u8) -> bool {
    t.is_multiple_of(BEAT)
}
