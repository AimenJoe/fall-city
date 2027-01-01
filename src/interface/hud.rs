//! 놀이 화면에 붙어 있는 것들: 체력, 버튼, 조이스틱, 종 화살표, 글. 엔진을 부르지 않고 자리표에 적기만 한다.
use super::{
    button, corner,
    seats::{Brush, Item, Shape, Sheet, Stroke},
    signs::{dots, foot, Signs, EACH},
    BRASS, DODGE, ICE, INK, LILAC,
};
use crate::text::{page_at, Caption, Scroll};
use macroquad::prelude::*;
#[cfg(test)]
mod tests;

const NIGHT: Color = color_u8!(8, 15, 24, 255);
/// 화살표의 동그라미에서 뾰족한 끝까지를 감싸는 원. 가운데가 가리키는 쪽으로 치우쳐 있다.
const ARROW: (f32, f32) = (11., 34.);

/// 조이스틱의 가운데가 이보다 높으면 시계에 닿는다.
const STICK: f32 = 100. + 103. + 1.;

/// 다음 종이 있는 쪽. 모두 이 화면의 자리다.
#[derive(Clone, Copy, Debug)]
pub struct Lead {
    pub me: Vec2,
    pub bell: Vec2,
    /// 길이 이어지는 쪽(라디안).
    pub way: f32,
}
/// 월드와 손에서 읽은 것.
#[derive(Clone, Debug)]
pub(super) struct Gauge {
    pub chapter: crate::station::Chapter,
    /// 올의 갈고리를 빌려 쓰는 동안. 아직 내 것이 아니어도 버튼이 나온다.
    pub lent: bool,
    pub echo_open: bool,
    /// 첫 장면에서 듣지 않는 조작. 공격과 점프다.
    pub deaf: [bool; 2],
    pub width: f32,
    /// 화면 양쪽에서 노치가 가리는 만큼.
    pub inset: [f32; 2],
    pub touch: bool,
    pub large: bool,
    pub swapped: bool,
    pub ticks: u64,
    pub hp: u8,
    /// 잔상이 찬 몫과, 쓸 수 있는가.
    pub charge: f32,
    pub ready: bool,
    pub marks: usize,
    pub cooldown: u8,
    /// 지금 회피하면 갈 쪽.
    pub slip: f32,
    pub held: [bool; 5],
    pub stick: Option<(Vec2, Vec2)>,
    /// 안내가 말하는 버튼.
    pub key: Option<usize>,
    pub first_aims: bool,
    pub first_move: bool,
    /// 버튼 밑에 드는 조준 표시의 자리.
    pub aimed: Option<Vec2>,
    /// 소요가 펼친 지도의 화면상 중심. 실제 키 위치나 판정에는 쓰지 않는다.
    pub paper: Option<Vec2>,
    pub lead: Option<Lead>,
    /// 안내의 장과, 다른 글의 장을 넘기는 시계.
    pub page: usize,
    pub clock: f32,
}
/// 버튼 차례 `i`가 하는 일.
pub(super) fn action(swapped: bool, i: usize) -> usize {
    if swapped && i < 2 {
        1 - i
    } else {
        i
    }
}
/// 터치 버튼 안의 그림. 차례는 공격, 점프, 회피, 잔상, 갈고리다. 원점에 그린다.
pub(super) fn emblem(act: usize, c: Color) -> Vec<Stroke> {
    let mut ink = vec![];
    let mut b = Brush::on(&mut ink);
    match act {
        0 => {
            let d = vec2(1., -1.);
            let a = -d * 9.;
            b.wedge([a + vec2(-5., -5.), a + vec2(5., 5.), d * 25.], c);
            b.line(a, -d * 21., 5., c);
            b.line(a - vec2(10., 10.), a + vec2(10., 10.), 4., c);
            b.diamond(vec2(-22., 22.), 4., c);
        }
        1 => {
            for dy in [-7., 6.] {
                let a = vec2(0., dy - 9.);
                for d in [-1., 1.] {
                    b.line(a, a + vec2(d * 15., 15.), 4., c)
                }
            }
        }
        2 => slip(&mut b, Vec2::ZERO, -1., c),
        4 => {
            let d = vec2(0.707, -0.707);
            b.ring(Vec2::ZERO, 10., 5., c);
            b.line(-d * 7., -d * 28., 4., c);
            b.wedge([d * 32., d * 9. + d.perp() * 8., d * 9. - d.perp() * 8.], c);
        }
        _ => {
            for dx in [-7., 7.] {
                b.ring(vec2(dx, 0.), 13., 4., c)
            }
            b.diamond(Vec2::ZERO, 5., c);
        }
    }
    ink
}
/// 회피의 겹친 꺾쇠. `dir`은 지금 누르면 몸이 갈 쪽이다.
fn slip(b: &mut Brush, p: Vec2, dir: f32, c: Color) {
    for dx in [-10., 4.] {
        let a = p + vec2(dir * (dx + 9.), 0.);
        for d in [-1., 1.] {
            b.line(a, a + vec2(dir * -12., d * 15.), 4., c)
        }
    }
}
/// 잔상이 이어 줄 베기의 수. 맞힌 것이 있을 때만 나오고, 채운 것과 빈 것으로 읽힌다.
fn marks(out: &mut Sheet, item: Item, n: usize, p: Vec2, gap: f32) {
    let all = crate::shade::MARKS;
    let half = (all - 1) as f32 * 0.5;
    let wide = gap * half + 9.;
    // 비어 있어도 자리는 비워 둔다. 싸우다 갑자기 나타나 무엇을 덮지 않는다.
    let mut b = out.take(
        item,
        Shape::Slab(Rect::new(p.x - wide, p.y - 9., 2. * wide, 18.)),
    );
    for k in 0..if n > 0 { all } else { 0 } {
        let q = vec2(p.x + (k as f32 - half) * gap, p.y);
        b.diamond(q, 9., INK);
        b.diamond(q, 7., if k < n { WHITE } else { DARKGRAY });
    }
}
pub(super) fn compose(g: &Gauge, signs: &Signs) -> Sheet {
    let mut out = Sheet::default();
    let pulse = 0.5 + 0.5 * (g.ticks as f32 * 0.1).sin();
    // 역무원 표찰. 빈 칸은 홈만 남기고 채운 칸은 밝은 면과 윗단으로 읽는다.
    let plate = color_u8!(12, 24, 36, 247);
    let x = (g.inset[0] + 5.).max(34.);
    let life = Rect::new(x, 18., 164., 29.);
    let mut b = out.take(Item::Life, Shape::Slab(life));
    b.put(Stroke::Slab(life, plate));
    b.line(vec2(x + 1., 20.), vec2(x + 163., 20.), 2., BRASS);
    for j in 0..6 {
        let at = x + 6. + j as f32 * 26.;
        if j < g.hp {
            b.put(Stroke::Slab(Rect::new(at, 25., 21., 17.), ICE));
            b.put(Stroke::Slab(Rect::new(at, 25., 21., 3.), WHITE));
            b.line(
                vec2(at + 2., 40.),
                vec2(at + 19., 40.),
                2.,
                color_u8!(47, 125, 122, 255),
            );
        } else {
            let rail = color_u8!(162, 177, 181, 255);
            b.line(vec2(at + 1., 40.), vec2(at + 20., 40.), 3., rail);
            b.line(vec2(at + 7., 36.), vec2(at + 14., 28.), 2., rail);
        }
    }
    if g.echo_open {
        let track = Rect::new(x, 48., 164., 18.);
        let mut b = out.take(Item::Dial, Shape::Slab(track));
        b.put(Stroke::Slab(track, plate));
        let p = vec2(x + 12., 57.);
        b.ring(p, 6., 2., LILAC);
        if g.ready {
            b.diamond(p, 4., WHITE);
        }
        b.put(Stroke::Slab(
            Rect::new(x + 25., 54., 132., 6.),
            color_u8!(60, 70, 85, 255),
        ));
        if g.charge > 0. {
            b.put(Stroke::Slab(
                Rect::new(x + 25., 54., 132. * g.charge, 6.),
                if g.ready { WHITE } else { LILAC },
            ));
        }
        if !g.touch {
            marks(&mut out, Item::Marks, g.marks, vec2(80., 105.), 17.);
        }
    }
    for i in 0..2 {
        let (p, r) = corner(g.width, i);
        let mut b = out.take(Item::Corner(i), Shape::Disc(p, r + 0.7));
        b.disc(p, r.min(28.), plate);
        b.ring(p, 26., 1.6, BRASS);
        if i == 0 {
            for a in [-5., 5.] {
                let bar = Rect::new(p.x + a - 2., p.y - 9., 4., 18.);
                b.put(Stroke::Slab(bar, BRASS));
            }
        } else {
            for k in 0..3 {
                let a = p + vec2(-15. + k as f32 * 10., if k == 1 { -7. } else { -13. });
                let q = a + vec2(10., if k == 1 { -6. } else { 6. });
                b.line(a, q, 2., BRASS);
                b.line(a, a + vec2(0., 20.), 2., BRASS);
                b.line(a + vec2(0., 20.), q + vec2(0., 20.), 2., BRASS);
            }
            b.line(p + vec2(15., -7.), p + vec2(15., 13.), 2., BRASS);
        }
    }
    let key = g.key;
    if g.touch {
        stick(g, key, pulse, &mut out);
        for i in 0..5 {
            let act = action(g.swapped, i);
            if act == 0 && g.deaf[0] || act == 3 && !g.echo_open {
                continue;
            }
            if g.chapter.permits(act) || act == 4 && g.lent {
                touch(g, key, pulse, i, &mut out);
            }
        }
    }
    words(g, signs, &mut out);
    if let Some(lead) = g.lead {
        arrow(g, lead, &mut out);
    }
    out
}
fn stick(g: &Gauge, key: Option<usize>, pulse: f32, out: &mut Sheet) {
    let (mut o, delta) = g.stick.unwrap_or((vec2(120., 441.), Vec2::ZERO));
    // 높이 댄 엄지에는 그림만 시계와 체력 밑으로 내려선다. 손이 읽는 자리는 댄 곳 그대로다.
    o.y = o.y.max(STICK);
    let mut b = out.take(Item::Stick, Shape::Disc(o, 103.));
    if key == Some(5) {
        b.ring(o, 96., 3. + pulse * 4., ICE);
        // 엄지 원 자체는 입력과 일치한다. 손을 대기 전 오른쪽에만 밀어 가는 빛을 얹는다.
        if g.first_move && g.stick.is_none() {
            let p = o + vec2(48. + 29. * pulse, 0.);
            for h in [-1., 1.] {
                b.line(p, p + vec2(-10., h * 11.), 5., ICE);
            }
        }
    }
    b.disc(o, 94., Color::new(0.02, 0.06, 0.1, 0.47));
    b.ring(o, 91., 2., Color::new(0.9, 0.88, 0.72, 0.67));
    for d in [-1., 1.] {
        let p = o + vec2(d * 62., 0.);
        for h in [-1., 1.] {
            b.line(p, p + vec2(-10. * d, h * 11.), 3., WHITE)
        }
    }
    for d in [-1., 1.] {
        let q = o + vec2(0., d * 62.);
        for x in [-11., 11.] {
            b.line(q, q + vec2(x, -10. * d), 3., ICE);
        }
    }
    let thumb = o + delta.clamp_length_max(44.);
    b.disc(thumb, 37., INK);
    b.ring(thumb, 35., 3., ICE);
    b.diamond(thumb, 8., ICE);
}
fn touch(g: &Gauge, key: Option<usize>, pulse: f32, i: usize, out: &mut Sheet) {
    let plate = color_u8!(12, 24, 36, 247);
    let (p, r) = button(g.width, g.large, i);
    let act = action(g.swapped, i);
    let c = match act {
        0 | 1 if g.deaf[act] => DARKGRAY,
        0 => BRASS,
        1 => ICE,
        2 if g.cooldown > 0 => GRAY,
        3 if g.ready => LILAC,
        3 => GRAY,
        4 => Color::from_rgba(255, 150, 122, 255),
        _ => WHITE,
    };
    let mut b = out.take(Item::Key(i), Shape::Disc(p, r + 3.));
    let back = if g.held[i] {
        color_u8!(41, 103, 117, 240)
    } else {
        let overlap = if act == DODGE && g.cooldown == 0 && key != Some(act) && !g.first_aims {
            g.paper
                .map_or(0., |q| ((r + 24. - p.distance(q)) / 24.).clamp(0., 1.))
        } else {
            0.
        };
        Color::new(0.02, 0.07, 0.12, 0.46 - 0.36 * overlap)
    };
    b.disc(p, r, back);
    // 버튼 위에 겨눈 자리의 집중 고리가 얹히면 빛을 거둔다. 고리 둘이 겹치면 둘 다 안 읽힌다.
    let bare = g.aimed.is_none_or(|at| (at - p).length() > r + 14.);
    let lit = key == Some(act) || act == DODGE && g.first_aims;
    if lit && bare {
        b.disc(
            p,
            r - 5.,
            Color {
                a: 0.19 + 0.12 * pulse,
                ..c
            },
        );
        b.ring(p, r - 2., 2. + pulse * 3., WHITE);
    }
    if act == 2 && g.cooldown > 0 {
        let h = 30. * (1. - g.cooldown as f32 / 30.).clamp(0., 1.);
        b.put(Stroke::Slab(
            Rect::new(p.x - 17., p.y + 23., 34., 9.),
            plate,
        ));
        b.line(p + vec2(-15., 27.), p + vec2(15., 27.), 2., GRAY);
        if h > 0. {
            b.line(p + vec2(-15., 27.), p + vec2(h - 15., 27.), 5., WHITE);
        }
    }
    b.ring(p, r - 1., 2., Color { a: 0.68, ..c });
    if act == 2 {
        slip(&mut b, p, g.slip, c);
    } else {
        for s in emblem(act, c) {
            b.put(s.moved(p, 1.));
        }
    }
    if act == 3 {
        marks(out, Item::KeyMarks, g.marks, p + vec2(0., r + 13.), 22.);
    }
}
/// 글 하나의 자리. 붙은 버튼 그림과 장을 알리는 점까지다.
fn whole(s: &Caption) -> Rect {
    let mut r = s.plate;
    r.h = foot(s) - r.y + f32::from(s.pages.len() > 1);
    if s.tail.w > 0. {
        // 버튼 그림의 고리가 숨 쉬며 조금 커진다.
        let t = s.tail;
        r = r.combine_with(Rect::new(t.x, t.y - 2., t.w + 2., t.h + 4.));
    }
    r
}
/// 놀이 중의 글. 메뉴에서는 저장하지 못했다는 알림만 있다.
pub(super) fn words(g: &Gauge, signs: &Signs, out: &mut Sheet) {
    let turn = |s: &Caption| page_at(s.pages.len(), g.clock, EACH);
    let mut say = |item, s: &Caption, round, page, c| {
        let mut b = out.take(item, Shape::Slab(whole(s)));
        b.put(Stroke::Pill(s.plate, round, INK));
        for l in &s.pages[page_of(s, page)] {
            b.put(Stroke::Text(l.clone(), c));
        }
        let many = s.pages.len();
        for i in 0..if many > 1 { many } else { 0 } {
            let x = s.plate.center().x + (i as f32 - (many - 1) as f32 * 0.5) * 14.;
            let p = vec2(x, dots(s));
            b.disc(p, 5., INK);
            let on = i == page;
            b.disc(p, if on { 3.6 } else { 2.2 }, if on { c } else { GRAY });
        }
        if let (Item::Hint, Some(act), Some(cap)) = (item, g.key, &signs.cap) {
            keycap(g, act, cap.window(), &mut b);
            for (l, ()) in cap.lines(Scroll::default()) {
                b.put(Stroke::Text(l, WHITE));
            }
        }
        if item == Item::Warning {
            b.put(Stroke::Frame(s.plate, 2., LILAC));
        }
        if s.spilled && cfg!(feature = "dev") {
            b.put(Stroke::Frame(s.plate, 3., RED));
        }
    };
    if let Some(s) = &signs.hint {
        say(Item::Hint, s, 21., g.page, WHITE);
    }
    if let Some(s) = &signs.skill {
        say(Item::Skill, s, 0., turn(s), BRASS);
    }
    if let Some(s) = &signs.arrived {
        say(Item::Arrived, s, 17., turn(s), BRASS);
    }
    if let Some(s) = &signs.warning {
        say(Item::Warning, s, 0., turn(s), WHITE);
    }
}
fn page_of(s: &Caption, page: usize) -> usize {
    page.min(s.pages.len() - 1)
}
/// 안내가 말하는 버튼의 그림. 터치에서는 화면의 그 버튼도 함께 빛난다.
fn keycap(g: &Gauge, act: usize, r: Rect, b: &mut Brush) {
    let glow = 2. + (g.ticks as f32 * 0.1).sin();
    let p = r.center();
    b.put(Stroke::Pill(r, 24., INK));
    if act == 5 {
        // 방향은 어느 쪽인지 글이 말한다.
        for d in [vec2(1., 0.), vec2(0., 1.), vec2(-1., 0.), vec2(0., -1.)] {
            let tip = p + d * 16.;
            let (back, side) = (tip - d * 7., d.perp() * 6.);
            b.wedge([tip, back + side, back - side], ICE);
        }
        b.ring(p, 23., glow, ICE);
        return;
    }
    // 이름이 길면 고리도 옆으로 늘어난다.
    let out = r.w * 0.5 - 24.;
    if out > 0.5 {
        let (a, q) = (p - vec2(out, 0.), p + vec2(out, 0.));
        b.put(Stroke::Half(a, 23., glow, 90., WHITE));
        b.put(Stroke::Half(q, 23., glow, -90., WHITE));
        for y in [-23. - glow, 23.] {
            let bar = Rect::new(a.x, p.y + y, 2. * out, glow);
            b.put(Stroke::Slab(bar, WHITE));
        }
    } else {
        b.ring(p, 23., glow, WHITE);
    }
    if g.touch && act == 2 {
        // 안내는 좌우 공용이다. 실제 회피 방향은 조작 버튼에서만 표시한다.
        for side in [-1., 1.] {
            let tip = p + vec2(side * 13., 0.);
            for y in [-9., 9.] {
                b.line(tip, tip + vec2(-side * 7., y), 2.5, WHITE);
            }
        }
    } else if g.touch {
        for s in emblem(act, WHITE) {
            b.put(s.moved(p, 0.62));
        }
    }
}
/// 화면 밖의 가장 가까운 새 종을 가장자리에서 가리킨다. 종이 보이면 사라진다.
fn arrow(g: &Gauge, lead: Lead, out: &mut Sheet) {
    let screen = vec2(g.width, 540.);
    // 화살표는 터치 버튼이 시작하는 곳 앞에 선다.
    let wall = if g.touch {
        let (jump, r) = button(g.width, g.large, 1);
        jump.x - r
    } else {
        screen.x
    };
    let half = screen * 0.5;
    let shown = (lead.bell - half).abs().cmplt(half - vec2(24., 30.)).all();
    let d = Vec2::from_angle(lead.way);
    // 종이 아니라 거기로 가는 길모퉁이 쪽을 가리킨다. 노치 밑에는 서지 않는다.
    let low = vec2((g.inset[0] + 27.).max(48.), 112.);
    let far = (wall.min(screen.x) - 48.).min(screen.x - g.inset[1] - 27.);
    let room = Rect::new(low.x, low.y, far - low.x, screen.y - 48. - low.y);
    let p = edge(lead.me, lead.me + d * 2000., room, g.touch);
    // 가장자리에서 정한 자리에 다른 것이 있으면 곁으로 비킨다.
    let Some(c) = out.free(p + d * ARROW.0, ARROW.1, room.offset(d * ARROW.0)) else {
        return;
    };
    let p = c - d * ARROW.0;
    // 버튼에 가린 종은 안 보이는 것으로 치되, 화살표 바로 곁이면 겹치므로 거둔다.
    let hidden = g.touch
        && (0..5).any(|i| {
            let (at, r) = button(g.width, g.large, i);
            (lead.bell - at).length() < r + 14.
        });
    if shown && (!hidden || (lead.bell - p).length() < 190.) {
        return;
    }
    let mut b = out.take(Item::Arrow, Shape::Disc(c, ARROW.1));
    let side = d.perp();
    let beat = (g.ticks as f32 * 0.09).sin() * 3.;
    let tip = p + d * (34. + beat);
    for (grow, c) in [(5., NIGHT), (0., GOLD)] {
        let back = p + d * (17. + beat - grow * 0.4);
        let wide = side * (13. + grow);
        b.wedge([tip + d * grow, back + wide, back - wide], c);
    }
    b.disc(p, 21., NIGHT);
    b.ring(p, 19., 2.2, GOLD);
    // 속이 빈 종. 어깨가 둥글고 입이 벌어졌다.
    let bell = [
        (-10., 6.),
        (-7., 1.),
        (-6., -5.),
        (0., -10.),
        (6., -5.),
        (7., 1.),
        (10., 6.),
        (-10., 6.),
    ];
    for l in bell.windows(2) {
        let [a, q] = [l[0], l[1]].map(|q| p + vec2(q.0, q.1));
        b.line(a, q, 2.4, GOLD);
    }
    b.disc(p + vec2(0., 9.), 2.8, GOLD);
}
/// `me`에서 `to`로 그은 선이 `room`의 테두리와 만나는 곳.
fn edge(me: Vec2, to: Vec2, room: Rect, touch: bool) -> Vec2 {
    let (low, high) = (room.point(), room.point() + room.size());
    let me = me.clamp(low, high);
    let d = to - me;
    let span = |a: f32, d: f32, lo: f32, hi: f32| {
        if d > 0. {
            (hi - a) / d
        } else if d < 0. {
            (lo - a) / d
        } else {
            f32::INFINITY
        }
    };
    let t = span(me.x, d.x, low.x, high.x).min(span(me.y, d.y, low.y, high.y));
    let mut p = me + d * t.min(1.);
    // 왼쪽 아래의 조이스틱도 비킨다.
    if touch && p.x < 250. && p.y > 310. {
        if d.y.abs() > d.x.abs() {
            p.x = 250.;
        } else {
            p.y = 310.;
        }
    }
    p
}
