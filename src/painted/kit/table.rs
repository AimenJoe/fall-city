//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.
use super::Piece;
#[cfg(test)]
pub const SIZE: (f32, f32) = (508., 1234.);
/// 게임 한 단위에 든 점의 수.
pub const DENSE: f32 = 3.;
pub const BELL: Piece = Piece {
    at: (334., 338.),
    half: (329., 892.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const LIT: Piece = Piece {
    at: (0., 664.),
    half: (420., 892.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const FRAME: Piece = Piece {
    at: (0., 338.),
    half: (160., 892.),
    size: (330., 322.),
    pivot: (167., 97.),
};
pub const BOLT: Piece = Piece {
    at: (388., 1164.),
    half: (392., 1208.),
    size: (42., 30.),
    pivot: (21., 16.),
};
pub const RETURN: Piece = Piece {
    at: (434., 1164.),
    half: (417., 1208.),
    size: (36., 30.),
    pivot: (18., 14.),
};
pub const BOARD: Piece = Piece {
    at: (97., 1063.),
    half: (0., 1208.),
    size: (384., 52.),
    pivot: (0., 0.),
};
pub const SWAG: Piece = Piece {
    at: (0., 1164.),
    half: (196., 1208.),
    size: (384., 40.),
    pivot: (0., 0.),
};
pub const CHAIN: Piece = Piece {
    at: (326., 664.),
    half: (76., 1063.),
    size: (34., 172.),
    pivot: (17., 19.),
};
pub const ARCH: Piece = Piece {
    at: (0., 0.),
    half: (0., 892.),
    size: (312., 334.),
    pivot: (156., 331.),
};
pub const GATE: Piece = Piece {
    at: (178., 664.),
    half: (0., 1063.),
    size: (144., 194.),
    pivot: (72., 193.),
};
