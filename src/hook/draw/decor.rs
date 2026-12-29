//! 도시에 놓인 살림. 돌 뒤에 그려 딛는 자리를 가리지 않는다.
//! 받치거나 매단 돌이 떨어지면 함께 떨어진다. 종과 적이 서는 자리는 비워 둔다.
use super::Show;
use crate::{
    hook::{map::Cell, Stage, Tile, TILE},
    painted::decor::*,
};
use macroquad::prelude::*;

/// 놓인 물건. 왼쪽 끝 칸에서의 거리, 올려놓은 높이, 뒤집었는가.
type Put = (Prop, f32, f32, bool);
/// 좌판과 재봉틀을 올려놓는 높이.
const TOP: f32 = 53.;
/// 차양을 들어 올린 높이.
const HIGH: f32 = 46.;
const fn on(p: Prop, x: f32) -> Put {
    (p, x, 0., false)
}
const fn back(p: Prop, x: f32) -> Put {
    (p, x, 0., true)
}
const fn up(p: Prop, x: f32) -> Put {
    (p, x, TOP, false)
}
/// 딛는 돌의 왼쪽 끝 칸과 그 위의 물건.
const STAND: [((i32, i32), &[Put]); 25] = [
    // 시장
    (
        (4, 5),
        &[
            on(AWNING, 104.),
            on(STALL, 104.),
            up(KETTLE, 78.),
            up(BOWLS, 112.),
            on(ORANGES, 190.),
            on(BASKET, 26.),
        ],
    ),
    (
        (32, 24),
        &[
            back(AWNING, 232.),
            back(STALL, 232.),
            up(SCALE, 246.),
            on(ORANGES, 140.),
            on(SEAT, 80.),
        ],
    ),
    ((9, 39), &[on(STALL, 80.), up(BOWLS, 58.), on(BASKET, 166.)]),
    (
        (168, 54),
        &[
            on(AWNING, 190.),
            back(STALL, 190.),
            up(ORANGES, 206.),
            on(TANK, 84.),
        ],
    ),
    // 수선소
    ((204, 4), &[on(BOLTS, 50.), on(TABLE, 150.), on(SEAT, 234.)]),
    ((10, 15), &[back(TABLE, 90.), on(BASKET, 180.)]),
    (
        (30, 37),
        &[
            on(STALL, 90.),
            up(MACHINE, 84.),
            on(SEAT, 172.),
            back(BOLTS, 240.),
        ],
    ),
    (
        (15, 31),
        &[
            on(TANK, 40.),
            on(STALL, 130.),
            up(IRON, 104.),
            on(BASKET, 210.),
        ],
    ),
    // 권양기
    ((110, 4), &[on(MOTOR, 100.), on(BASKET, 190.)]),
    ((141, 33), &[back(MOTOR, 90.), on(RUBBLE, 180.)]),
    ((15, 46), &[on(BOLTS, 50.), back(MOTOR, 150.)]),
    ((41, 74), &[on(MOTOR, 110.), back(RUBBLE, 200.)]),
    ((110, 76), &[on(TANK, 50.), on(MOTOR, 170.)]),
    // 부려 놓은 짐
    (
        (125, 4),
        &[on(SOCK, 24.), on(ORANGES, 90.), on(BASKET, 140.)],
    ),
    ((17, 15), &[on(SOCK, 40.), back(BOLTS, 150.)]),
    (
        (127, 33),
        &[on(BASKET, 60.), on(ORANGES, 112.), back(SOCK, 190.)],
    ),
    ((74, 54), &[on(SOCK, 30.), on(SEAT, 120.), on(BASKET, 180.)]),
    ((108, 33), &[on(TANK, 40.), on(ORANGES, 100.)]),
    ((56, 42), &[on(SEAT, 40.), on(TANK, 110.)]),
    ((1, 72), &[on(ORANGES, 60.), on(BASKET, 110.)]),
    ((160, 75), &[on(TANK, 60.), on(RUBBLE, 160.)]),
    // 무너진 자리
    ((195, 71), &[on(RUBBLE, 80.)]),
    ((101, 75), &[back(RUBBLE, 100.)]),
    ((175, 77), &[on(RUBBLE, 60.), on(BASKET, 150.)]),
    ((22, 78), &[back(RUBBLE, 60.)]),
];
/// 매단 천장 칸.
const LINES: [(i32, i32); 11] = [
    (25, 6),
    (130, 9),
    (105, 15),
    (33, 18),
    (12, 23),
    (78, 27),
    (32, 31),
    (110, 34),
    (129, 42),
    (110, 47),
    (50, 61),
];
const SIGNS: [(i32, i32); 5] = [(7, 8), (110, 15), (130, 21), (36, 31), (119, 48)];
const LAMPS: [(i32, i32); 13] = [
    (205, 7),
    (226, 7),
    (59, 12),
    (96, 12),
    (69, 20),
    (109, 25),
    (50, 27),
    (143, 36),
    (11, 39),
    (57, 44),
    (75, 57),
    (36, 59),
    (187, 62),
];
/// 빨랫줄의 두 끝이 고리에서 떨어진 거리.
const ENDS: [f32; 2] = [-70., 74.];
const POLE: Color = color_u8!(30, 52, 78, 255);

