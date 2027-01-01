//! 글의 자리. 칸에 글을 맞추지 않고 글에 칸을 맞춘다. 까닭은 docs/decisions/0023-text-layout.md.
//!
//! 화면은 "이 폭에 이 글"만 말하고 줄과 칸의 크기는 여기서 정한다. 화면도 글꼴도 모르고, 글자 하나의
//! 너비를 재는 자(`Ruler`)만 받는다. 그래서 어떤 글을 넣어도 같은 약속을 지키는지 시험할 수 있다.
//!
//! 자리가 모자라면 성격마다 이렇게 한다. 어느 것도 글을 버리지 않는다.
//!
//! | 글 | 하는 일 | 그래도 모자라면 |
//! |---|---|---|
//! | 메뉴와 표(`tree`) | 줄을 바꾸고 칸이 자라며 이웃을 민다 | 굴린다(`Scroll`) |
//! | 놀이 중의 안내(`caption`) | 두 줄까지 자라고 버튼을 비킨다 | 시간을 두고 다음 장 |
//! | 대사(`pages`) | 줄을 바꾼다 | 다음 장 |
//! | 지도의 이름(`scatter`) | 둘레의 빈 곳으로 옮긴다 | 목록에 적는다 |
mod pane;
mod room;
#[cfg(test)]
pub mod tests;
mod tree;
mod wrap;
pub use pane::Pane;
#[cfg(test)]
use room::pages;
pub use room::{caption, lane, page_at, scatter, Caption, Place, Scroll, Told};
#[cfg(test)]
use tree::lay;
pub use tree::{Level, Node, Pad};
pub(crate) use wrap::wrap;
use wrap::{narrowest, widest, wrap_even};

use macroquad::prelude::{Rect, Vec2};

/// 읽을 수 있는 가장 작은 글자. 게임 화면의 높이는 540이라 폰(375pt)에서 12.5pt, 1080p에서 36px이다.
pub const FLOOR: u16 = 18;
/// 줄 상자가 밑금 위아래로 차지하는 몫. 악센트 붙은 큰 글자와 꼬리 긴 글자까지 든다.
/// 가운데가 한글의 가운데와 같아서 한 줄짜리 글은 칸의 한가운데로 보인다.
pub const ABOVE: f32 = 1.08;
pub const BELOW: f32 = 0.28;
/// 소수 셈의 티끌. 화면의 100분의 1칸이다.
const DUST: f32 = 0.01;

/// 글자의 크기와 글꼴. `FLOOR`보다 작게 달라고 해도 `FLOOR`로 놓는다. 칸이 글을 따라가므로 넘치지 않는다.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Type {
    size: u16,
    ornate: bool,
}
impl Type {
    pub const fn body(size: u16) -> Self {
        Self {
            size: if size < FLOOR { FLOOR } else { size },
            ornate: false,
        }
    }
    pub const fn serif(size: u16) -> Self {
        Self {
            ornate: true,
            ..Self::body(size)
        }
    }
    pub const fn size(self) -> u16 {
        self.size
    }
    pub const fn ornate(self) -> bool {
        self.ornate
    }
    /// 줄 하나의 높이.
    pub fn tall(self) -> f32 {
        self.size as f32 * (ABOVE + BELOW)
    }
}
/// 글자 하나가 차지하는 너비. 놀 때는 엔진이, 시험에서는 글꼴 파일이 답한다.
pub trait Ruler {
    fn advance(&self, c: char, t: Type) -> f32;
}
impl<F: Fn(char, Type) -> f32> Ruler for F {
    fn advance(&self, c: char, t: Type) -> f32 {
        self(c, t)
    }
}
/// 남는 폭을 어디에 두는가.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Left,
    Middle,
    Right,
}
impl Side {
    fn shift(self, spare: f32) -> f32 {
        spare.max(0.)
            * match self {
                Side::Left => 0.,
                Side::Middle => 0.5,
                Side::Right => 1.,
            }
    }
}
/// 자리가 정해진 한 줄. 이 모듈만 만들 수 있다.
/// 그리는 쪽이 글자열이 아니라 이것만 받으면, 배치를 거치지 않은 글은 그릴 수 없다.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    text: String,
    ty: Type,
    rect: Rect,
    /// 낱말 가운데서 끊겨 붙인 줄표가 끝에 있는가.
    hyphen: bool,
}
impl Line {
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn ty(&self) -> Type {
        self.ty
    }
    pub fn rect(&self) -> Rect {
        self.rect
    }
    /// 시험이 글자를 셀 때 뺀다.
    #[cfg(test)]
    pub fn hyphen(&self) -> bool {
        self.hyphen
    }
    /// 글자를 그리기 시작하는 밑금의 왼쪽 끝.
    pub fn pen(&self) -> Vec2 {
        Vec2::new(self.rect.x, self.rect.y + self.ty.size as f32 * ABOVE)
    }
    pub fn moved(mut self, by: Vec2) -> Self {
        self.rect = self.rect.offset(by);
        self
    }
}
/// 넘친 글을 시험이 놓치지 않게 멈춘다. 놀 때는 멈추지 않고, 개발판만 그 자리에 붉은 테두리를 그린다.
fn alarm(spilled: bool, what: &dyn std::fmt::Debug) {
    if cfg!(test) {
        assert!(!spilled, "글이 자리를 넘었다: {what:?}");
    }
}
/// 줄들이 차지하는 크기.
fn extent(lines: &[Line]) -> Vec2 {
    lines.iter().fold(Vec2::ZERO, |a, l| {
        a.max(Vec2::new(l.rect.right(), l.rect.bottom()))
    })
}
