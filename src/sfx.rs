//! 그림 없이 셈해서 만드는 짧은 신호음. 월드의 사건을 듣고 낸다.
use crate::world::Event;
use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

pub struct Sfx {
    hit: Option<Sound>,
    chime: Option<Sound>,
    rewind: Option<Sound>,
}
impl Sfx {
    pub async fn load() -> Self {
        Self {
            hit: load_sound_from_bytes(&tone(false)).await.ok(),
            chime: load_sound_from_bytes(&tone(true)).await.ok(),
            rewind: load_sound_from_bytes(&sweep()).await.ok(),
        }
    }
    pub fn play(&self, e: Event) {
        let sound = match e {
            Event::Hit => &self.hit,
            Event::Lift | Event::Unlock | Event::Parry => &self.chime,
            Event::Rewind => &self.rewind,
            // 맞는 소리는 갈고리 쪽 소리가 맡고, 이긴 것은 화면이 알린다.
            Event::Hurt | Event::Win => &None,
        };
        if let Some(s) = sound {
            play_sound_once(s);
        }
    }
}
/// 되감기: 작게 시작해 커지다가 닿는 순간 끊긴다. 길이는 되짚어 가는 시간과 같다.
fn sweep() -> Vec<u8> {
    let n = 22050 * u32::from(crate::tuning::REWIND) / 60;
    let mut phase = 0_f32;
    wav(n, |_, k| {
        phase += 0.05 + 0.13 * k * k;
        (phase.sin() + 0.4 * (phase * 1.5).sin()) * k * k * (1. - k.powi(12)) * 0.2
    })
}
fn tone(lift: bool) -> Vec<u8> {
    wav(2205, |i, k| {
        let bend = if lift {
            0.09 + 0.11 * k
        } else {
            0.12 + 0.07 * (1. - k)
        };
        (i * bend).sin() * (1. - k).powi(3) * 0.28
    })
}
fn wav(n: u32, mut wave: impl FnMut(f32, f32) -> f32) -> Vec<u8> {
    let mut b = b"RIFF".to_vec();
    b.extend((36 + n * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(22050u32.to_le_bytes());
    b.extend(44100u32.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((n * 2).to_le_bytes());
    for i in 0..n {
        let v = (wave(i as f32, i as f32 / n as f32) * 32767.) as i16;
        b.extend(v.to_le_bytes());
    }
    b
}
