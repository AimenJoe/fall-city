//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.
use super::Prop;
/// 게임 한 단위에 든 점의 수.
pub const DENSE: f32 = 2.;
pub const AWNING: Prop = Prop {
    at: (0., 424.),
    size: (296., 186.),
    pivot: (148.0, 184.0),
};
pub const STALL: Prop = Prop {
    at: (0., 786.),
    size: (224., 112.),
    pivot: (112.0, 111.0),
};
pub const TABLE: Prop = Prop {
    at: (0., 614.),
    size: (236., 168.),
    pivot: (118.0, 167.0),
};
pub const BOLTS: Prop = Prop {
    at: (240., 614.),
    size: (142., 156.),
    pivot: (71.0, 154.0),
};
pub const TANK: Prop = Prop {
    at: (386., 614.),
    size: (96., 156.),
    pivot: (48.0, 154.0),
};
pub const MOTOR: Prop = Prop {
    at: (0., 220.),
    size: (220., 200.),
    pivot: (109.0, 93.0),
};
pub const LINE: Prop = Prop {
    at: (0., 0.),
    size: (304., 216.),
    pivot: (150.0, 9.0),
};
pub const MACHINE: Prop = Prop {
    at: (0., 902.),
    size: (92., 84.),
    pivot: (46.0, 83.0),
};
pub const BASKET: Prop = Prop {
    at: (96., 902.),
    size: (86., 74.),
    pivot: (43.0, 72.0),
};
pub const ORANGES: Prop = Prop {
    at: (186., 902.),
    size: (82., 72.),
    pivot: (41.0, 71.0),
};
pub const SOCK: Prop = Prop {
    at: (228., 786.),
    size: (122., 100.),
    pivot: (61.0, 98.0),
};
pub const SIGN: Prop = Prop {
    at: (354., 786.),
    size: (102., 90.),
    pivot: (50.0, 9.0),
};
pub const RUBBLE: Prop = Prop {
    at: (394., 902.),
    size: (112., 60.),
    pivot: (56.0, 58.0),
};
pub const KETTLE: Prop = Prop {
    at: (0., 990.),
    size: (56., 58.),
    pivot: (28.0, 57.0),
};
pub const BOWLS: Prop = Prop {
    at: (134., 990.),
    size: (46., 48.),
    pivot: (23.0, 46.0),
};
pub const SCALE: Prop = Prop {
    at: (272., 902.),
    size: (78., 68.),
    pivot: (39.0, 67.0),
};
pub const IRON: Prop = Prop {
    at: (184., 990.),
    size: (46., 48.),
    pivot: (23.0, 46.0),
};
pub const SEAT: Prop = Prop {
    at: (60., 990.),
    size: (70., 54.),
    pivot: (35.0, 52.0),
};
pub const LAMP: Prop = Prop {
    at: (354., 902.),
    size: (36., 64.),
    pivot: (18.0, 6.7),
};
