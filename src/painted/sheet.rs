//! tools/painted/paint.py가 쓴 표. 손으로 고치지 않는다.
use super::Sheet;
pub const FLYER: Option<Sheet> = Some(Sheet {
    png: include_bytes!("../../assets/painted/flyer.png"),
    cell: (328., 268.),
    pivot: (132., 124.),
    gap: 4.,
    dense: 3.,
    faces: -1.0,
    eye: (-14.1, -0.2),
});
