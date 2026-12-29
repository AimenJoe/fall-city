#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub modern: bool,
    pub jump_buffer: u8,
    pub variable: bool,
    pub launch: f32,
    pub camera: f32,
    pub speed: f32,
    pub accel: f32,
    pub gravity: f32,
    pub jump: f32,
    pub cut_jump: f32,
    pub coyote: u8,
    pub buffer: u8,
    pub windup: u8,
    pub active: u8,
    pub recovery: u8,
    pub hitstop: u8,
    pub dash_ticks: u8,
    pub dash_invul: u8,
    pub dash_cooldown: u8,
    pub dash_speed: f32,
    pub reach: f32,
    /// 종을 친 뒤 잔상 문이 열려 있는 틱. 바꾸면 docs/decisions/0008과 route의 시험도 다시 본다.
    pub gate: u8,
}
impl Default for Tuning {
    fn default() -> Self {
        Self::a()
    }
}
impl Tuning {
    pub fn motion(self, modern: bool) -> Self {
        let base = Self::a();
        if modern {
            Self {
                modern,
                accel: base.accel,
                jump: base.jump,
                cut_jump: base.cut_jump,
                coyote: base.coyote,
                jump_buffer: base.jump_buffer,
                ..self
            }
        } else {
            Self {
                modern,
                accel: 1.3,
                jump: 11.8,
                cut_jump: 0.45,
                coyote: 5,
                jump_buffer: 6,
                ..self
            }
        }
    }
    pub const fn a() -> Self {
        Self {
            modern: true,
            jump_buffer: 9,
            variable: false,
            launch: 16.,
            camera: 0.,
            speed: 4.5,
            accel: 3.,
            gravity: 0.50,
            jump: 13.2,
            cut_jump: 0.62,
            coyote: 8,
            buffer: 6,
            windup: 5,
            active: 4,
            recovery: 10,
            hitstop: 3,
            dash_ticks: 11,
            dash_invul: 6,
            dash_cooldown: 30,
            dash_speed: 12.0,
            reach: 52.0,
            gate: 40,
        }
    }
    #[cfg(feature = "dev")]
    pub fn b() -> Self {
        Self {
            variable: true,
            camera: 12.,
            windup: 7,
            recovery: 12,
            hitstop: 5,
            ..Self::a()
        }
    }
    #[cfg(feature = "dev")]
    pub fn export(&self) -> String {
        format!("modern={}\njump_buffer={}\nvariable={}\nlaunch={}\ncamera={}\nspeed={:.2}\naccel={:.2}\ngravity={:.2}\njump={:.2}\ncut_jump={:.2}\ncoyote={}\nbuffer={}\nwindup={}\nactive={}\nrecovery={}\nhitstop={}\ndash_ticks={}\ndash_invul={}\ndash_cooldown={}\ndash_speed={:.2}\nreach={:.2}\ngate={}\n", self.modern,self.jump_buffer,self.variable,self.launch,self.camera,self.speed,self.accel,self.gravity,self.jump,self.cut_jump,self.coyote,self.buffer,self.windup,self.active,self.recovery,self.hitstop,self.dash_ticks,self.dash_invul,self.dash_cooldown,self.dash_speed,self.reach,self.gate)
    }
}

