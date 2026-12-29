//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.
use super::Piece;
#[cfg(test)]
pub const SIZE: (f32, f32) = (508., 666.);
/// 게임 한 단위에 든 점의 수.
pub const DENSE: f32 = 3.;
pub const BELL: Piece = Piece {
    at: (334., 0.),
    half: (347., 326.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const LIT: Piece = Piece {
    at: (0., 326.),
    half: (0., 554.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const FRAME: Piece = Piece {
    at: (0., 0.),
    half: (178., 326.),
    size: (330., 322.),
    pivot: (167., 97.),
};
pub const BOLT: Piece = Piece {
    at: (91., 554.),
    half: (177., 554.),
    size: (42., 30.),
    pivot: (21., 16.),
};
pub const RETURN: Piece = Piece {
    at: (137., 554.),
    half: (202., 554.),
    size: (36., 30.),
    pivot: (18., 14.),
};
