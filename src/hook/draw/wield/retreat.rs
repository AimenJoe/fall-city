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
