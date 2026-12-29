//! 메뉴의 소리. 갈고리의 소리처럼 셈해서 만들고, 같은 쇠와 줄의 음색을 쓴다.
use crate::hook::{wav, Noise};
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    /// 고리가 다른 칸으로 옮겨 간다.
    Move,
    /// 고른 칸에 고리가 걸린다.
    Pick,
    /// 닫거나 돌아간다.
    Back,
    /// 값을 바꾼다.
    Turn,
    /// 멈춘다.
    Halt,
    /// 줄을 놓고 도시로 떨어진다.
    Fall,
}
const ALL: [(Note, f32); 6] = [
    (Note::Move, 0.22),
    (Note::Pick, 0.5),
    (Note::Back, 0.36),
    (Note::Turn, 0.4),
    (Note::Halt, 0.4),
    (Note::Fall, 0.6),
];
fn make(note: Note) -> Vec<u8> {
    let mut n = Noise::new(note as u32 * 613 + 41);
    let ring = |t: f32, f: f32, d: f32| (t * TAU * f).sin() * (-t * d).exp();
    match note {
        Note::Move => wav(0.05, |t, _| {
            ring(t, 1720., 90.) * 0.6 + n.soft(0.7) * (-t * 210.).exp() * 0.3
        }),
        Note::Pick => wav(0.26, |t, _| {
            ring(t, 1180., 22.) * 0.3
                + ring(t, 1770., 30.) * 0.18
                + ring(t, 330., 34.) * 0.5
                + n.soft(0.5) * (-t * 90.).exp() * 0.3
        }),
        Note::Back => wav(0.17, |t, k| {
            (TAU * (720. * t - 900. * t * t)).sin() * (1. - k).powi(2) * 0.4
                + n.soft(0.25) * (k * PI).sin() * 0.25
        }),
        Note::Turn => wav(0.11, |t, _| {
            let late = (t - 0.035).max(0.);
            ring(t, 1420., 70.) * 0.4 + ring(late, 1900., 60.) * 0.4
        }),
        Note::Halt => wav(0.34, |t, k| {
            ring(t, 294., 9.) * 0.4 + ring(t, 441., 12.) * 0.26 + n.soft(0.1) * (1. - k) * 0.2
        }),
        Note::Fall => wav(1.15, |t, k| {
            // 놓는 순간의 딸깍, 먼 종 하나, 점점 거세지는 바람.
            let bell =
                ring(t, 392., 2.6) * 0.3 + ring(t, 470., 3.6) * 0.16 + ring(t, 784., 5.) * 0.14;
            let snap = n.soft(0.6) * (-t * 70.).exp() * 0.5;
            let wind = n.soft(0.05 + 0.3 * k) * (k * PI).sin().powi(2) * (0.5 + k) * 0.9;
            bell + snap + wind
        }),
    }
}
#[derive(Default)]
pub struct Chime(Vec<Option<Sound>>);
impl Chime {
    pub async fn load() -> Self {
        let mut all = vec![];
        for (note, _) in ALL {
            all.push(load_sound_from_bytes(&make(note)).await.ok());
        }
        Self(all)
    }
    pub fn play(&self, note: Note) {
        if let Some(Some(s)) = self.0.get(note as usize) {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: ALL[note as usize].1,
                },
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_note_has_its_own_row_and_stays_below_the_ceiling() {
        for (i, (note, volume)) in ALL.into_iter().enumerate() {
            assert_eq!(note as usize, i);
            let peak = make(note)[44..]
                .chunks(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                .max()
                .unwrap();
            // 들리되 깨지지 않는다.
            assert!((4_000..30_000).contains(&peak), "{note:?} {peak}");
            assert!(volume <= 0.6);
        }
    }
}
