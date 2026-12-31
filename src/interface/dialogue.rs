//! 창구의 신고. 연타하던 손이 읽기 전에 넘기지 못하게 줄마다 잠깐 누름을 받지 않는다.
//! 한 번의 누름으로 한 줄을 완성하거나 다음 줄로 넘어간다.
use super::*;
use crate::text::{caption, Told};

#[derive(Default, Copy, Clone, PartialEq, Debug)]
enum Turn {
    #[default]
    Wait,
    Previous,
    Next,
    Skip,
}
/// 창이 열린 뒤 모든 누름을 버리는 초. 달려오던 손이 첫 줄을 넘기지 않는다.
const OPENING: f32 = 0.35;
/// 새 줄이 나온 뒤 버리는 초.
const TURN: f32 = 0.3;
/// 눌러서 한 줄을 완성한 뒤, 그 줄을 보게 두는 초.
const DWELL: f32 = 0.8;
#[derive(Default)]
pub struct Report {
    pub open: bool,
    pub(super) line: usize,
    age: f32,
    shown: f32,
    prior: bool,
    /// 누름을 받지 않고 남은 초.
    hold: f32,
    press: Option<(u64, Turn)>,
    queued: Turn,
}
fn buttons(width: f32) -> [(Rect, Turn); 3] {
    let end = width * 0.5 + 428.;
    [
        (Rect::new(end - 272., 432., 132., 68.), Turn::Previous),
        (Rect::new(end - 136., 432., 136., 68.), Turn::Next),
        (Rect::new(end - 178., 322., 178., 66.), Turn::Skip),
    ]
}
impl Report {
    pub fn start(&mut self) {
        *self = Self {
            open: true,
            prior: true,
            hold: OPENING,
            ..Default::default()
        };
    }
    #[cfg(target_arch = "wasm32")]
    pub fn page(&self) -> u32 {
        if self.open {
            self.line as u32 + 1
        } else {
            0
        }
    }
    pub(super) fn pointer(&mut self, kind: u32, id: u64, p: Vec2, width: f32) {
        let turn = buttons(width)
            .into_iter()
            .find(|(r, _)| r.contains(p))
            .map_or(Turn::Next, |(_, k)| k);
        match kind {
            1 if self.press.is_none() => self.press = Some((id, turn)),
            3 if self.press == Some((id, turn)) => {
                self.press = None;
                self.queued = turn;
            }
            3 | 4 if self.press.is_some_and(|v| v.0 == id) => self.press = None,
            5 => {
                self.press = None;
                self.queued = Turn::Wait;
            }
            _ => (),
        }
    }
    /// 지금 줄이 끝까지 나왔는가.
    pub(super) fn whole(&self, len: usize) -> bool {
        self.shown as usize >= len
    }
    pub(super) fn read(&mut self, a: &Actions, ui: &Ui, len: usize, dt: f32) {
        self.age += dt;
        self.shown += dt * 23.;
        let back = ui.up || a.axis < -0.65;
        let previous = back && !self.prior;
        self.prior = back;
        let mut turn = std::mem::take(&mut self.queued);
        self.hold -= dt;
        if self.hold > 0. {
            return;
        }
        if ui.back {
            turn = Turn::Skip;
        } else if previous {
            turn = Turn::Previous;
        } else if ui.accept || a.jump || a.attack {
            turn = Turn::Next;
        }
        match turn {
            Turn::Skip => self.open = false,
            Turn::Previous if self.line > 0 => {
                self.line -= 1;
                self.shown = 1000.;
                self.hold = TURN;
            }
            Turn::Next if (self.shown as usize) < len => {
                self.shown = len as f32;
                self.hold = DWELL;
            }
            Turn::Next if self.line == 2 => self.open = false,
            Turn::Next => {
                self.line += 1;
                self.shown = 0.;
                self.hold = TURN;
            }
            _ => (),
        }
    }
}
impl Panel {
    #[cfg(target_arch = "wasm32")]
    pub fn report_ready(&self) -> bool {
        self.report.open
            && self.report.hold <= 0.
            && self.report.shown as usize
                >= self.words().report[self.report.line + 2].chars().count()
    }
    fn inscription(&self, s: &str, r: Rect, ty: Type, c: Color) {
        if s.is_empty() {
            return;
        }
        let page = caption(
            &self.letters,
            s,
            Told {
                ty,
                pad: Vec2::ZERO,
                tail: Vec2::ZERO,
                rows: 1,
                mid: r.center().x,
                least: 0.,
            },
            &[r],
        );
        for line in &page.pages[0] {
            self.letters.write(line, c, true);
        }
    }
    pub(super) fn draw_report(&self) {
        let d = &self.report;
        let t = &self.words().report;
        let x = self.width * 0.5 - 432.;
        let navy = color_u8!(8, 22, 37, 251);
        let trim = color_u8!(184, 142, 81, 255);
        draw_rectangle(
            0.,
            -270.,
            self.width,
            1080.,
            Color::new(0.01, 0.04, 0.09, 0.33),
        );
        draw_rectangle(x, 326., 864., 176., navy);
        draw_rectangle_lines(x, 326., 864., 176., 4., trim);
        draw_rectangle_lines(x + 6., 332., 852., 164., 1., Color { a: 0.46, ..BRASS });
        for k in [x, x + 864.] {
            for y in [326., 502.] {
                paint::diamond(k, y, 6., BRASS);
            }
        }
        self.inscription(
            t[9],
            Rect::new(x + 18., 37., 828., 44.),
            Type::serif(23),
            BRASS,
        );
        let blink = (d.age + 0.35) % 3.4 < 0.115;
        let sad = d.line > 0;
        thread_local! {static NARU:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/naru.png"),Some(ImageFormat::Png));}
        NARU.with(|tex| {
            draw_texture_ex(
                tex,
                x + 4.,
                260.,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(
                        if blink { 256. } else { 0. },
                        if sad { 256. } else { 0. },
                        256.,
                        246.,
                    )),
                    dest_size: Some(vec2(246., 236.)),
                    ..Default::default()
                },
            )
        });
        self.inscription(
            t[0],
            Rect::new(x + 253., 335., 75., 46.),
            Type::serif(30),
            BRASS,
        );
        self.inscription(
            t[1],
            Rect::new(x + 337., 338., 156., 42.),
            Type::body(20),
            WHITE,
        );
        draw_line(x + 256., 381., x + 832., 381., 1.5, trim);
        let line = t[2 + d.line];
        let part: String = line.chars().take(d.shown as usize).collect();
        // 고정된 왼쪽 끝에서 글자가 자란다.
        if !part.is_empty() {
            let lane = Rect::new(x + 258., 388., 569., 53.);
            let entry = caption(
                &self.letters,
                &part,
                Told {
                    ty: Type::body(32),
                    pad: Vec2::ZERO,
                    tail: Vec2::ZERO,
                    rows: 1,
                    mid: lane.x,
                    least: 0.,
                },
                &[lane],
            );
            for l in &entry.pages[0] {
                self.letters.write(l, WHITE, true);
            }
        }
        for i in 0..3 {
            paint::diamond(
                x + 268. + i as f32 * 21.,
                466.,
                if i == d.line { 7. } else { 4. },
                if i == d.line { BRASS } else { GRAY },
            );
        }
        let hints = [["", "", ""], [t[10], "A", "B"], [t[10], "Enter", "Esc"]][self.hand()];
        for (i, (r, k)) in buttons(self.width).into_iter().enumerate() {
            if k == Turn::Previous && d.line == 0 {
                continue;
            }
            let name = if k == Turn::Next && d.line == 2 {
                t[8]
            } else {
                t[5 + i]
            };
            let label = format!("{} {}", hints[i], name);
            if k == Turn::Next {
                draw_rectangle(
                    r.x + 5.,
                    r.y + 12.,
                    r.w - 16.,
                    r.h - 23.,
                    color_u8!(39, 70, 82, 255),
                );
            }
            self.inscription(
                label.trim(),
                r,
                Type::body(20),
                if k == Turn::Next { BRASS } else { LIGHTGRAY },
            );
        }
    }
}
impl Panel {
    pub fn street_words(&self, sheet: &mut Sheet, screen: impl Fn(f32, f32) -> Vec2) {
        let h = self.reader.hint.0;
        let t = self.words();
        if h == t.thread[0] {
            sheet.street_hint(self.width, vec2(self.width / 2., 0.), false, true);
        } else if h == t.thread[9] {
            sheet.street_hint(self.width, screen(1916., 1955.), true, false);
        } else if h == t.station[7] || h == t.thread[2] || t.learn_slip.contains(&h) {
            sheet.street_hint(self.width, screen(1310., 2044.), true, false);
        } else if h == t.thread[12] || h == t.thread[13] {
            sheet.street_hint(
                self.width,
                screen(crate::station::LENDER, 2044.),
                true,
                false,
            );
        } else if h == t.station[5] {
            sheet.street_hint(self.width, screen(290., 2052.), true, false);
        } else if [
            t.thread[1],
            t.thread[3],
            t.thread[4],
            t.thread[11],
            t.station[8],
        ]
        .contains(&h)
        {
            sheet.street_hint(self.width, vec2(self.width * 0.5, 514.), false, false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn wait(d: &mut Report, seconds: f32) {
        d.read(&Actions::default(), &Ui::default(), 8, seconds);
    }
    #[test]
    fn cancel_and_held_direction_do_not_turn_two_pages() {
        let mut d = Report::default();
        d.start();
        wait(&mut d, OPENING);
        let p = vec2(700., 460.);
        d.pointer(1, 1, p, 960.);
        d.pointer(4, 1, p, 960.);
        d.pointer(3, 1, p, 960.);
        wait(&mut d, 0.);
        assert_eq!((d.line, d.shown as usize), (0, 8));
        let next = Ui {
            accept: true,
            ..Default::default()
        };
        for _ in 0..2 {
            d.read(&Actions::default(), &next, 8, 0.);
            wait(&mut d, 1.);
        }
        assert_eq!(d.line, 2);
        for _ in 0..3 {
            let left = Actions {
                axis: -1.,
                ..Default::default()
            };
            d.read(&left, &Ui::default(), 8, 0.5);
        }
        assert_eq!(d.line, 1);
        let back = Ui {
            back: true,
            ..Default::default()
        };
        d.read(&Actions::default(), &back, 8, 0.);
        assert!(!d.open);
    }
    /// 싸우던 손이 모든 버튼을 두드려도 줄마다 다 나온 글을 볼 틈이 있고, 회피로 신고를 건너뛰지 않는다.
    #[test]
    fn a_mashing_hand_still_sees_every_line_whole() {
        for every in [1, 5, 9, 14] {
            let mut d = Report::default();
            d.start();
            let mut whole = [0; 3];
            for tick in 0..60 * 20 {
                let on = tick % every == 0;
                let a = Actions {
                    attack: on,
                    jump: on,
                    dodge: on,
                    ..Default::default()
                };
                let p = vec2(700., 460.);
                if on {
                    d.pointer(1, 1, p, 960.);
                    d.pointer(3, 1, p, 960.);
                }
                let early = Ui {
                    back: tick < 18,
                    ..Default::default()
                };
                d.read(&a, &early, 24, 1. / 60.);
                if !d.open {
                    break;
                }
                whole[d.line] += usize::from(d.shown as usize >= 24);
            }
            assert!(
                !d.open && whole.iter().all(|&n| n >= 45),
                "{every} {whole:?}"
            );
        }
    }
}
