//! 직접 말을 건 인물과 나루의 신고. 연타하던 손이 읽기 전에 넘기지 못하게 줄마다 잠깐 누름을 받지 않는다.
//! 한 번의 누름으로 한 줄을 완성하거나 다음 줄로 넘어간다.
mod paper;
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
/// 줄이 나온 뒤 적어도 이만큼은 다음으로 넘기지 않는 초. 짧은 줄은 누르기도 전에 다 나온다.
const READ: f32 = 1.1;
#[derive(Default)]
pub struct Report {
    pub open: bool,
    script: Script,
    count: usize,
    line: usize,
    part: usize,
    pages: [Vec<String>; LINES],
    age: f32,
    /// 지금 줄이 나온 뒤 지난 초.
    since: f32,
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
use crate::opening::{Claim, Target};

const LINES: usize = 4;
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Script {
    #[default]
    Report,
    Request,
    Recognize,
    Return,
    Laundry,
    Cut,
    Loan,
    Ledger,
    Map,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Speaker {
    Naru,
    Guide,
    Guest,
    Dan,
    Mechanic,
    Smith,
    Surveyor,
}
impl Script {
    fn request(w: &World, a: Actions) -> Option<Self> {
        if (a.use_near.is_none() && a.vertical >= 0)
            || !w.route.continuous
            || w.freeze > 0
            || a.echo
            || a.hook
            || a.hook_held
            || w.pending.attack
            || w.pending.dodge
            || w.pending.jump
            || w.pending.echo
            || w.pending.hook
        {
            return None;
        }
        let target = w.nearby()?;
        if w.engagement(Some(target), a) != Some(18) {
            return None;
        }
        Some(match target {
            Target::Guest if w.route.opening.claim == Claim::Found => Self::Recognize,
            Target::Guest => Self::Request,
            Target::Report => Self::Report,
            Target::Return => Self::Return,
            Target::Grab => Self::Laundry,
            Target::Mechanic if w.by_lender() => Self::Loan,
            Target::Mechanic => Self::Cut,
            Target::Ledger => Self::Ledger,
            Target::Fold => Self::Map,
            _ => return None,
        })
    }
    fn result(self) -> Option<Target> {
        Some(match self {
            Self::Report => return None,
            Self::Request | Self::Recognize => Target::Guest,
            Self::Return => Target::Return,
            Self::Laundry => Target::Grab,
            Self::Cut | Self::Loan => Target::Mechanic,
            Self::Ledger => Target::Ledger,
            Self::Map => Target::Fold,
        })
    }
    fn lines(self, t: &Words) -> [(Speaker, Say); LINES] {
        use Speaker::*;
        let mut lines = [(Guest, ""); LINES];
        let g = t.glove;
        let c = t.counter;
        let text: &[_] = match self {
            Self::Report => &[
                (Naru, t.report[2]),
                (Guide, t.asked[2]),
                (Naru, t.report[3]),
                (Naru, t.report[4]),
            ],
            Self::Request => &[(Guest, g[0]), (Guide, g[1]), (Guest, g[2]), (Guest, g[3])],
            Self::Recognize => &[(Guest, g[0]), (Guest, g[3])],
            Self::Return => &[(Guest, t.station[0]), (Guide, t.station[1]), (Guest, g[11])],
            Self::Laundry => &[(Dan, t.opening[5]), (Guide, t.opening[6])],
            Self::Cut => &[(Guide, c[5]), (Mechanic, c[8]), (Mechanic, t.thread[2])],
            Self::Loan => &[(Mechanic, t.thread[12])],
            Self::Ledger => &[(Smith, c[6])],
            Self::Map => &[(Surveyor, c[7])],
        };
        lines[..text.len()].copy_from_slice(text);
        lines
    }
}
impl Report {
    fn speech(&self, t: &Words) -> (Say, Say, Say) {
        let (person, text) = self.script.lines(t)[self.line];
        let (who, role) = match person {
            Speaker::Dan => (t.opening[3], t.opening[4]),
            Speaker::Naru => (t.report[0], t.report[1]),
            Speaker::Guide => (t.asked[0], t.asked[1]),
            Speaker::Guest => (t.counter[0], t.asked[1]),
            Speaker::Mechanic => (t.counter[1], t.counter[4]),
            Speaker::Smith => (t.counter[2], t.inspect[0]),
            Speaker::Surveyor => (t.counter[3], t.inspect[1]),
        };
        (who, role, text)
    }
    pub(super) fn line(&self, t: &crate::words::Words) -> (Say, Say, &str) {
        let (speaker, role, text) = self.speech(t);
        (
            speaker,
            role,
            self.pages[self.line]
                .get(self.part)
                .map_or(text, String::as_str),
        )
    }
    fn more(&self) -> bool {
        self.part + 1 < self.pages[self.line].len()
    }
    // 본문 폭은 가로 화면에서도 동일하다. 전체 문장을 먼저 나눠 글자가 나타날 때 다시 줄바꿈하지 않는다.
    fn split(r: &dyn crate::text::Ruler, text: &str) -> Vec<String> {
        crate::text::wrap(r, text, Type::body(32), 569.)
            .iter()
            .map(|l| l.text().to_owned())
            .collect()
    }
    pub fn start(&mut self) {
        *self = Self {
            open: true,
            count: LINES,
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
            .map_or(Turn::Wait, |(_, k)| k);
        match kind {
            1 if turn != Turn::Wait
                && self.press.is_none()
                && self.queued == Turn::Wait
                && self.age >= OPENING
                && self.since >= TURN =>
            {
                self.press = Some((id, turn))
            }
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
        self.since += dt;
        self.shown += dt * 23.;
        let back = ui.up || a.axis < -0.65;
        let previous = back && !self.prior;
        self.prior = back;
        let mut turn = std::mem::take(&mut self.queued);
        self.hold -= dt;
        // 줄이 바뀌기 전에 누른 손이 다음 줄의 건너뛰기까지 누르지 않게 한다.
        if self.age < OPENING || self.since < TURN {
            return;
        }
        if ui.back || turn == Turn::Skip {
            self.open = false;
            return;
        }
        if self.hold > 0. {
            return;
        }
        if previous {
            turn = Turn::Previous;
        } else if ui.accept || a.jump || a.attack {
            turn = Turn::Next;
        }
        match turn {
            Turn::Previous if self.line > 0 || self.part > 0 => {
                if self.part > 0 {
                    self.part -= 1;
                } else {
                    self.line -= 1;
                    self.part = self.pages[self.line].len().saturating_sub(1);
                }
                self.since = 0.;
                self.shown = 1000.;
                self.hold = TURN;
            }
            Turn::Next if !self.whole(len) => {
                self.shown = len as f32;
                self.hold = DWELL;
            }
            Turn::Next if self.since < READ => (),
            Turn::Next if !self.more() && self.line + 1 == self.count => self.open = false,
            Turn::Next => {
                if self.more() {
                    self.part += 1;
                } else {
                    self.part = 0;
                    self.line += 1;
                }
                (self.shown, self.since) = (0., 0.);
                self.hold = TURN;
            }
            _ => (),
        }
    }
}
impl Panel {
    pub(super) fn replay(&mut self, record: super::journal::Record) {
        use super::journal::Record::*;
        self.begin(match record {
            Report => Script::Report,
            Ledger => Script::Ledger,
            Fold => Script::Map,
        });
    }
    #[cfg(feature = "concourse")]
    pub(crate) fn station_dialogue(&mut self, t: Target) {
        self.begin(match t {
            Target::Return => Script::Return,
            Target::Report => Script::Report,
            Target::Grab => Script::Laundry,
            Target::Ledger => Script::Ledger,
            Target::Mechanic => Script::Cut,
            _ => return,
        });
        // The steam lesson only belongs to the campaign.
        if t == Target::Mechanic {
            self.report.count = 2;
        }
    }
    fn begin(&mut self, script: Script) {
        self.report.start();
        self.report.script = script;
        self.clear();
        let lines = script.lines(self.words());
        self.report.count = lines.iter().take_while(|(_, s)| !s.is_empty()).count();
        self.report.pages = lines.map(|(_, text)| {
            if text.is_empty() {
                vec![]
            } else {
                Report::split(&self.letters, text)
            }
        });
    }
    pub fn converse(&mut self, w: &World, a: Actions) -> bool {
        let Some(script) = Script::request(w, a) else {
            return false;
        };
        self.begin(script);
        true
    }
    pub fn finish_conversation(&mut self, w: &mut World, filing: bool) -> Option<Target> {
        let script = std::mem::take(&mut self.report.script);
        // 일기에서 꺼낸 증언은 실제 상호작용을 다시 일으키지 않는다.
        if self.page == Page::Map {
            return None;
        }
        if script == Script::Report && filing {
            w.finish_report();
        }
        script.result()
    }
    #[cfg(target_arch = "wasm32")]
    pub fn report_ready(&self) -> bool {
        self.report.open
            && self.report.hold <= 0.
            && self.report.since >= READ
            && self.report.shown as usize >= self.report.line(self.words()).2.chars().count()
    }
    pub(super) fn place_use(&self, target: crate::opening::Target, sheet: &mut Sheet) {
        let (p, r) = use_key(self.width, self.large);
        let pressed = self.using.is_some();
        let label = super::tells::use_label(target, self.words());
        use super::seats::{Item, Shape, Stroke};
        let mut brush = sheet.take(Item::Nearby, Shape::Disc(p, r + 2.));
        brush.disc(
            p,
            r,
            if pressed {
                color_u8!(22, 99, 99, 245)
            } else {
                color_u8!(8, 29, 43, 225)
            },
        );
        brush.ring(p, r - 2., 4., BRASS);
        let rect = Rect::new(p.x - r, p.y - 24., r * 2., 48.);
        let page = caption(
            &self.letters,
            label,
            Told {
                ty: Type::serif(if label.chars().count() >= 4 { 22 } else { 30 }),
                pad: Vec2::ZERO,
                tail: Vec2::ZERO,
                rows: 1,
                mid: p.x,
                least: 0.,
            },
            &[rect],
        );
        for line in &page.pages[0] {
            brush.put(Stroke::Text(line.clone(), WHITE));
        }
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
    /// 접수표. 나루가 말하는 대로 품목 칸에 집을 그린다. 칸이 좁아 굴뚝이 삐져나가고, 끝에 사람을 찍는다.
    fn claim(&self, c: Vec2) {
        let d = &self.report;
        if d.line < 2 {
            return;
        }
        let paper = color_u8!(243, 229, 198, 255);
        let ink = color_u8!(38, 44, 58, 255);
        let red = color_u8!(190, 52, 40, 255);
        let (w, h) = (210., 178.);
        draw_rectangle(
            c.x - w * 0.5 + 5.,
            c.y - h * 0.5 + 6.,
            w,
            h,
            Color::new(0., 0., 0., 0.35),
        );
        draw_rectangle(c.x - w * 0.5, c.y - h * 0.5, w, h, paper);
        draw_rectangle(c.x - w * 0.5, c.y - h * 0.5, w, 14., red);
        for y in [58., 74.] {
            draw_line(
                c.x - 84.,
                c.y + y,
                c.x + 34.,
                c.y + y,
                2.,
                Color { a: 0.35, ..ink },
            );
        }
        // 품목 칸과, 그보다 큰 집.
        draw_rectangle_lines(
            c.x - 62.,
            c.y - 44.,
            124.,
            88.,
            2.,
            Color { a: 0.55, ..ink },
        );
        let at = |x: f32, y: f32| c + vec2(x, y);
        let (house, window) = crate::view::report_sketch(c, 1.);
        let pen = |strokes: &[(Vec2, Vec2)], drawn: f32| {
            for (i, (a, b)) in strokes.iter().enumerate() {
                let k = (drawn - i as f32).clamp(0., 1.);
                if k > 0. {
                    let e = a.lerp(*b, k);
                    draw_line(a.x, a.y, e.x, e.y, 3.5, ink);
                    draw_circle(e.x, e.y, 1.75, ink);
                }
            }
        };
        // 짧은 줄도 다 읽는 순간 그림이 끝난다. 다음 줄로 넘어가도 도장은 닿지 않는다.
        let progress = (d.shown / d.line(self.words()).2.chars().count() as f32).min(1.);
        let hover = if d.line == 2 {
            (progress * 1.4).min(1.)
        } else {
            1.
        };
        crate::view::stamp(at(80., -64. + 80. * hover * (2. - hover)));
        if d.line == 2 {
            pen(&house, progress * house.len() as f32);
        } else {
            pen(&house, 99.);
            pen(&window, progress * 5.);
            if progress >= 0.95 {
                draw_circle(c.x - 17., c.y + 16., 4.5, red);
            }
        }
    }
    pub(crate) fn draw_report(&self) {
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
        if d.script == Script::Report {
            self.inscription(
                t[9],
                Rect::new(x + 18., 37., 828., 44.),
                Type::serif(23),
                BRASS,
            );
            // 왼쪽 창구에 접수표를 두어 오른쪽 덧문과 빨래를 가리지 않는다.
            self.claim(vec2(self.width * 0.5 - 250., 200.));
        }
        let item = vec2(self.width * 0.5 + 194., 169.);
        match d.script {
            Script::Ledger => paper::ledger(item, d.age),
            Script::Map => paper::chart(item, d.age),
            _ => (),
        }
        if d.script == Script::Return {
            crate::view::compare_pair(vec2(self.width * 0.5 + 235., 213.), d.line > 0);
        }
        let blink = (d.age + 0.35) % 3.4 < 0.115;
        let sad = d.line > 1;
        let (who, post, line) = d.line(self.words());
        let wide = 24. + 34. * who.chars().count() as f32;
        // 말하는 사람의 얼굴만 놓는다. 길잡이는 고개를 살짝 들어 되묻는다.
        let speaker = d.script.lines(self.words())[d.line].0;
        if speaker == Speaker::Guide
            && matches!(d.script, Script::Request | Script::Return | Script::Laundry)
        {
            // 목도리는 아직 빨랫줄에 있다. 현장 빈손 원화의 얼굴을 같은 비율로 오린다.
            thread_local! {static BEFORE:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../tools/nano_banana/empty_right/body.png"),Some(ImageFormat::Png));}
            BEFORE.with(|tex| {
                draw_texture_ex(
                    tex,
                    x + 42.,
                    268.,
                    WHITE,
                    DrawTextureParams {
                        source: Some(Rect::new(0., 0., 300., 375.)),
                        dest_size: Some(vec2(176., 220.)),
                        ..Default::default()
                    },
                )
            });
        } else if speaker == Speaker::Guide {
            thread_local! {static CLERK:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/clerk.png"),Some(ImageFormat::Png));}
            let ask = (d.age * 4.).min(1.);
            CLERK.with(|tex| {
                draw_texture_ex(
                    tex,
                    x + 19.,
                    268.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(Vec2::splat(222.)),
                        rotation: -0.065 * ask,
                        ..Default::default()
                    },
                )
            });
        } else if speaker == Speaker::Dan {
            crate::view::laundry_window(vec2(x + 123., 443.), d.age * 60.);
        } else if speaker == Speaker::Naru {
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
        } else {
            let cell = match speaker {
                Speaker::Guest => 12,
                Speaker::Mechanic => 10,
                Speaker::Smith => 11,
                Speaker::Surveyor => 16,
                _ => unreachable!(),
            };
            crate::view::station_portrait(cell, x + 130., 390., 208., 1.);
        }
        self.inscription(
            who,
            Rect::new(x + 253., 335., wide, 46.),
            Type::serif(30),
            BRASS,
        );
        self.inscription(
            post,
            Rect::new(x + 262. + wide, 338., 156., 42.),
            Type::body(20),
            WHITE,
        );
        draw_line(x + 256., 381., x + 832., 381., 1.5, trim);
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
            for l in entry.pages.iter().flatten() {
                self.letters.write(l, WHITE, true);
            }
        }
        for i in 0..d.count {
            paint::diamond(
                x + 268. + i as f32 * 21.,
                466.,
                if i == d.line { 7. } else { 4. },
                if i == d.line { BRASS } else { GRAY },
            );
        }
        let hints = [["", "", ""], [t[10], "A", "Start"], [t[10], "Enter", "Esc"]][self.hand()];
        for (i, (r, k)) in buttons(self.width).into_iter().enumerate() {
            if k == Turn::Previous && d.line == 0 && d.part == 0 {
                continue;
            }
            let name = if k == Turn::Next && !d.more() && d.line + 1 == d.count {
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
        } else if h == t.station[2] {
            sheet.street_hint(self.width, screen(crate::opening::DESK, 2052.), true, false);
        } else if h == t.station[7] {
            sheet.street_hint(self.width, screen(1310., 2044.), true, false);
        } else if h == t.thread[13] {
            sheet.street_hint(
                self.width,
                screen(crate::station::LENDER, 2044.),
                true,
                false,
            );
        } else if h == t.opening[0] || h == t.opening[2] {
            sheet.street_hint(
                self.width,
                screen(crate::opening::SCARF, 1990.),
                true,
                false,
            );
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
pub(super) fn dialogue_words(t: &Words) -> Vec<Say> {
    use Script::*;
    let mut lines = Vec::new();
    for script in [
        Report, Request, Recognize, Return, Laundry, Cut, Loan, Ledger, Map,
    ] {
        for (line, (_, text)) in script.lines(t).into_iter().enumerate() {
            if text.is_empty() {
                break;
            }
            let (name, role, sentence) = self::Report {
                script,
                line,
                ..Default::default()
            }
            .speech(t);
            lines.extend([name, role, sentence]);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_direct_grab_can_start_dans_conversation() {
        use crate::opening::{Beat, GALLERY, SCARF};
        let mut w = World::arrival();
        w.route.opening.beat = Beat::Scarf;
        w.route.opening.claim = Claim::Returned;
        w.stand(vec2(SCARF, GALLERY));
        w.player.grounded = true;
        let grab = Actions {
            use_near: Some(Target::Grab),
            ..Default::default()
        };
        assert_eq!(Script::request(&w, Actions::default()), None);
        assert_eq!(Script::request(&w, grab), Some(Script::Laundry));
        assert_eq!(w.route.opening.beat, Beat::Scarf);
        assert_eq!(Script::Laundry.result(), Some(Target::Grab));
        w.step(grab, Default::default());
        assert_eq!(w.route.opening.beat, Beat::Pull);
        assert_eq!(Script::request(&w, grab), None);
    }

    #[test]
    fn the_counter_accepts_a_direct_tap_or_one_deliberate_hold_only() {
        use crate::opening::Beat;
        let mut w = World::arrival();
        w.stand(vec2(228., 2160.));
        w.player.grounded = true;
        let held = Actions {
            vertical: -1,
            ..Default::default()
        };
        for (claim, expected) in [
            (Claim::None, Script::Request),
            (Claim::Found, Script::Recognize),
            (Claim::Paired, Script::Return),
        ] {
            w.route.opening.claim = claim;
            let tapped = Actions {
                use_near: w.nearby(),
                ..Default::default()
            };
            assert_eq!(Script::request(&w, tapped), Some(expected));
            assert_eq!(
                Script::request(
                    &w,
                    Actions {
                        attack: true,
                        ..tapped
                    }
                ),
                None
            );
            assert_eq!(Script::request(&w, Actions { axis: 1., ..held }), None);
            w.route.opening.engage = Some(16);
            assert_eq!(Script::request(&w, held), None);
            w.engage(held);
            assert_eq!(Script::request(&w, held), Some(expected));
            assert_eq!(w.route.opening.claim, claim);
            assert_eq!(w.route.opening.beat, Beat::Walk);
            assert_eq!(expected.result(), w.nearby());
        }
        assert!(!Script::Recognize
            .lines(&words::KO)
            .iter()
            .any(|(_, s)| s.contains("돌턱")));
        assert_eq!(Script::Report.result(), None);
    }

    #[test]
    fn loan_only_when_the_lender_is_actually_here_and_the_route_borrows() {
        use crate::station::{Chapter, LANDED, LENDER};
        let mut w = World::story();
        w.route.chapter = Chapter::Echo;
        w.route.gate = true;
        w.stand(vec2(LENDER, 2160.));
        let action = Actions {
            use_near: Some(Target::Mechanic),
            ..Default::default()
        };
        for (lent, news, expected) in [
            (true, 0, None),
            (false, LANDED + 1, None),
            (false, LANDED, Some(Script::Loan)),
            (true, 100, None),
        ] {
            w.route.lent = lent;
            w.route.news = news;
            assert_eq!(Script::request(&w, action), expected);
        }
    }

    #[test]
    fn short_conversations_end_on_their_own_last_page() {
        for (script, count) in [
            (Script::Cut, 3),
            (Script::Request, 4),
            (Script::Return, 3),
            (Script::Laundry, 2),
            (Script::Recognize, 2),
            (Script::Map, 1),
            (Script::Ledger, 1),
            (Script::Loan, 1),
        ] {
            let mut d = Report::default();
            d.start();
            d.script = script;
            d.count = script
                .lines(&words::KO)
                .iter()
                .filter(|(_, s)| !s.is_empty())
                .count();
            assert_eq!(d.count, count);
            for line in 0..count {
                assert_eq!(d.line, line);
                assert!(d.open);
                let len = d.line(&words::KO).2.chars().count();
                d.read(
                    &Actions::default(),
                    &Ui {
                        accept: true,
                        ..Default::default()
                    },
                    len,
                    2.,
                );
            }
            assert!(!d.open);
        }
    }
    fn wait(d: &mut Report, seconds: f32) {
        d.read(&Actions::default(), &Ui::default(), 8, seconds);
    }
    #[test]
    fn background_drag_and_long_lines_do_not_advance_the_speaker() {
        let mut d = Report::default();
        d.start();
        let text="집이 떨어졌어요. 저기 걸린 저 노란 소매는 우리 집 빨래예요. 안에는 아직 사람이 있어요.";
        d.pages[0] = Report::split(&|_, _| 32., text);
        assert!(d.pages[0].len() > 1);
        assert_eq!(d.pages[0].concat().replace(' ', ""), text.replace(' ', ""));
        let next = buttons(960.)[1].0.center();
        let sky = vec2(500., 200.);
        wait(&mut d, 5.);
        for (down, up) in [(sky, sky), (next, sky), (sky, next)] {
            d.pointer(1, 4, down, 960.);
            d.pointer(3, 4, up, 960.);
            wait(&mut d, 2.);
            assert_eq!((d.line, d.part), (0, 0));
        }
        let last = d.pages[0].len() - 1;
        for i in 0..=last {
            assert_eq!((d.line, d.part), (0, i));
            wait(&mut d, 4.);
            d.pointer(1, 4, next, 960.);
            d.pointer(3, 4, next, 960.);
            wait(&mut d, 0.);
        }
        assert_eq!(d.line, 1);
        wait(&mut d, 2.);
        let prev = buttons(960.)[0].0.center();
        d.pointer(1, 4, prev, 960.);
        d.pointer(3, 4, prev, 960.);
        wait(&mut d, 0.);
        assert_eq!((d.line, d.part), (0, last));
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
        wait(&mut d, READ);
        let next = Ui {
            accept: true,
            ..Default::default()
        };
        for _ in 0..2 {
            d.read(&Actions::default(), &next, 8, 0.);
            wait(&mut d, READ);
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
    /// 싸우던 손이 모든 버튼을 두드려도 줄마다 다 나온 글을 볼 틈이 있다. 짧은 줄도, 패드의 B도 같다.
    #[test]
    fn a_mashing_hand_still_sees_every_line_whole() {
        for (pad, every) in [false, true]
            .into_iter()
            .flat_map(|p| [1, 5, 9, 14, 20].map(|e| (p, e)))
        {
            let mut d = Report::default();
            d.start();
            let mut whole = [0; LINES];
            for tick in 0..60 * 20 {
                let len = d.line(&crate::words::KO).2.chars().count();
                let on = tick % every == 0;
                let a = Actions {
                    attack: on && !pad,
                    jump: on && !pad,
                    dodge: on,
                    ..Default::default()
                };
                let p = vec2(700., 460.);
                if on && !pad {
                    d.pointer(1, 1, p, 960.);
                    d.pointer(3, 1, p, 960.);
                }
                let ui = Ui {
                    back: tick < 18,
                    accept: on && pad,
                    ..Default::default()
                };
                d.read(&a, &ui, len, 1. / 60.);
                if !d.open {
                    break;
                }
                whole[d.line] += usize::from(d.whole(len));
            }
            assert!(
                !d.open && whole.iter().all(|&n| n >= 45),
                "{pad} {every} {whole:?}"
            );
        }
    }
    #[test]
    fn a_press_started_under_the_guard_cannot_skip_on_release() {
        let mut d = Report::default();
        d.start();
        let skip = buttons(960.)[2].0.center();
        let back = Ui {
            back: true,
            ..Default::default()
        };
        d.read(&Actions::default(), &back, 8, OPENING - 0.01);
        d.pointer(1, 1, skip, 960.);
        wait(&mut d, READ);
        d.pointer(3, 1, skip, 960.);
        let roll = Actions {
            dodge: true,
            ..Default::default()
        };
        for _ in 0..90 {
            d.read(&roll, &Ui::default(), 8, 1. / 60.);
        }
        assert!(d.open && d.line == 0);
        d.read(
            &Actions::default(),
            &Ui {
                accept: true,
                ..Default::default()
            },
            8,
            0.,
        );
        d.read(&Actions::default(), &back, 8, TURN - 0.01);
        assert!(d.open && d.line == 1);
        d.read(&Actions::default(), &back, 8, 0.02);
        assert!(!d.open);
    }
    /// 명시적인 건너뛰기는 줄 완성 직후에도 듣는다.
    #[test]
    fn a_calm_skip_is_heard_at_once() {
        let mut d = Report::default();
        d.start();
        wait(&mut d, OPENING);
        let next = Ui {
            accept: true,
            ..Default::default()
        };
        d.read(&Actions::default(), &next, 40, 0.);
        assert!(d.hold > 0. && d.whole(40));
        let (r, _) = buttons(960.)[2];
        d.pointer(1, 1, r.center(), 960.);
        d.pointer(3, 1, r.center(), 960.);
        d.read(&Actions::default(), &Ui::default(), 40, 0.01);
        assert!(!d.open);
    }
}
