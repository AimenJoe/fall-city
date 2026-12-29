//! 그림 없이 셈해서 만드는 짧은 신호음. 월드의 사건을 듣고 낸다.
use crate::world::Event;
use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

pub struct Sfx {
    hit: Option<Sound>,
    chime: Option<Sound>,
}
impl Sfx {
    pub async fn load() -> Self {
        Self {
            hit: load_sound_from_bytes(&tone(false)).await.ok(),
            chime: load_sound_from_bytes(&tone(true)).await.ok(),
        }
    }
    pub fn play(&self, e: Event) {
        let sound = match e {
            Event::Hit => &self.hit,
            Event::Lift | Event::Unlock | Event::Parry => &self.chime,
            // 맞는 소리는 갈고리 쪽 소리가 맡고, 이긴 것은 화면이 알린다.
            Event::Hurt | Event::Win => &None,
        };
        if let Some(s) = sound {
            play_sound_once(s);
        }
    }
}
fn tone(lift: bool) -> Vec<u8> {
    let n = 2205u32;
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
        let k = i as f32 / n as f32;
        let a = (1. - k).powi(3) * 0.28;
        let v = ((i as f32
            * if lift {
                0.09 + 0.11 * k
            } else {
                0.12 + 0.07 * (1. - k)
            })
        .sin()
            * a
            * 32767.) as i16;
        b.extend(v.to_le_bytes());
    }
    b
}
