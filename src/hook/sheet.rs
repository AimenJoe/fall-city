//! tools/hook_art/atlas.py가 쓴 표. 손으로 고치지 않는다.
use super::draw::Part;
pub const BACK: Part = Part::new(2., 390., 384., 384., 0.0, 0.0);
pub const BELL: Part = Part::new(719., 390., 150., 170., 75.0, 12.0);
pub const BRICK: Part = Part::new(390., 2., 384., 384., 0.0, 0.0);
pub const CAP_BRICK: Part = Part::new(2., 928., 384., 34., 0.0, 0.0);
pub const CAP_STONE: Part = Part::new(587., 778., 384., 34., 0.0, 0.0);
pub const GUARD: Part = Part::new(390., 390., 325., 348., 164.6, 344.0);
pub const GUARD_ARM: Part = Part::new(2., 778., 189., 146., 161.7, 111.3);
pub const NEEDLE: Part = Part::new(390., 928., 74., 28., 73.2, 5.7);
pub const PILLAR: Part = Part::new(195., 778., 192., 96., 0.0, 0.0);
pub const PLANK: Part = Part::new(391., 778., 192., 40., 0.0, 0.0);
pub const STONE: Part = Part::new(2., 2., 384., 384., 0.0, 0.0);
/// 문지기 발에서 어깨까지.
pub const SHOULDER: (f32, f32) = (-40.9, -273.7);
