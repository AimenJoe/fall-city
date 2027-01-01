//! 놀이 중에 화면 위쪽에 뜨는 글의 자리. 엔진을 부르지 않으므로 모든 안내를 시험이 돌며 본다.
//! 체력, 버튼, 지도 버튼을 비키고, 넘치면 두 줄이 되고, 그래도 넘치면 시간을 두고 다음 장으로 넘긴다.
use super::{
    board::Loom,
    button, corner,
    letters::Grain,
    tells::{Sit, Stay, Tell},
};
use crate::text::{caption, lane, page_at, Caption, Node, Pad, Pane, Side, Told, Type};
use crate::words::{fill, Say, Words};
use macroquad::prelude::{vec2, Rect, Vec2};
use std::collections::HashMap;
#[cfg(test)]
pub(super) mod tests;

/// 안내 한 장이 떠 있는 시간(초).
pub(super) const EACH: f32 = 3.5;
/// 체력이 끝나는 자리와, 오른쪽 위의 버튼이 차지하는 폭.
const LIFE: f32 = 287.;
const CORNER: f32 = 195.;
/// 버튼 그림의 지름.
const CAP: f32 = 48.;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Cues {
    pub width: f32,
    pub grain: Grain,
    pub touch: bool,
    pub pad: bool,
    pub large: bool,
    /// 놀이 중인가. 메뉴에서는 저장 실패만 알린다.
    pub play: bool,
    pub hint: Say,
    pub key: Option<usize>,
    pub skill: Say,
    /// 방금 닿은 거점의 이름.
    pub arrived: Option<Say>,
    pub warning: bool,
    /// 메뉴의 글과 칸이 차지한 곳. 놀이 중에는 비어 있다.
    pub taken: Vec<Rect>,
}
#[derive(Default)]
pub(super) struct Signs {
    pub hint: Option<Caption>,
    /// 안내에 붙는 버튼 그림. 이름이 길면 옆으로 늘어난다.
    pub cap: Option<Pane<()>>,
    pub skill: Option<Caption>,
    pub arrived: Option<Caption>,
    pub warning: Option<Caption>,
}
#[cfg(test)]
impl Signs {
    pub fn captions(&self) -> impl Iterator<Item = &Caption> {
        let all = [&self.hint, &self.skill, &self.arrived, &self.warning];
        all.into_iter().flatten()
    }
}
/// 장이 여럿일 때 그 밑에 찍는 점들의 가운데 높이.
pub(super) fn dots(c: &Caption) -> f32 {
    c.plate.bottom() + 6.
}
pub(super) fn foot(c: &Caption) -> f32 {
    match c.pages.len() {
        1 => c.plate.bottom(),
        _ => dots(c) + 4.,
    }
}
/// 안내가 말하는 버튼의 이름. 터치와 방향은 그림이라 글이 없다.
fn cap_name(c: &Cues, act: usize) -> Option<&'static str> {
    if c.touch || act > 4 {
        return None;
    }
    let pad = ["X", "A", "B", "RT", "Y"];
    let keys = ["J", "Space", "K", "L", "I"];
    Some(if c.pad { pad[act] } else { keys[act] })
}
pub(super) fn compose(c: &Cues, m: &Loom) -> Signs {
    let mut out = Signs::default();
    let mid = c.width * 0.5;
    let told = |size, pad, rows, least| Told {
        ty: Type::body(size),
        pad,
        tail: Vec2::ZERO,
        rows,
        mid,
        least,
    };
    if c.play && !c.hint.is_empty() {
        let cap = c.key.map(|act| {
            let name = cap_name(c, act);
            let size = if name.is_some_and(|n| n.len() > 2) {
                18
            } else {
                22
            };
            let cell = Node::Cell {
                least: vec2(CAP, CAP),
                pad: Pad::even(12., 0.),
                side: Side::Middle,
                tag: (),
                body: Box::new(Node::text(name.unwrap_or(""), Type::serif(size), ())),
            };
            Pane::whole(&cell, Vec2::ZERO, cell.natural(m.ruler), m.ruler)
        });
        let tail = cap.as_ref().map_or(Vec2::ZERO, |p| p.size() - vec2(1., 0.));
        let top = Rect::new(LIFE, 10., c.width - LIFE - CORNER, 84.);
        let told = Told {
            tail,
            ..told(22, vec2(27., 6.04), 2, 0.)
        };
        let hint = caption(m.ruler, &m.say(c.hint), told, &[top]);
        out.cap = cap.map(|p| p.moved(hint.tail.point() - vec2(1., 0.)));
        out.hint = Some(hint);
    }
    if c.play && !c.skill.is_empty() {
        // 카메라 구멍과 둥근 모서리에 가리지 않게 화면 끝이 아니라 체력 밑에 둔다. 길면 두 줄로.
        // 초상과 왼쪽 문 표지의 오른쪽이다.
        let lanes = [
            Rect::new(120., 67., 162., 28.),
            Rect::new(122., 69., 160., 54.),
        ];
        let told = Told {
            mid: 197.,
            ..told(18, vec2(8., 1.76), 2, 154.)
        };
        out.skill = Some(caption(m.ruler, &m.say(c.skill), told, &lanes));
    }
    // 오른쪽 위의 버튼과 터치 버튼.
    let keys = (0..if c.touch { 5 } else { 0 }).map(|i| button(c.width, c.large, i));
    let rings = (0..2).map(|i| corner(c.width, i)).chain(keys);
    let blocks: Vec<Rect> = rings
        .map(|(p, r)| Rect::new(p.x - r - 6., p.y - r - 6., 2. * r + 12., 2. * r + 12.))
        .collect();
    let below = |top: f32, tall: [f32; 2]| {
        tall.map(|h| {
            let band = Rect::new(LIFE, top, c.width - LIFE - 122., h);
            lane(band, &blocks)
        })
    };
    let mut low = out.hint.as_ref().map_or(0., foot);
    if let Some(place) = c.arrived.filter(|_| c.play) {
        let s = m.say(&fill(m.words.arrived, &[&place]));
        let lanes = below((low + 6.).max(80.), [34., 60.]);
        let sign = caption(m.ruler, &s, told(18, vec2(23., 4.76), 2, 0.), &lanes);
        low = foot(&sign);
        out.arrived = Some(sign);
    }
    if c.warning {
        let s = m.say(m.words.save_failed);
        let lanes = if c.play {
            below((low + 8.).max(110.), [40., 67.]).to_vec()
        } else {
            around(c.width, &c.taken)
        };
        let told = told(20, vec2(16., 6.4), 2, 370.);
        out.warning = Some(caption(m.ruler, &s, told, &lanes));
    }
    out
}
/// 메뉴 위에 얹는 알림이 설 수 있는 띠들. 위에서부터 보고, 메뉴의 글과 칸을 비킨다.
fn around(width: f32, taken: &[Rect]) -> Vec<Rect> {
    let pad = |r: &Rect| Rect::new(r.x - 8., r.y - 8., r.w + 16., r.h + 16.);
    let taken: Vec<Rect> = taken.iter().map(pad).collect();
    let bands = [40., 67.].into_iter().flat_map(|h| {
        let rows = ((520. - h) / 10.) as usize;
        (1..=rows).map(move |i| Rect::new(60., i as f32 * 10., width - 120., h))
    });
    let lanes = bands.map(|b| lane(b, &taken));
    // 좁은 틈에 욱여넣지 않는다. 370은 한국어 알림의 너비다.
    let wide: Vec<Rect> = lanes.clone().filter(|l| l.w >= 370.).collect();
    if wide.is_empty() {
        lanes.collect()
    } else {
        wide
    }
}
/// 가로로 돌려 달라는 화면. 첫 네모가 화면 그림이다.
pub(super) fn turned(width: f32, m: &Loom) -> Pane<bool> {
    let text = |s: &str, ty, tag| Node::Text {
        say: m.say(s),
        ty,
        side: Side::Middle,
        tag,
    };
    let gap = |h| Node::Spot {
        size: vec2(1., h),
        tag: false,
    };
    let kids = vec![
        Node::Spot {
            size: vec2(220., 120.),
            tag: true,
        },
        gap(26.),
        text(m.words.turn, Type::serif(50), true),
        gap(24.9),
        text(m.words.turn_back, Type::body(31), false),
    ];
    let all = Node::Cell {
        least: Vec2::ZERO,
        pad: Pad::default(),
        side: Side::Middle,
        tag: false,
        body: Box::new(Node::Column {
            gap: 0.,
            side: Side::Middle,
            kids,
        }),
    };
    let pane = Pane::whole(&all, vec2(54., 0.), width - 108., m.ruler);
    let y = 230.5 - pane.size().y * 0.5;
    pane.moved(vec2(0., y))
}
/// 순식간에 지나가는 상황의 안내가 남는 시간(초). 한 장에 이만큼이다.
const READ: f32 = 1.5;
/// 급하지 않은 안내는 상황이 이만큼 이어져야 뜬다(초).
const CALM: f32 = 0.25;
/// 지금 읽히고 있는 안내. 상황이 바뀌는 대로 바뀐다. 이미 한 일을 하라는 말이 남으면 안 되므로
/// 여러 장짜리도 상황과 함께 사라지고, 같은 상황이 오면 읽던 장부터 보인다.
/// 다만 읽지 못할 만큼 짧은 상황의 것은 읽을 만큼 남기고(`Stay::Read`), 급하지 않은 것은
/// 스치기만 할 때 띄우지 않는다(`Stay::Calm`).
#[derive(Default)]
pub(super) struct Reader {
    pub hint: (&'static str, Option<usize>),
    pub age: f32,
    tell: Option<Tell>,
    /// 이번에 떠 있던 시간.
    up: f32,
    /// 아직 띄우지 않은 안내와 그 상황이 이어진 시간.
    next: (&'static str, f32),
    /// 다 못 읽고 밀려난 안내와 그때까지 떠 있던 시간.
    left: HashMap<&'static str, f32>,
}
impl Reader {
    // 지나가며 하는 말에는 최소한의 읽을 시간을 준다. 조작과 위험 표시는 즉시 바뀐다.
    pub fn station(&mut self, hint: (Say, Option<usize>), t: &Words, dt: f32) {
        let old = self.hint.0;
        let spoken = [
            t.glove[0],
            t.glove[1],
            t.glove[2],
            t.glove[3],
            t.glove[11],
            t.station[0],
            t.station[1],
            t.station[7],
            t.thread[9],
            t.thread[12],
            t.thread[13],
            t.opening[0],
            t.opening[2],
        ];
        self.age += dt;
        if self.hint == hint {
            return;
        }
        let urgent = hint.1.is_some()
            || hint.0 == t.thread[0]
            || t.learn_pull.contains(&hint.0)
            || t.near_name.contains(&hint.0)
            || t.meet[..3].contains(&hint.0);
        if spoken.contains(&old) && self.age < 1.25 && !urgent {
            return;
        }
        self.clear();
        self.hint = hint;
    }
    /// 지금 상황의 안내를 듣는다. `many`는 떠 있는 안내의 장 수다.
    pub fn hear(&mut self, s: &Sit, words: &Words, hand: usize, many: usize, dt: f32) {
        let now = Tell::pick(s)
            .filter(|t| t.key().is_none_or(|key| s.w.route.permits(key)))
            .map(|t| (t, t.say(s, words, hand)));
        let stands = self.tell.is_some_and(|t| t.stands(s));
        self.take(now, stands, many, dt);
    }
    /// `stands`는 떠 있는 것이 상황이 끝나도 맞는 말인가.
    fn take(&mut self, now: Option<(Tell, Say)>, stands: bool, many: usize, dt: f32) {
        self.up += dt;
        let calm = |t: Tell| t.stay() == Stay::Calm;
        if let Some(old) = self.tell.filter(|t| t.stay() == Stay::Read && stands) {
            // 급하지 않은 말은 앞줄이라도 남은 글을 끊지 않는다.
            let yields = |n: Tell| n.urgent() || n < old && !calm(n);
            let keep = now.is_none_or(|(n, _)| n == old || !yields(n));
            if keep && self.up < READ * many as f32 {
                self.age += dt;
                return;
            }
        }
        let now = now.map(|(t, say)| {
            let new = t.stay() == Stay::Tail && say != self.hint.0;
            (t, if new { "" } else { say })
        });
        if let Some((_, say)) = now.filter(|(t, say)| calm(*t) && *say != self.hint.0) {
            if self.next.0 != say {
                self.next = (say, 0.);
            }
            self.next.1 += dt;
            if self.next.1 < CALM {
                // 앞의 것도 급하지 않은 말이면 이어 두고, 아니면 비운다.
                if !self.tell.is_some_and(calm) {
                    self.turn(None, many, dt);
                }
                return;
            }
        }
        self.next = ("", 0.);
        self.turn(now, many, dt);
    }
    fn turn(&mut self, now: Option<(Tell, Say)>, many: usize, dt: f32) {
        let said = now.map_or(("", None), |(t, say)| (say, t.key()));
        self.tell = now.map(|n| n.0);
        self.age += dt;
        if said.0 == self.hint.0 {
            self.hint = said;
            return;
        }
        if many > 1 && self.age < many as f32 * EACH {
            self.left.insert(self.hint.0, self.age);
        }
        self.hint = said;
        self.up = 0.;
        self.age = self.left.remove(said.0).unwrap_or(0.);
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn page(&self, many: usize) -> usize {
        page_at(many, self.age, EACH)
    }
}