/// 갈고리 구간의 수치. 길이는 화면 단위(한 칸 40), 시간은 틱(1/60초)이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hook {
    pub run: f32,
    pub run_accel: f32,
    pub run_brake: f32,
    /// 공중에서 스틱만으로 내는 속도. 줄로 얻은 더 빠른 속도는 깎지 않는다.
    pub air: f32,
    pub air_accel: f32,
    pub jump: f32,
    pub jump_cut: f32,
    pub gravity_up: f32,
    pub gravity_down: f32,
    pub fall: f32,
    pub coyote: u8,
    pub buffer: u8,
    /// 땅에서 스틱이 수평보다 이만큼(도) 위나 아래까지면 옆이 아니라 앞 위로 쏜다. 공중에서는 겨눈 그대로다.
    pub flat_up: f32,
    pub flat_down: f32,
    /// 옆으로 `hug` 안의 벽은 몸에 닿은 것으로 보고, `climb`보다 먼 자리에만 건다.
    pub hug: f32,
    pub climb: f32,
    /// 갈고리가 닿는 거리와 날아가는 빠르기.
    pub range: f32,
    pub shot: f32,
    /// 걸리는 순간 몸이 튀어 나가는 속도.
    pub kick: f32,
    /// 줄이 쉬는 길이보다 멀 때 당기는 힘.
    pub pull: f32,
    /// 걸렸을 때 줄의 쉬는 길이가 거리의 얼마인가.
    pub slack: f32,
    pub short: f32,
    pub reel: f32,
    /// 매달려 좌우로 미는 힘.
    pub pump: f32,
    pub top: f32,
    /// 이보다 짧게 톡 치면 느려지지 않는다. 여기부터 `linger`까지는 실제 시간(1/60초)이다.
    pub quick: f32,
    /// 제 속도에서 가장 느린 데까지 걸리는 시간.
    pub ramp: f32,
    /// 눌러 겨누는 동안 시간이 가는 빠르기.
    pub slow: f32,
    /// 가득 찬 집중이 버티는 시간.
    pub focus: f32,
    /// 집중이 이만큼(1이 가득) 남으면 제 속도로 돌아오기 시작한다.
    pub fade: f32,
    /// 공중에서 새로 걸 때 차는 집중.
    pub regain: f32,
    /// 겨누다 스틱을 놓아도 이만큼은 겨누던 쪽을 기억한다.
    pub linger: f32,
    /// 줄 감기는 스틱이 이보다 곧게(옆/위아래) 설 때만 한다.
    pub steep: f32,
    /// 누르기 전 이만큼(틱) 안에 민 스틱은 겨누려던 것으로 본다.
    pub early: u8,
    /// 겨누는 동안 고른 자리를 붙드는 각도. 새 자리가 스틱에 이만큼 더 가까우면 옮긴다.
    pub cling: f32,
    /// 겨누는 동안 잡고 있던 적을 더 벗어나야 놓는 각도.
    pub clutch: f32,
    /// 땅에서 옆으로 겨누던 것을 더 벗어나야 푸는 각도(도).
    pub level: f32,
    /// 점프로 끊을 때 적어도 이만큼은 위로 난다.
    pub hop: f32,
    /// 금 간 기둥이 버티는 시간.
    pub strain: u8,
    pub throw: f32,
    pub windup: u8,
    pub active: u8,
    pub recovery: u8,
    /// 이보다 빠르면 검이 두 배로 들어가고 벽돌을 뚫고 지나간다.
    pub rush: f32,
}
pub const HOOK: Hook = Hook {
    run: 5.8,
    run_accel: 0.9,
    run_brake: 0.7,
    air: 6.0,
    air_accel: 0.42,
    jump: 12.8,
    jump_cut: 0.5,
    gravity_up: 0.52,
    gravity_down: 0.62,
    fall: 17.,
    coyote: 7,
    buffer: 8,
    flat_up: 12.,
    flat_down: 21.,
    hug: 40.,
    climb: 130.,
    range: 470.,
    shot: 42.,
    kick: 4.5,
    pull: 1.45,
    slack: 0.45,
    short: 46.,
    reel: 7.,
    pump: 0.34,
    top: 19.,
    quick: 7.,
    ramp: 4.,
    slow: 0.3,
    focus: 60.,
    fade: 0.15,
    regain: 0.5,
    linger: 9.,
    steep: 0.47,
    early: 15,
    cling: 0.2,
    clutch: 0.08,
    level: 3.,
    hop: 9.5,
    strain: 24,
    throw: 20.,
    windup: 3,
    active: 6,
    recovery: 8,
    rush: 10.5,
};
