//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.
use super::Piece;
#[cfg(test)]
pub const SIZE: (f32, f32) = (508., 916.);
/// 게임 한 단위에 든 점의 수.
pub const DENSE: f32 = 3.;
pub const BELL: Piece = Piece {
    at: (250., 326.),
    half: (0., 804.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const LIT: Piece = Piece {
    at: (0., 576.),
    half: (91., 804.),
    size: (174., 224.),
    pivot: (87., 28.),
};
pub const FRAME: Piece = Piece {
    at: (0., 0.),
    half: (216., 576.),
    size: (330., 322.),
    pivot: (167., 97.),
};
pub const BOLT: Piece = Piece {
    at: (292., 804.),
    half: (378., 804.),
    size: (42., 30.),
    pivot: (21., 16.),
};
pub const RETURN: Piece = Piece {
    at: (338., 804.),
    half: (403., 804.),
    size: (36., 30.),
    pivot: (18., 14.),
};
pub const LAMP: Piece = Piece {
    at: (182., 804.),
    half: (261., 804.),
    size: (54., 96.),
    pivot: (27., 10.),
};
pub const CHAIN: Piece = Piece {
    at: (178., 576.),
    half: (240., 804.),
    size: (34., 172.),
    pivot: (17., 19.),
};
pub const GEAR: Piece = Piece {
    at: (0., 326.),
    half: (385., 576.),
    size: (246., 246.),
    pivot: (123., 123.),
};
