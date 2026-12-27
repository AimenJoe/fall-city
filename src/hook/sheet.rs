//! tools/hook_art/atlas.py가 쓴 표. 손으로 고치지 않는다.
use super::draw::Part;
pub const BACK: Part = Part::new(2., 390., 384., 384., 0.0, 0.0);
pub const BELL: Part = Part::new(241., 1025., 150., 170., 75.0, 12.0);
pub const BRICK: Part = Part::new(390., 2., 384., 384., 0.0, 0.0);
pub const CAP_BRICK: Part = Part::new(2., 1308., 384., 34., 0.0, 0.0);
pub const CAP_STONE: Part = Part::new(394., 1208., 384., 34., 0.0, 0.0);
pub const CRAB: Part = Part::new(743., 1025., 151., 103., 85.8, 97.8);
pub const CRAB_OPEN: Part = Part::new(588., 1025., 151., 121., 91.8, 117.8);
pub const GUARD: Part = Part::new(390., 390., 325., 348., 164.6, 344.0);
pub const GUARD_ARM: Part = Part::new(395., 1025., 189., 146., 161.7, 111.3);
pub const HOLD: Part = Part::new(719., 390., 256., 341., 143.2, 336.6);
pub const IDLE: Part = Part::new(253., 778., 160., 221., 95.0, 216.0);
pub const NEEDLE: Part = Part::new(390., 1308., 74., 28., 73.2, 5.7);
pub const PASS: Part = Part::new(700., 778., 235., 201., 124.1, 198.1);
pub const PILLAR: Part = Part::new(2., 1208., 192., 96., 0.0, 0.0);
pub const PLANK: Part = Part::new(198., 1208., 192., 40., 0.0, 0.0);
pub const RISE: Part = Part::new(2., 778., 247., 243., 107.5, 146.0);
pub const RUN: Part = Part::new(2., 1025., 235., 179., 120.4, 170.1);
pub const STONE: Part = Part::new(2., 2., 384., 384., 0.0, 0.0);
pub const THROW: Part = Part::new(417., 778., 279., 221., 124.5, 209.0);
/// 문지기 발에서 어깨까지.
pub const SHOULDER: (f32, f32) = (-40.9, -273.7);
