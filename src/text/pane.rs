//! 묶음을 놓는 창. 화면이 묶음을 놓는 길은 이것뿐이다. 폭만 정하고 높이를 잊어서
//! 화면 아래로 잘리는 일이 없게, 자리와 굴리기를 늘 함께 준다.
use super::{alarm, tree, Line, Node, Ruler, Scroll};
use macroquad::prelude::{vec2, Rect, Vec2};

#[derive(Clone, Debug)]
pub struct Pane<T> {
    window: Rect,
    laid: tree::Laid<T>,
    /// 폭이 글자 하나나 그림 하나보다 좁아 옆으로 넘쳤는가.
    #[cfg_attr(not(any(test, feature = "dev")), allow(dead_code))]
    pub spilled: bool,
}
impl<T: Clone> Pane<T> {
    /// `window` 안에 놓는다. 다 못 들면 굴린다.
    pub fn new(node: &Node<T>, window: Rect, r: &dyn Ruler) -> Self {
        let laid = tree::lay(node, window.w, r);
        let mut all = laid.rects();
        let spilled = all.any(|r| r.x < -0.1 || r.right() > window.w + 0.1) || window.h < 0.;
        drop(all);
        alarm(spilled, &window);
        Self {
            window,
            laid,
            spilled,
        }
    }
    /// 글의 높이가 곧 창의 높이다. 이 창이 자란 만큼 이웃의 창을 줄여야 한다.
    pub fn whole(node: &Node<T>, at: Vec2, wide: f32, r: &dyn Ruler) -> Self {
        let mut out = Self::new(node, Rect::new(at.x, at.y, wide, 0.), r);
        out.window.h = out.laid.size.y;
        out
    }
    /// 창과 안의 것을 함께 옮긴다.
    pub fn moved(mut self, by: Vec2) -> Self {
        self.window = self.window.offset(by);
        self
    }
    /// 창의 높이를 줄인다. 모자란 만큼 굴린다.
    pub fn cut(mut self, tall: f32) -> Self {
        self.window.h = self.window.h.min(tall);
        self
    }
    pub fn window(&self) -> Rect {
        self.window
    }
    pub fn size(&self) -> Vec2 {
        self.laid.size
    }
    pub fn rolls(&self) -> bool {
        self.laid.size.y > self.window.h + 0.1
    }
    pub fn more(&self, roll: Scroll) -> [bool; 2] {
        if self.rolls() {
            roll.more(self.window.h, self.laid.size.y)
        } else {
            [false; 2]
        }
    }
    pub fn roll(&self, roll: &mut Scroll, by: f32) {
        roll.by(by, self.window.h, self.laid.size.y);
    }
    /// 고른 것이 보이게 굴린다.
    pub fn show(&self, roll: &mut Scroll, item: Rect) {
        roll.show(item, self.window.h, self.laid.size.y);
    }
    fn shift(&self, roll: Scroll) -> Vec2 {
        let at = if self.rolls() { roll.at } else { 0. };
        self.window.point() - vec2(0., at)
    }
    /// 화면에 그릴 줄. 창에 온전히 든 것만 나온다.
    pub fn lines(&self, roll: Scroll) -> impl Iterator<Item = (Line, &T)> {
        let (by, rolls) = (self.shift(roll), self.rolls());
        self.laid
            .lines
            .iter()
            .filter(move |(l, _)| !rolls || roll.whole(l.rect(), self.window.h))
            .map(move |(l, t)| (l.clone().moved(by), t))
    }
    /// 화면에 그릴 그림과 칸. 창에 조금이라도 걸친 것이 나온다.
    pub fn spots(&self, roll: Scroll) -> impl Iterator<Item = (Rect, &T)> {
        let by = self.shift(roll);
        let window = self.window;
        self.laid
            .spots
            .iter()
            .map(move |(r, t)| (r.offset(by), t))
            .filter(move |(r, _)| r.bottom() > window.y - 0.1 && r.y < window.bottom() + 0.1)
    }
    /// 굴릴 것이 없게 창을 늘린다. 시험이 모든 줄을 꺼낼 때 쓴다.
    #[cfg(test)]
    pub fn stretch(mut self) -> Self {
        self.window.h = self.window.h.max(self.laid.size.y);
        self
    }
    /// 굴리기 전의 그림과 칸. 창의 왼쪽 위가 (0, 0)이다.
    pub fn within(&self) -> &[(Rect, T)] {
        &self.laid.spots
    }
}
