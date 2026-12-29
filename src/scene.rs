//! 여는 장면의 표. 탐험은 `Explore`에서 시작하고 나머지는 연습과 개발용이다.
//! 차례는 개발용 숫자 키와 연습실 목록, 브라우저 시험이 보는 번호다. 새 장면은 끝에 더한다.
use crate::{
    enemy::Kind,
    route::{Room, BELFRY_DOOR},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
// 운영판은 탐험과 연습만 연다.
#[cfg_attr(not(any(test, feature = "dev")), allow(dead_code))]
pub enum Scene {
    Dummy,
    Patrol,
    Leaper,
    Flyer,
    Boss,
    Mixed,
    Shaft,
    Explore,
    Footwork,
    EchoGate,
    Training,
    City,
}
pub struct Spec {
    pub room: Room,
    pub foes: &'static [(Kind, f32)],
    /// 문으로 들어오지 않고 처음부터 서 있을 자리.
    pub start: Option<f32>,
    /// 개발판에서 전투 수치를 옆에 띄운다.
    #[cfg(feature = "dev")]
    pub tuning: bool,
}
const PLAIN: Spec = Spec {
    room: Room::Arena,
    foes: &[],
    start: None,
    #[cfg(feature = "dev")]
    tuning: false,
};
/// 훈련장에 적을 세우고 수치를 만지는 장면.
const fn bout(foes: &'static [(Kind, f32)]) -> Spec {
    Spec {
        foes,
        #[cfg(feature = "dev")]
        tuning: true,
        ..PLAIN
    }
}
impl Scene {
    #[cfg(any(test, feature = "dev"))]
    pub const ALL: [Self; 12] = [
        Self::Dummy,
        Self::Patrol,
        Self::Leaper,
        Self::Flyer,
        Self::Boss,
        Self::Mixed,
        Self::Shaft,
        Self::Explore,
        Self::Footwork,
        Self::EchoGate,
        Self::Training,
        Self::City,
    ];
    /// 연습실 목록과 Q, E로 고르는 장면 수. 뒤의 연습과 도시는 첫 화면과 회랑에서 연다.
    #[cfg(feature = "dev")]
    const PICKS: usize = 10;
    pub const fn spec(self) -> Spec {
        match self {
            Self::Dummy => bout(&[(Kind::Dummy, 310.)]),
            Self::Patrol => bout(&[(Kind::Patrol, 550.)]),
            Self::Leaper => bout(&[(Kind::Leaper, 550.)]),
            Self::Flyer => bout(&[(Kind::Flyer, 580.)]),
            Self::Boss => bout(&[(Kind::Boss, 640.)]),
            Self::Mixed => bout(&[
                (Kind::Patrol, 480.),
                (Kind::Leaper, 720.),
                (Kind::Flyer, 820.),
            ]),
            Self::Shaft => Spec {
                room: Room::Lab,
                ..bout(&[])
            },
            Self::Explore => Spec {
                room: Room::A,
                ..PLAIN
            },
            Self::Footwork => Spec {
                room: Room::Drill,
                ..PLAIN
            },
            Self::EchoGate => Spec {
                room: Room::F,
                start: Some(BELFRY_DOOR),
                ..PLAIN
            },
            Self::City => Spec {
                room: Room::City,
                ..PLAIN
            },
            // 첫 안내를 읽는 동안은 닿지 않게 멀리서 걸어온다.
            Self::Training => Spec {
                foes: &[
                    (Kind::Patrol, 552.),
                    (Kind::Patrol, 770.),
                    (Kind::Flyer, 720.),
                ],
                ..PLAIN
            },
        }
    }
    #[cfg(feature = "dev")]
    pub fn pick(i: usize) -> Self {
        Self::ALL[i % Self::PICKS]
    }
    #[cfg(feature = "dev")]
    pub fn next(self) -> Self {
        Self::pick(self as usize + 1)
    }
    #[cfg(feature = "dev")]
    pub fn prev(self) -> Self {
        Self::pick(self as usize + Self::PICKS - 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 숫자 키와 브라우저 시험이 이 번호를 쓴다.
    #[test]
    fn numbers_never_move() {
        for (i, s) in Scene::ALL.into_iter().enumerate() {
            assert_eq!(s as usize, i);
        }
        assert_eq!(Scene::Explore as u8, 7);
        assert_eq!(Scene::Training as u8, 10);
        assert_eq!(Scene::City as u8, 11);
    }
}
