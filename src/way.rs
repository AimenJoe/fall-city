//! 다음 종으로 가는 길. 벽 너머의 종은 돌아가는 만큼 멀고, 화살표는 종이 아니라 길모퉁이를 가리킨다.
use crate::{
    hook::{Cell, Map, Tile},
    world::World,
};
use macroquad::math::{vec2, Vec2};
use std::{cmp::Reverse, collections::BinaryHeap};

/// 벽돌 한 칸은 베어 내는 만큼 멀게 친다.
const BRICK: i32 = 4;
/// 널빤지를 뚫고 내려가는 길은 이만큼 더 멀게 친다. 내려서는 법은 따로 배워야 안다.
const DROP: i32 = 20;
/// 모퉁이가 코앞일 때에도 길을 따라 이만큼은 앞을 가리킨다(칸).
const AHEAD: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub bell: Vec2,
    /// 지금 자리에서 곧게 보이는, 길 위의 가장 먼 곳.
    pub turn: Vec2,
}
/// 이 칸을 지나는 데 드는 값. 몸이 두 칸 높이라 위아래가 다 막힌 틈은 지나지 못한다.
fn cost(m: &Map, c: Cell) -> Option<i32> {
    let open = |c: Cell| {
        let inside = c.0 >= 0 && c.1 >= 0 && c.0 < m.w && c.1 < m.h;
        inside && (!m.get(c).blocks() || m.get(c) == Tile::Brick)
    };
    let tall = open(Cell(c.0, c.1 - 1)) || open(Cell(c.0, c.1 + 1));
    (open(c) && tall).then(|| if m.get(c).blocks() { BRICK } else { 1 })
}
impl World {
    /// 아직 울린 적 없는 종 가운데 가는 길이 가장 짧은 것과, 거기로 가는 첫 모퉁이.
    ///
    /// 가리키던 종(`old`)은 새 종까지의 길이 그 절반보다 짧고 여덟 칸 넘게 가까울 때만 바꾼다. 두 종 사이에서 화살표가 뒤집히지 않는다.
    pub fn way(&self, old: Option<Vec2>) -> Option<Way> {
        let map = &self.line.map;
        let bells: Vec<_> = (0..self.line.bells.len())
            .filter(|i| self.route.room.open() && self.route.rang & (1 << i) == 0)
            .map(|i| self.line.bells[i].at)
            .collect();
        if bells.is_empty() {
            return None;
        }
        // 배우는 거리에서는 샛길 밑의 종이 더 가까워도 거리 끝의 종으로 이끈다.
        let hero = vec2(self.player.body.mid(), self.player.body.y);
        let near = |p: &&Vec2| map.nursery(**p);
        let bells = match bells.iter().find(near) {
            Some(first) if self.route.rang == 0 && map.nursery(hero) => vec![*first],
            _ => bells,
        };
        let old = old.filter(|p| bells.contains(p));
        let b = &self.player.body;
        let me = vec2(b.mid(), b.y + 8.);
        let index = |c: Cell| (c.1 * map.w + c.0) as usize;
        let cell = |i: usize| Cell(i as i32 % map.w, i as i32 / map.w);
        let start = Cell::at(me);
        let start = Cell(start.0.clamp(0, map.w - 1), start.1.clamp(0, map.h - 1));
        // 칸마다 여기까지의 길이와, 바로 앞의 칸.
        let mut far = vec![(i32::MAX, 0); (map.w * map.h) as usize];
        far[index(start)] = (0, index(start));
        let mut next = BinaryHeap::from([Reverse((0, index(start)))]);
        let mut first: Option<(Vec2, i32)> = None;
        while let Some(Reverse((n, i))) = next.pop() {
            if n > far[i].0 {
                continue;
            }
            if first.is_some_and(|f| f.1 * 2 < n && f.1 + 8 < n) {
                break;
            }
            let c = cell(i);
            if let Some(&hit) = bells.iter().find(|b| Cell::at(**b) == c) {
                if old.is_none_or(|p| p == hit) {
                    first = Some((hit, n));
                    break;
                }
                first = first.or(Some((hit, n)));
            }
            for (x, y) in [(1, 0), (0, -1), (0, 1), (-1, 0)] {
                let to = Cell(c.0 + x, c.1 + y);
                let Some(k) = cost(map, to) else {
                    continue;
                };
                let k = k + if y > 0 && map.get(to) == Tile::Plank {
                    DROP
                } else {
                    0
                };
                if n + k < far[index(to)].0 {
                    far[index(to)] = (n + k, i);
                    next.push(Reverse((n + k, index(to))));
                }
            }
        }
        let Some((bell, _)) = first else {
            // 어디로도 길이 없으면(돌무더기에 묻힌 때) 곧은 거리로 고른다.
            let bell = bells
                .into_iter()
                .min_by(|a, b| (*a - me).length().total_cmp(&(*b - me).length()))?;
            return Some(Way { bell, turn: bell });
        };
        let mut path = vec![];
        let mut i = index(Cell::at(bell));
        while i != index(start) {
            path.push(cell(i).mid());
            i = far[i].1;
        }
        path.reverse();
        let sight = |p: &Vec2| {
            // 머리와 발이 다 지나갈 만큼 트였는가.
            map.sees(me, *p) && map.sees(me + vec2(0., 30.), *p)
        };
        let seen = path.iter().rposition(sight).unwrap_or(0);
        let k = seen.max(AHEAD.min(path.len().saturating_sub(1)));
        let turn = match path.get(k) {
            Some(p) if k + 1 < path.len() => *p,
            _ => bell,
        };
        Some(Way { bell, turn })
    }
}
