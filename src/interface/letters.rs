//! 글자를 재고 그리는 하나뿐인 곳. 엔진의 글 함수는 여기서만 부른다(clippy.toml).
//! 그리기는 글자열이 아니라 자리가 정해진 `Line`만 받는다. 그래서 배치를 거치지 않은 글은 그릴 수 없다.
use crate::text::{Line, Ruler, Type};
use macroquad::prelude::*;
use std::{cell::RefCell, collections::HashMap};

/// 화면의 배율. 이것이 바뀌면 글자의 너비가 조금 달라지므로 자리도 다시 정한다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Grain {
    /// 게임의 1칸이 화면의 몇 칸인가.
    pub zoom: f32,
    pub dpi: f32,
}
impl Grain {
    fn now() -> Self {
        Self {
            zoom: (screen_height() / 540.).min(screen_width() / 960.),
            dpi: screen_dpi_scale(),
        }
    }
    /// 글자를 화면에 나오는 크기로 뜬다. 큰 창에서 작은 글자를 늘리면 번진다.
    pub fn real(self, size: u16) -> u16 {
        (size as f32 * self.zoom.max(1.)).round() as u16
    }
    /// 엔진이 글꼴 판에 올리는 크기. 올림이라 글자가 조금 넓어진다.
    pub fn px(self, size: u16) -> u16 {
        (self.real(size) as f32 * self.dpi).ceil() as u16
    }
    /// 판에 `wide`만큼 넓게 오른 글자가 게임에서 차지하는 너비. 엔진의 셈과 같다.
    #[cfg(test)]
    pub fn back(self, size: u16, wide: f32) -> f32 {
        wide * self.scale(size) / self.dpi
    }
    fn scale(self, size: u16) -> f32 {
        size as f32 / self.real(size) as f32
    }
}
pub(super) struct Letters {
    serif: Font,
    body: Font,
    /// 재 본 글자의 너비. 활자, 판에 올린 크기 둘, 글자마다 하나.
    wide: RefCell<HashMap<(Type, u16, u16, char), f32>>,
}
impl Letters {
    pub fn new() -> Self {
        let load = |bytes: &[u8]| load_ttf_font_from_bytes(bytes).unwrap();
        Self {
            serif: load(include_bytes!("../../assets/type/serif.ttf")),
            body: load(include_bytes!("../../assets/type/body.ttf")),
            wide: Default::default(),
        }
    }
    pub fn grain(&self) -> Grain {
        Grain::now()
    }
    fn font(&self, t: Type) -> &Font {
        if t.ornate() {
            &self.serif
        } else {
            &self.body
        }
    }
    /// `shade`는 어두운 그림 위에서 글을 떼어 놓는 그림자다. 밝은 바탕에서는 번져 보여 뺀다.
    #[allow(clippy::disallowed_methods)]
    pub fn write(&self, l: &Line, c: Color, shade: bool) {
        let (at, size) = (l.pen(), l.ty().size());
        let grain = Grain::now();
        let put = |down: f32, color: Color| {
            draw_text_ex(
                l.text(),
                at.x,
                at.y + down,
                TextParams {
                    font: Some(self.font(l.ty())),
                    font_size: grain.real(size),
                    font_scale: grain.scale(size),
                    color,
                    ..Default::default()
                },
            );
        };
        if shade {
            put(2., Color::new(0., 0., 0., 0.55 * c.a));
        }
        put(0., c);
    }
}
impl Ruler for Letters {
    /// 처음 보는 글자는 글꼴 판에 오른다. 판이 가득 차면 엔진은 앞의 판을 지우고 두 배로 다시 만든다.
    /// 그 전에 그린 글자가 지운 판을 찾지 않게 먼저 화면에 내보낸다.
    #[allow(clippy::disallowed_methods)]
    fn advance(&self, c: char, t: Type) -> f32 {
        let grain = Grain::now();
        let (real, px) = (grain.real(t.size()), grain.px(t.size()));
        *self
            .wide
            .borrow_mut()
            .entry((t, real, px, c))
            .or_insert_with(|| {
                unsafe { get_internal_gl() }.flush();
                let s = c.encode_utf8(&mut [0; 4]).to_string();
                measure_text(s, Some(self.font(t)), real, grain.scale(t.size())).width
            })
    }
}
#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::text::{Node, Pane, Side};
    /// 게임이 쓰는 글꼴의 진짜 너비를, 엔진처럼 판에 올린 크기에서 잰다.
    pub struct Real {
        fonts: [fontdue::Font; 2],
        kept: RefCell<HashMap<(Type, char), f32>>,
        pub grain: Grain,
        /// 글자가 이만큼 넓은 글꼴인 것처럼.
        pub fat: f32,
    }
    impl Real {
        pub fn new(grain: Grain) -> Self {
            let load = |b: &[u8]| fontdue::Font::from_bytes(b, Default::default()).unwrap();
            Self {
                fonts: [
                    load(include_bytes!("../../assets/type/body.ttf")),
                    load(include_bytes!("../../assets/type/serif.ttf")),
                ],
                kept: Default::default(),
                grain,
                fat: 1.,
            }
        }
        pub fn has(&self, c: char, t: Type) -> bool {
            self.fonts[usize::from(t.ornate())].has_glyph(c)
        }
        fn at(&self, c: char, t: Type, px: f32) -> f32 {
            let font = &self.fonts[usize::from(t.ornate())];
            font.metrics(c, px).advance_width
        }
        /// 엔진이 그 줄을 그릴 때 차지하는 너비. 글자 사이를 당기는 값까지 더한다.
        fn drawn(&self, l: &Line) -> f32 {
            let px = self.grain.px(l.ty().size()) as f32;
            let font = &self.fonts[usize::from(l.ty().ornate())];
            let mut last = None;
            let sum: f32 = l
                .text()
                .chars()
                .map(|c| {
                    let kern = last.and_then(|a| font.horizontal_kern(a, c, px));
                    last = Some(c);
                    self.at(c, l.ty(), px) + kern.unwrap_or(0.)
                })
                .sum();
            self.grain.back(l.ty().size(), sum)
        }
    }
    impl Ruler for Real {
        fn advance(&self, c: char, t: Type) -> f32 {
            let px = self.grain.px(t.size()) as f32;
            let wide = || self.grain.back(t.size(), self.at(c, t, px)) * self.fat;
            *self.kept.borrow_mut().entry((t, c)).or_insert_with(wide)
        }
    }
    pub const PLAIN: Grain = Grain { zoom: 1., dpi: 1. };
    const SAY: &str =
        "갈고리를 짧게 누르면 앞으로, 누르고 밀면 미는 쪽으로 나가 점점 내려갑니다. AWAY To V.";
    /// 엔진은 글자를 판에 올릴 때 크기를 올림해서, 배율에 따라 글이 2%까지 넓어진다.
    /// 자도 같은 셈으로 재므로 어느 기기에서나 그린 글이 줄의 네모 안에 든다.
    #[test]
    fn what_the_engine_draws_is_as_wide_as_what_was_laid() {
        for dpi in [1., 1.25, 1.5, 2., 2.625, 2.75, 3.] {
            for tall in [320., 375., 393., 540., 720., 1080.] {
                let zoom = tall / 540.;
                let r = Real::new(Grain { zoom, dpi });
                for size in 18..=50 {
                    for t in [Type::body(size), Type::serif(size)] {
                        let node = Node::Text {
                            say: SAY.into(),
                            ty: t,
                            side: Side::Left,
                            tag: (),
                        };
                        let pane = Pane::whole(&node, Vec2::ZERO, 300., &r);
                        for (l, ()) in pane.lines(Default::default()) {
                            let (drawn, laid) = (r.drawn(&l), l.rect().w);
                            assert!(drawn <= laid + 0.02, "{dpi} {tall} {l:?} {drawn}");
                            assert!(drawn >= laid * 0.96, "{dpi} {tall} {l:?} {drawn}");
                            assert!(laid <= 300.02);
                        }
                    }
                }
            }
        }
    }
    /// 배율을 모르는 자로 재면 정말 넘친다. 위의 시험이 보는 것이 헛것이 아니다.
    #[test]
    fn a_ruler_blind_to_the_screen_comes_up_short() {
        let real = Real::new(Grain {
            zoom: 375. / 540.,
            dpi: 2.625,
        });
        let blind = Real::new(PLAIN);
        let sum = |r: &Real| -> f32 { SAY.chars().map(|c| r.advance(c, Type::body(18))).sum() };
        assert!(sum(&real) > sum(&blind) * 1.004);
    }
}