/// 받치는 돌. 성하면 0, 떨어지는 중이면 떨어진 거리, 없으면 없음.
fn held(s: &Stage, c: Cell) -> Option<f32> {
    let drop = s.ruin.as_ref().and_then(|r| r.fallen(c));
    drop.or((s.map.get(c) == Tile::Stone).then_some(0.))
}
fn at(c: (i32, i32)) -> Vec2 {
    vec2(c.0 as f32, c.1 as f32) * TILE
}
impl Show {
    /// 돌 `c`에 붙은 물건이 돌과 함께 떨리고 떨어진 만큼.
    fn carried(&self, s: &Stage, c: Cell) -> Option<Vec2> {
        let drop = held(s, c)?;
        Some(vec2(0., drop) + self.tremor(s, c) + self.worn(s, c).0)
    }
    /// 땅 밑은 더 어둡다.
    fn dim(s: &Stage, c: Cell) -> Color {
        if super::city::buried(s, c) {
            color_u8!(176, 184, 200, 255)
        } else {
            WHITE
        }
    }
    pub(super) fn decor(&self, s: &Stage, left: Vec2, size: Vec2, alpha: f32) {
        // 이 지도에 맞춰 놓았다. 방과 시험 지형에는 없다.
        if s.ruin.is_none() {
            return;
        }
        let near = |p: Vec2| {
            let (a, b) = (left - vec2(440., 200.), left + size + vec2(160., 220.));
            p.cmpge(a).all() && p.cmple(b).all()
        };
        for (c, set) in STAND.iter().filter(|(c, _)| near(at(*c))) {
            for &(prop, x, high, flip) in *set {
                let foot = at(*c) + vec2(x, 0.);
                let cell = Cell::at(foot + vec2(0., 4.));
                let Some(off) = self.carried(s, cell) else {
                    continue;
                };
                let foot = foot + off + vec2(0., 3. - high);
                let tint = Self::dim(s, cell);
                if prop == AWNING {
                    for d in [-68., 68.] {
                        draw_line(
                            foot.x + d,
                            foot.y,
                            foot.x + d,
                            foot.y - HIGH - 43.,
                            5.,
                            POLE,
                        );
                    }
                    prop.draw(foot - vec2(0., HIGH), 0., flip, tint);
                } else {
                    prop.draw(foot, 0., flip, tint);
                }
            }
        }
        let time = self.time as f32 + alpha;
        // 매단 것은 바람에 조금 흔들린다.
        let sway = |c: (i32, i32)| (time * 0.03 + c.0 as f32).sin() * 0.03;
        let hook = |c: (i32, i32)| at(c) + vec2(TILE * 0.5, TILE - 4.);
        for c in LINES.into_iter().filter(|c| near(at(*c))) {
            let p = hook(c);
            let [a, b] = ENDS.map(|d| self.carried(s, Cell::at(p + vec2(d, 0.))));
            let (Some(a), Some(b)) = (a, b) else {
                continue;
            };
            let off = (a + b) * 0.5;
            for d in ENDS {
                draw_line(
                    p.x + d + off.x,
                    p.y + off.y,
                    p.x + d + off.x,
                    p.y + off.y + 18.,
                    2.5,
                    POLE,
                );
            }
            LINE.draw(
                p + off + vec2(0., 20.),
                sway(c) * 0.3,
                false,
                Self::dim(s, Cell(c.0, c.1)),
            );
        }
        for (set, prop, long) in [(&SIGNS[..], SIGN, 18.), (&LAMPS[..], LAMP, 34.)] {
            for &c in set.iter().filter(|c| near(at(**c))) {
                let Some(off) = self.carried(s, Cell(c.0, c.1)) else {
                    continue;
                };
                let p = hook(c) + off;
                let end = p + Vec2::from_angle(sway(c)).rotate(vec2(0., long));
                draw_line(p.x, p.y, end.x, end.y, 2.5, POLE);
                if prop == LAMP {
                    let mid = end + vec2(0., 14.);
                    for i in 0..8 {
                        let r = 46. - 5. * i as f32;
                        draw_circle(mid.x, mid.y, r, Color::new(1., 0.8, 0.45, 0.022));
                    }
                }
                prop.draw(end, sway(c), false, WHITE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 지도가 바뀌면 받칠 돌이 없는 것은 그리지 않는다. 너무 많이 사라지면 자리를 다시 고른다.
    #[test]
    fn most_of_the_town_still_has_a_stone_to_stand_on() {
        let s = Stage::city();
        let stone = |c: Cell| held(&s, c) == Some(0.);
        let stand = STAND.iter().flat_map(|(c, set)| {
            set.iter()
                .map(|p| Cell::at(at(*c) + vec2(p.1, 4.)))
                .collect::<Vec<_>>()
        });
        let hung = LINES.iter().chain(&SIGNS).chain(&LAMPS);
        let all: Vec<_> = stand.chain(hung.map(|c| Cell(c.0, c.1))).collect();
        let kept = all.iter().filter(|c| stone(**c)).count();
        assert!(kept * 10 >= all.len() * 7, "{kept}/{}", all.len());
    }
}
