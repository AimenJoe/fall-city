//! 놀이 중에 화면 위쪽에 뜨는 글의 자리. 엔진을 부르지 않으므로 모든 안내를 시험이 돌며 본다.
//! 체력, 버튼, 지도 버튼을 비키고, 넘치면 두 줄이 되고, 그래도 넘치면 시간을 두고 다음 장으로 넘긴다.
use super::{board::Loom, button, corner, letters::Grain, ARRIVED};
use crate::text::{caption, lane, page_at, Caption, Node, Pad, Pane, Side, Told, Type};
use macroquad::prelude::{vec2, Rect, Vec2};
use std::collections::HashMap;
#[cfg(test)]
mod tests;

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
    pub hint: &'static str,
    pub key: Option<usize>,
    pub skill: &'static str,
    /// 방금 닿은 거점의 이름.
    pub arrived: Option<&'static str>,
    pub warning: bool,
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
fn foot(c: &Caption) -> f32 {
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
        let hint = caption(m.ruler, &(m.say)(c.hint), told, &[top]);
        out.cap = cap.map(|p| p.moved(hint.tail.point() - vec2(1., 0.)));
        out.hint = Some(hint);
    }
    if c.play && !c.skill.is_empty() {
        // 체력 위. 터치 화면에서 왼쪽 문 표지를 비킨다. 길면 체력 밑의 두 줄로.
        let lanes = [
            Rect::new(114., 5., 168., 28.),
            Rect::new(122., 69., 160., 54.),
        ];
        let told = Told {
            mid: 191.,
            ..told(18, vec2(8., 1.76), 2, 154.)
        };
        out.skill = Some(caption(m.ruler, &(m.say)(c.skill), told, &lanes));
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
        let s = format!("{}   ·   {}", (m.say)(place), (m.say)(ARRIVED));
        let lanes = below((low + 6.).max(80.), [34., 60.]);
        let sign = caption(m.ruler, &s, told(18, vec2(23., 4.76), 2, 0.), &lanes);
        low = foot(&sign);
        out.arrived = Some(sign);
    }
    if c.warning {
        let s = (m.say)("이 기기에 저장하지 못했습니다");
        let lanes = if c.play {
            below((low + 8.).max(110.), [40., 67.])
        } else {
            [40., 67.].map(|h| Rect::new(60., 10., c.width - 120., h))
        };
        let told = told(20, vec2(16., 6.4), 2, 370.);
        out.warning = Some(caption(m.ruler, &s, told, &lanes));
    }
    out
}
/// 가로로 돌려 달라는 화면. 첫 네모가 화면 그림이다.
pub(super) fn turned(width: f32, m: &Loom) -> Pane<bool> {
    let text = |s: &str, ty, tag| Node::Text {
        say: (m.say)(s),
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
        text("가로로 돌려 주세요", Type::serif(50), true),
        gap(24.9),
        text("돌아오면 이어서 플레이합니다", Type::body(31), false),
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
/// 지금 읽히고 있는 안내. 한 장짜리는 상황이 바뀌는 대로 바뀐다. 여러 장짜리는 상황이 끝나도
/// 마지막 장까지 남고, 다른 안내에 밀려나면 다음에 뜰 때 읽던 장부터 보인다.
#[derive(Default)]
pub(super) struct Reader {
    pub hint: (&'static str, Option<usize>),
    pub age: f32,
    /// 다 못 읽고 밀려난 안내와 그때까지 떠 있던 시간.
    left: HashMap<&'static str, f32>,
}
impl Reader {
    /// `many`는 지금 떠 있는 안내의 장 수다.
    pub fn hear(&mut self, now: (&'static str, Option<usize>), many: usize, dt: f32) {
        self.age += dt;
        let unread = many > 1 && self.age < many as f32 * EACH;
        if now.0 == self.hint.0 || (now.0.is_empty() && unread) {
            if !now.0.is_empty() {
                self.hint = now;
            }
            return;
        }
        if unread {
            self.left.insert(self.hint.0, self.age);
        }
        self.hint = now;
        self.age = self.left.remove(now.0).unwrap_or(0.);
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn page(&self, many: usize) -> usize {
        page_at(many, self.age, EACH)
    }
}
