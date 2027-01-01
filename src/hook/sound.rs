//! 소리도 여기서 만든다. 파일은 없다.
use super::Event;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::f32::consts::TAU;
const RATE: f32 = 22050.;
pub(crate) fn wav(seconds: f32, mut f: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    let n = (RATE * seconds) as u32;
    let mut b = b"RIFF".to_vec();
    b.extend((36 + n * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend((RATE as u32).to_le_bytes());
    b.extend((RATE as u32 * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((n * 2).to_le_bytes());
    for i in 0..n {
        let t = i as f32 / RATE;
        let k = i as f32 / n as f32;
        // 끝에서 뚝 끊기지 않게 한다.
        let edge = ((1. - k) * 20.).min(1.) * (t * 900.).min(1.);
        let v = (f(t, k) * edge).clamp(-1., 1.);
        b.extend(((v * 30000.) as i16).to_le_bytes());
    }
    b
}
pub(crate) struct Noise(u32, f32);
impl Noise {
    pub(crate) fn new(seed: u32) -> Self {
        Self(seed, 0.)
    }
    fn raw(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 8_388_608. - 1.
    }
    /// 낮을수록 둔하다.
    pub(crate) fn soft(&mut self, k: f32) -> f32 {
        let r = self.raw();
        self.1 += (r - self.1) * k;
        self.1
    }
}
fn sweep(t: f32, from: f32, to: f32, span: f32) -> f32 {
    let u = (t / span).min(1.);
    (TAU * (from * t + (to - from) * t * u * 0.5)).sin()
}
pub struct Sounds {
    all: Vec<Option<Sound>>,
}
const SHOOT: usize = 0;
const STICK: usize = 1;
const FREE: usize = 2;
const JUMP: usize = 3;
const LAND: usize = 4;
const SLASH: usize = 5;
const HIT: usize = 6;
const CLANG: usize = 7;
const THROW: usize = 8;
const HURT: usize = 9;
const BOOM: usize = 10;
const BREAK: usize = 11;
const BELL: usize = 12;
const READY: usize = 13;
const TELL: usize = 14;
const MISS: usize = 15;
const GLINT: usize = 16;
const DREAD: usize = 17;
const SWAT: usize = 18;
const PIERCE: usize = 19;
const CLEAN: usize = 20;
fn make(i: usize) -> Vec<u8> {
    let mut n = Noise(i as u32 * 977 + 5, 0.);
    match i {
        SHOOT => wav(0.13, |t, k| {
            (n.soft(0.5) * 0.7 + sweep(t, 700., 2100., 0.12) * 0.22) * (1. - k).powi(2) * 0.6
        }),
        STICK => wav(0.16, |t, _| {
            let ring = (t * TAU * 1900.).sin() * 0.3 + (t * TAU * 2870.).sin() * 0.18;
            ring * (-t * 34.).exp() + (t * TAU * 210.).sin() * (-t * 46.).exp() * 0.7
        }),
        FREE => wav(0.2, |_, k| {
            n.soft(0.12 + 0.3 * k) * (k * std::f32::consts::PI).sin() * 0.85
        }),
        JUMP => wav(0.12, |t, k| {
            sweep(t, 230., 470., 0.1) * (1. - k).powi(2) * 0.3
        }),
        LAND => wav(0.12, |t, _| {
            sweep(t, 150., 60., 0.1) * (-t * 34.).exp() * 0.7 + n.soft(0.2) * (-t * 50.).exp() * 0.5
        }),
        SLASH => wav(0.15, |_, k| {
            n.soft(0.65 - 0.5 * k) * (k * std::f32::consts::PI).sin().powi(2) * 0.75
        }),
        HIT => wav(0.17, |t, _| {
            sweep(t, 330., 70., 0.09) * (-t * 26.).exp() * 0.8
                + n.soft(0.6) * (-t * 60.).exp() * 0.7
        }),
        CLANG => wav(0.4, |t, _| {
            [1240., 1893., 2710., 3420.]
                .iter()
                .enumerate()
                .map(|(i, f)| (t * TAU * f).sin() * (-t * (11. + 6. * i as f32)).exp())
                .sum::<f32>()
                * 0.2
        }),
        THROW => wav(0.2, |t, k| {
            (n.soft(0.35) * 0.8 + sweep(t, 420., 130., 0.2) * 0.35) * (1. - k).powi(2) * 0.8
        }),
        HURT => wav(0.3, |t, k| {
            (sweep(t, 420., 110., 0.28) + sweep(t, 433., 100., 0.28)) * (1. - k).powi(2) * 0.36
        }),
        BOOM => wav(0.9, |t, k| {
            n.soft(0.06) * (1. - k).powi(2) * 2.6 + sweep(t, 90., 34., 0.5) * (-t * 5.).exp() * 0.75
        }),
        BREAK => wav(0.22, |t, _| {
            let grit = if n.raw() > 0.55 { n.raw() } else { 0. };
            grit * (-t * 17.).exp() * 0.55 + sweep(t, 180., 70., 0.1) * (-t * 28.).exp() * 0.5
        }),
        BELL => wav(2.6, |t, _| {
            // 종의 부분음. 낮은 것이 오래 남는다.
            [
                (0.5, 0.32, 1.1),
                (1., 0.4, 1.5),
                (1.2, 0.26, 2.1),
                (1.5, 0.16, 2.8),
                (2., 0.24, 3.4),
                (2.66, 0.14, 5.),
                (4.1, 0.09, 8.),
            ]
            .iter()
            .map(|(r, a, d)| (t * TAU * 392. * r).sin() * a * (-t * d).exp())
            .sum::<f32>()
                * 0.6
        }),
        // 걸쇠를 젖히는 짧은 딸깍. 쏘는 소리보다 작고 짧아 둘이 겹쳐도 하나로 들린다.
        READY => wav(0.045, |t, _| {
            (t * TAU * 2350.).sin() * (-t * 120.).exp() * 0.5
                + n.soft(0.8) * (-t * 190.).exp() * 0.5
        }),
        // 빈손으로 끝난 짧은 헛바람. 걸리는 소리보다 낮고 작다.
        MISS => wav(0.13, |t, k| {
            (sweep(t, 300., 150., 0.12) * 0.5 + n.soft(0.25) * 0.5) * (1. - k).powi(2) * 0.6
        }),
        // 별이 번쩍이는 높고 맑은 한 번. 쳐냈을 때의 쇳소리보다 짧고 얇다.
        GLINT => wav(0.16, |t, _| {
            ((t * TAU * 2637.).sin() * 0.5 + (t * TAU * 3951.).sin() * 0.3) * (-t * 26.).exp()
        }),
        // 막지 못하는 공격의 낮은 심장 소리. 휴대폰의 작은 스피커가 못 내는 낮은 쪽만 울리지 않게
        // 북 가죽이 떨리는 가운데 소리를 섞는다.
        DREAD => wav(0.2, |t, _| {
            sweep(t, 118., 62., 0.12) * (-t * 15.).exp() * 0.6
                + sweep(t, 470., 330., 0.1) * (-t * 17.).exp() * 0.34
                + sweep(t, 690., 520., 0.08) * (-t * 26.).exp() * 0.16
                + n.soft(0.08) * (-t * 30.).exp()
        }),
        // 방망이로 받아친 듯 딱 끊기는 나무 소리에 낮은 울림.
        SWAT => wav(0.26, |t, _| {
            (t * TAU * 620.).sin() * (-t * 70.).exp() * 0.7
                + sweep(t, 210., 55., 0.14) * (-t * 15.).exp() * 0.9
                + n.soft(0.8) * (-t * 90.).exp() * 0.6
        }),
        // 천이 길게 찢기며 낮아지는 바람.
        PIERCE => wav(0.34, |t, k| {
            n.soft(0.75 - 0.6 * k) * (1. - k).powf(1.4) * 0.95
                + sweep(t, 1500., 260., 0.2) * (-t * 14.).exp() * 0.32
        }),
        // 딱 맞았을 때 위에 얹히는 맑은 두 음.
        CLEAN => wav(0.55, |t, _| {
            let late = (t - 0.05).max(0.);
            (t * TAU * 1318.).sin() * (-t * 9.).exp() * 0.34
                + (late * TAU * 1976.).sin() * (-late * 7.).exp() * 0.3
        }),
        _ => wav(0.11, |t, k| {
            (t * TAU * 1320.).sin().signum() * (1. - k) * 0.1
        }),
    }
}
impl Sounds {
    pub async fn load() -> Self {
        let mut all = vec![];
        for i in 0..=CLEAN {
            all.push(load_sound_from_bytes(&make(i)).await.ok());
        }
        Self { all }
    }
    pub fn play(&self, e: Event) {
        if let Event::Feat(_, trick, clean) = e {
            use crate::tow::Trick;
            let first = match trick {
                Trick::Swat => (SWAT, 1.),
                Trick::Pierce => (PIERCE, 1.),
                Trick::Bounce => (CLANG, 0.9),
            };
            self.sound(first);
            if clean {
                self.sound((CLEAN, 0.8));
            }
            return;
        }
        let one = match e {
            Event::Ready => (READY, 0.4),
            Event::Shoot => (SHOOT, 0.5),
            Event::Stick(_) | Event::Grab(_) => (STICK, 0.75),
            Event::Release(_) => (FREE, 0.5),
            Event::Jump(_) => (JUMP, 0.6),
            Event::Land(_, v) => (LAND, (v / 16.).min(1.) * 0.7),
            Event::Bump(_) => (LAND, 0.5),
            Event::Slash => (SLASH, 0.55),
            Event::Hit(_, hard) => (HIT, if hard { 1. } else { 0.75 }),
            Event::Clang(_) => (CLANG, 0.8),
            Event::Throw(_) => (THROW, 0.8),
            Event::Hurt(_) => (HURT, 0.8),
            Event::Slam(_) | Event::Smash(_) => (BOOM, 0.55),
            Event::Burst(_, big) => (if big { BOOM } else { BREAK }, 0.9),
            Event::Brick(_) => (BREAK, 0.4),
            Event::Crack(_) => (BREAK, 0.6),
            Event::Crash(_, k) => (BOOM, k),
            Event::Bell(_) => (BELL, 0.9),
            Event::Tell(_) => (TELL, 0.5),
            Event::Miss(_) => (MISS, 0.5),
            Event::Glint(_) => (GLINT, 0.6),
            Event::Dread(_) => (DREAD, 0.9),
            Event::Feat(..) | Event::Wake(_) | Event::Win => return,
        };
        self.sound(one);
    }
    // 별도 전투 사건을 만들지 않아 카메라 충격이나 잡기 자세를 일으키지 않는다.
    pub(super) fn laundry(&self, o: crate::opening::Opening) {
        use crate::opening::{Beat, SIGNAL};
        match o.beat {
            Beat::Walk => {
                for (start, len) in SIGNAL {
                    if o.signal_age == start {
                        self.sound(if len == SIGNAL[2].1 {
                            (CLANG, 0.48)
                        } else {
                            (STICK, 0.42)
                        });
                    }
                }
            }
            Beat::Scarf if o.age == 1 => self.sound((CLANG, 0.32)),
            Beat::Pull if o.age == 1 => self.sound((FREE, 0.35)),
            _ => (),
        }
    }
    fn sound(&self, (i, volume): (usize, f32)) {
        if let Some(s) = &self.all[i] {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 북소리의 힘이 휴대폰 스피커가 내는 300 Hz 위에도 있다.
    #[test]
    fn the_warning_drum_reaches_a_phone_speaker() {
        let bytes = make(DREAD);
        let wave: Vec<f32> = bytes[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| f32::from(i16::from_le_bytes(*b)))
            .collect();
        let power = |hz: f32| {
            let (mut re, mut im) = (0., 0.);
            for (n, v) in wave.iter().enumerate() {
                let (s, c) = (TAU * hz * n as f32 / RATE).sin_cos();
                (re, im) = (re + v * c, im + v * s);
            }
            re * re + im * im
        };
        let sum = |from: u32, to: u32| (from..to).step_by(5).map(|h| power(h as f32)).sum::<f32>();
        let (low, high) = (sum(20, 300), sum(300, 2000));
        assert!(high > low * 0.25);
    }
}
