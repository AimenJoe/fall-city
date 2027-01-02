//! Only the first two grounded frames change. Measure both ends in world units
//! relative to the sole, with +X pointing forward (including on a fresh turn).
use super::{gap, vec2, Vec2};
use crate::hook::cel_map::GRIP;

type Edge = [Vec2; 2];
type Pair = [usize; 2];

fn edge(cell: usize, old: bool) -> Edge {
    // Previous production grips, solely for the no-regression bound. All other
    // cells, including the first frame of each rear entry, retain their anchors.
    let [x, y, u, v] = match (old, cell) {
        (true, 62..=69) => [
            [1, -81, 41, -149],
            [-25, -70, 28, -127],
            [-33, -66, 32, -109],
            [-20, -70, 53, -97],
            [0, -67, 77, -76],
            [11, -69, 87, -60],
            [20, -78, 92, -51],
            [33, -87, 97, -44],
        ][cell - 62],
        (true, 257) => [-14, -68, 57, -38],
        (true, 258) => [7, -89, 83, -102],
        _ => GRIP[cell],
    };
    [vec2(x as f32, y as f32), vec2(u as f32, v as f32)].map(|p| p * 0.42)
}

// Both grip and tip must be nearer the low entry than the overhead one.
pub(super) fn near_low_guard(prev: Edge) -> bool {
    let low = edge(258, false);
    let high = edge(241, false);
    (0..2).all(|i| prev[i].distance_squared(low[i]) < prev[i].distance_squared(high[i]))
}

fn risk(mut prev: Edge, [a, b]: Pair, old: bool) -> (Vec2, f32) {
    let mut max = Vec2::ZERO;
    let mut angle = 0_f32;
    // Repeated holds add zero. Include the transition back to idle.
    for (n, cell) in [a, b, 63, 64, 65, 66, 67, 68, 69, 0]
        .into_iter()
        .enumerate()
    {
        let next = edge(cell, old);
        max = max.max(vec2(
            prev[0].distance_squared(next[0]),
            prev[1].distance_squared(next[1]),
        ));
        if n < 3 {
            angle = angle.max(gap(
                (prev[1] - prev[0]).to_angle(),
                (next[1] - next[0]).to_angle(),
            ));
        }
        prev = next;
    }
    (max, angle)
}

pub(super) fn choose(prev: Edge, original: Pair) -> Pair {
    let limit = risk(prev, original, true).0;
    let preferred = match original {
        [259, 63] => [259, 292],
        [62, 63] => {
            let (up, angle) = risk(prev, [293, 62], false);
            if angle < 1.35 && up.cmple(risk(prev, original, false).0).all() {
                [293, 62]
            } else {
                original
            }
        }
        _ => original,
    };
    let mut best = preferred;
    let mut score = f32::INFINITY;
    for pair in [
        preferred,
        [258, 63],
        [256, 257],
        [259, 292],
        [293, 62],
        [62, 63],
    ] {
        let (distance, angle) = risk(prev, pair, false);
        if angle < 1.35 && distance.cmple(limit).all() {
            if pair == preferred {
                return pair;
            }
            let cost = (distance / limit).max_element();
            if cost < score {
                score = cost;
                best = pair;
            }
        }
    }
    best
}

#[test]
fn low_counter_rejoins_the_second_palm_one_without_moving_the_live_tick() {
    use super::{cel, Last, Wield};
    for from in [63, 64, 241, 242] {
        let mut w = Wield {
            last: Some(Last {
                turn: cel::blade(from),
                ran: false,
                guard: matches!(from, 63 | 64),
                edge: Some(edge(from, false)),
                face: 1.,
            }),
            ..Wield::default()
        };
        let cells = [0, 0, 1, 1, 2, 3].map(|age| {
            let first = w.draws(age == 0);
            if w.counter(age, first) {
                w.pass()
            } else {
                None
            }
        });
        if from >= 241 {
            assert_eq!(cells, [None; 6]);
        } else {
            assert_eq!(cells, [Some(258), Some(229), Some(231), None, None, None]);
        }
    }
    assert!(!near_low_guard(edge(241, false)));
    assert!(!near_low_guard(edge(242, false)));
}
