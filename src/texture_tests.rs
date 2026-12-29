//! 휴대폰이 받아 주는 그림의 크기. Android의 Chrome은 한 변이 4096을 넘는 텍스처를 싣지 않고,
//! 그 그림은 검은 네모로 나온다.
use std::path::Path;

const LIMIT: u32 = 4096;

/// 폴더 아래의 PNG와 그 크기.
fn pictures(dir: &Path, out: &mut Vec<(String, [u32; 2])>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            pictures(&path, out);
        } else if path.extension().is_some_and(|e| e == "png") {
            let png = std::fs::read(&path).unwrap();
            assert_eq!(&png[12..16], b"IHDR", "{path:?}");
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            out.push((path.display().to_string(), [side(16), side(20)]));
        }
    }
}
/// 게임이 싣는 그림은 모두 `assets/`의 PNG다. 하나라도 크면 그 휴대폰에서는 보이지 않는다.
#[test]
fn every_picture_fits_the_texture_limit_of_a_phone() {
    let mut all = vec![];
    pictures(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"),
        &mut all,
    );
    assert!(all.iter().any(|(name, _)| name.ends_with("cels.png")));
    let over: Vec<_> = all
        .iter()
        .filter(|(_, size)| size.iter().any(|n| *n > LIMIT))
        .collect();
    assert!(over.is_empty(), "한 변이 {LIMIT}을 넘는다: {over:?}");
}
