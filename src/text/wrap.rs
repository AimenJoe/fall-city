//! 줄 바꾸기. Unicode 줄바꿈 규칙(UAX #14)에서 이 게임의 열한 언어에 드는 것만 추렸다.
//! 한국어와 유럽 말은 띄어쓰기에서, 한자와 가나는 글자 사이에서 끊는다.
use super::{Line, Ruler, Type, DUST};
use macroquad::prelude::Rect;

/// 보이지 않고 끊을 곳만 알려 주는 글자. 글꼴에 없으므로 그리지 않는다.
const SHY: char = '\u{ad}';
const ZWSP: char = '\u{200b}';
const JOINER: char = '\u{2060}';
/// 문단을 나누는 글자.
const ENDS: [char; 4] = ['\n', '\u{85}', '\u{2028}', '\u{2029}'];

/// 글꼴에 없어 네모로 나올 글자. 방향 표시와 바이트 순서 표시도 여기에 든다.
fn unseen(c: char) -> bool {
    matches!(c as u32, 0xad | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0xfe00..=0xfe0f | 0xfeff)
        || (c.is_control() && c != '\t')
}
/// 여기서 끊어도 되는 빈칸.
fn space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\u{3000}')
}
/// 빈칸처럼 보이지만 앞뒤를 묶는 글자. 프랑스어의 느낌표 앞에 온다.
fn glue(c: char) -> bool {
    matches!(c, '\u{a0}' | '\u{202f}')
}
/// 앞 글자에 얹히는 글자. 떼어 놓으면 다른 글자가 된다.
fn mark(c: char) -> bool {
    matches!(c as u32, 0x300..=0x36f | 0x483..=0x489 | 0x3099 | 0x309a)
}
/// 띄어쓰기 없이도 앞뒤에서 끊는 글자: 한자, 가나, 전각 부호.
fn square(c: char) -> bool {
    matches!(c as u32, 0x3001..=0x30ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0xff00..=0xffef | 0x20000..=0x3ffff)
        || matches!(c, '…' | '—')
}
/// 줄의 맨 앞에 올 수 없는 글자.
fn closes(c: char) -> bool {
    "、。，．！？：；）」』】〕〉》…—ー〜・々ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ!?,.:;)]}»”’%".contains(c)
}
/// 띄어 쓴 뒤에도 앞말에 붙어야 하는 글자. 러시아어와 폴란드어의 줄표는 줄 앞에 서지 않는다.
fn clings(c: char) -> bool {
    "!?:;»%—–".contains(c)
}
/// 줄의 맨 끝에 남을 수 없는 글자.
fn opens(c: char) -> bool {
    "（「『【〔〈《([{«„“‘¿¡".contains(c)
}
/// 억지로 끊은 낱말의 앞뒤에 남기는 글자 수.
const STUB: usize = 3;
#[derive(Clone, Copy, PartialEq)]
enum Cut {
    No,
    Yes,
    /// 끊으면 줄표를 붙인다.
    Dash,
}
/// 떼어 놓을 수 없는 글자 한 덩이.
struct Bit {
    /// 원문의 어디인가(바이트).
    from: usize,
    to: usize,
    head: char,
    /// 이 덩이 앞까지의 너비.
    x: f32,
    /// 이 덩이 뒤에서 끊어도 되는가.
    cut: Cut,
}
/// 줄 바꿈 글자가 없는 한 문단을 덩이로 나눈 것.
struct Para<'a> {
    text: &'a str,
    bits: Vec<Bit>,
    whole: f32,
    dash: f32,
}
impl<'a> Para<'a> {
    fn new(text: &'a str, ty: Type, ruler: &dyn Ruler) -> Self {
        let mut bits: Vec<Bit> = vec![];
        let mut x = 0.;
        // 보이지 않는 글자가 앞에서 남긴 뜻. 글자끼리의 규칙보다 먼저다.
        let mut told = None;
        for (from, c) in text.char_indices() {
            let to = from + c.len_utf8();
            if unseen(c) {
                told = match c {
                    SHY => Some(Cut::Dash),
                    ZWSP => Some(Cut::Yes),
                    JOINER => Some(Cut::No),
                    _ => told,
                };
                continue;
            }
            let wide = ruler.advance(shown(c), ty).max(0.);
            let joins = mark(c) && bits.last().is_some_and(|b| !space(b.head));
            if joins {
                bits.last_mut().unwrap().to = to;
            } else {
                if !bits.is_empty() {
                    let own = between(&bits, c);
                    let cut = told.filter(|_| !space(c)).unwrap_or(own);
                    bits.last_mut().unwrap().cut = cut;
                }
                told = None;
                bits.push(Bit {
                    from,
                    to,
                    head: c,
                    x,
                    cut: Cut::No,
                });
            }
            x += wide;
        }
        Self {
            text,
            bits,
            whole: x,
            dash: ruler.advance('-', ty),
        }
    }
    fn at(&self, i: usize) -> f32 {
        self.bits.get(i).map_or(self.whole, |b| b.x)
    }
    /// 양 끝의 빈칸을 뺀 자리.
    fn trim(&self, mut a: usize, mut b: usize) -> (usize, usize) {
        while a < b && space(self.bits[a].head) {
            a += 1;
        }
        while b > a && space(self.bits[b - 1].head) {
            b -= 1;
        }
        (a, b)
    }
    fn wide(&self, a: usize, b: usize) -> f32 {
        let (a, b) = self.trim(a, b);
        self.at(b) - self.at(a)
    }
    /// `b` 앞에서 끊을 때 붙는 줄표.
    fn dashed(&self, b: usize) -> bool {
        b > 0 && b < self.bits.len() && self.bits[b - 1].cut == Cut::Dash
    }
    /// `a`부터 `room` 안에 드는 만큼. 다음 줄이 시작하는 자리와 줄표를 붙이는지.
    fn fill(&self, a: usize, room: f32) -> (usize, bool) {
        let n = self.bits.len();
        if self.wide(a, n) <= room + DUST {
            return (n, false);
        }
        let mut best = None;
        for b in a + 1..n {
            let dash = self.dashed(b);
            let w = self.wide(a, b);
            if w > room + DUST {
                break;
            }
            let more = if dash { self.dash } else { 0. };
            // 빈칸뿐인 줄은 만들지 않는다.
            let (p, q) = self.trim(a, b);
            if self.bits[b - 1].cut != Cut::No && p < q && w + more <= room + DUST {
                best = Some((b, dash));
            }
        }
        best.unwrap_or_else(|| self.force(a, room))
    }
    /// 끊을 곳이 없는 긴 낱말. 덩이 사이에서 끊고, 글자로 된 말이면 줄표를 붙인다.
    fn force(&self, a: usize, room: f32) -> (usize, bool) {
        let n = self.bits.len();
        let (a, _) = self.trim(a, n);
        let fits = |b: usize, more: f32| self.wide(a, b) + more <= room + DUST;
        let word = |b: usize| {
            let letter = |c: char| c.is_alphabetic() && (c as u32) < 0x530;
            letter(self.bits[b - 1].head) && letter(self.bits[b].head)
        };
        let most = (a + 1..n).take_while(|&b| fits(b, 0.)).last();
        let most = most.unwrap_or(a + 1);
        // 줄표가 들 자리를 남긴다. 닫는 부호만 다음 줄로 넘기지 않게 한 글자 물러난다.
        let good = |b: usize| {
            if word(b) {
                fits(b, self.dash).then_some((b, true))
            } else {
                (!closes(self.bits[b].head) && !opens(self.bits[b - 1].head)).then_some((b, false))
            }
        };
        // 끊긴 낱말의 앞뒤에 되도록 세 글자는 남긴다. 한 글자만 넘어가면 읽던 말을 놓친다.
        let end = (a + 1..n).find(|&b| space(self.bits[b].head) || self.bits[b - 1].cut != Cut::No);
        let end = end.unwrap_or(n);
        // 문장 부호는 세지 않는다. "um«"는 두 글자다.
        let letters = |a: usize, b: usize| {
            let all = self.bits[a..b].iter();
            all.filter(|b| b.head.is_alphanumeric()).count()
        };
        let kept = (a + 1..=most.min(end))
            .rev()
            .filter(|&b| letters(a, b) >= STUB && letters(b, end) >= STUB);
        if let Some(cut) = kept
            .chain((a + 1..=most).rev())
            .filter(|&b| b < n)
            .find_map(good)
        {
            return cut;
        }
        (most, false)
    }
    fn line(&self, a: usize, b: usize, hyphen: bool) -> String {
        let (a, b) = self.trim(a, b);
        if a == b {
            return String::new();
        }
        let raw = &self.text[self.bits[a].from..self.bits[b - 1].to];
        let mut out: String = raw.chars().filter(|&c| !unseen(c)).map(shown).collect();
        if hyphen {
            out.push('-');
        }
        out
    }
}
/// 묶는 빈칸은 글꼴에 없을 수 있어 여느 빈칸으로 그린다.
fn shown(c: char) -> char {
    if glue(c) || c == '\t' {
        ' '
    } else {
        c
    }
}
/// 마지막 덩이와 새 글자 `c` 사이에서 끊어도 되는가.
fn between(bits: &[Bit], c: char) -> Cut {
    let a = bits[bits.len() - 1].head;
    let yes = |b| if b { Cut::Yes } else { Cut::No };
    if glue(a) || glue(c) || space(c) {
        return Cut::No;
    }
    if space(a) {
        let word = bits.iter().rev().find(|b| !space(b.head));
        return yes(!clings(c) && !word.is_some_and(|b| "«¿¡([（".contains(b.head)));
    }
    if closes(c) || opens(a) {
        return Cut::No;
    }
    if square(a) || square(c) {
        return Cut::Yes;
    }
    // 붙임표와 빗금 뒤. 음수의 부호는 떼지 않는다.
    let before = bits.len() > 1 && bits[bits.len() - 2].head.is_alphanumeric();
    yes(matches!(a, '-' | '–' | '/') && before && c.is_alphabetic())
}
fn paras(s: &str) -> impl Iterator<Item = &str> {
    s.split(ENDS).filter(move |_| !s.is_empty())
}
/// `s`를 `room` 안의 줄들로. 왼쪽 위가 (0, 0)이다.
/// `room`이 가장 넓은 글자 하나보다 좁을 때만 넘친다. 그때는 `Pane`과 `Caption`이 알린다.
pub fn wrap(ruler: &dyn Ruler, s: &str, ty: Type, room: f32) -> Vec<Line> {
    let room = room.max(0.);
    let mut lines = vec![];
    for text in paras(s) {
        let p = Para::new(text, ty, ruler);
        let mut a = 0;
        loop {
            let (b, hyphen) = p.fill(a, room);
            let wide = p.wide(a, b) + if hyphen { p.dash } else { 0. };
            lines.push(Line {
                text: p.line(a, b, hyphen),
                ty,
                rect: Rect::new(0., lines.len() as f32 * ty.tall(), wide, ty.tall()),
                hyphen,
            });
            a = b;
            // 줄 끝의 빈칸만 남았으면 끝이다.
            if p.trim(a, p.bits.len()).0 == p.bits.len() {
                break;
            }
        }
    }
    lines
}
/// 줄 수는 그대로 두고 줄의 길이를 고르게. 가운데 맞춘 글의 끝에 한 낱말만 남지 않는다.
pub fn wrap_even(ruler: &dyn Ruler, s: &str, ty: Type, room: f32) -> Vec<Line> {
    let mut best = wrap(ruler, s, ty, room);
    if best.len() < 2 {
        return best;
    }
    let (mut lo, mut hi) = (narrowest(ruler, s, ty).min(room), room);
    for _ in 0..8 {
        let mid = (lo + hi) * 0.5;
        let lines = wrap(ruler, s, ty, mid);
        if lines.len() == best.len() {
            (best, hi) = (lines, mid);
        } else {
            lo = mid;
        }
    }
    best
}
/// 줄을 하나도 바꾸지 않을 때의 너비.
pub fn widest(ruler: &dyn Ruler, s: &str, ty: Type) -> f32 {
    paras(s)
        .map(|t| {
            let p = Para::new(t, ty, ruler);
            p.wide(0, p.bits.len())
        })
        .fold(0., f32::max)
}
/// 낱말을 자르지 않고 줄일 수 있는 가장 좁은 너비.
pub fn narrowest(ruler: &dyn Ruler, s: &str, ty: Type) -> f32 {
    let mut most = 0_f32;
    for text in paras(s) {
        let p = Para::new(text, ty, ruler);
        let mut a = 0;
        for b in 1..=p.bits.len() {
            if b == p.bits.len() || p.bits[b - 1].cut != Cut::No {
                let more = if p.dashed(b) { p.dash } else { 0. };
                most = most.max(p.wide(a, b) + more);
                a = b;
            }
        }
    }
    most
}
