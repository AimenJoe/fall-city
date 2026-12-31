#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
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
    /// 뒤로 물러나는 회피의 틱과 첫 틱의 빠르기. 남은 틱만큼 느려져 스스로 멈춘다.
    pub back_ticks: u8,
    pub back_speed: f32,
    /// 물러난 뒤 되받아 파고드는 거리. 무거운 무기는 같은 거리를 천천히 간다.
    pub lunge: f32,
    /// 물러나기를 누른 뒤 이만큼 안에 베면 되받아친다. 두 번 휘두르는 공격이 다 끝날 때까지 간다.
    pub riposte: u8,
    /// 지나친 적은 이만큼 안에 베면 돌아서서 되받아친다.
    pub turnabout: u8,
    pub reach: f32,
    /// 종을 친 뒤 잔상 문이 열려 있는 틱. 바꾸면 docs/decisions/0008과 route의 시험도 다시 본다.
    pub gate: u8,
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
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
            dash_invul: 10,
            dash_cooldown: 30,
            dash_speed: 12.0,
            back_ticks: 10,
            back_speed: 19.0,
            lunge: 108.0,
            riposte: 40,
            turnabout: 24,
            reach: 52.0,
            gate: 40,
        }
    }
}
#[cfg(feature = "dev")]
impl Tuning {
    pub fn export(&self) -> String {
        format!("jump_buffer={}\nvariable={}\nlaunch={}\ncamera={}\nspeed={:.2}\naccel={:.2}\ngravity={:.2}\njump={:.2}\ncut_jump={:.2}\ncoyote={}\nbuffer={}\nwindup={}\nactive={}\nrecovery={}\nhitstop={}\ndash_ticks={}\ndash_invul={}\ndash_cooldown={}\ndash_speed={:.2}\nback_ticks={}\nback_speed={:.2}\nlunge={:.2}\nriposte={}\nturnabout={}\nreach={:.2}\ngate={}\n", self.jump_buffer,self.variable,self.launch,self.camera,self.speed,self.accel,self.gravity,self.jump,self.cut_jump,self.coyote,self.buffer,self.windup,self.active,self.recovery,self.hitstop,self.dash_ticks,self.dash_invul,self.dash_cooldown,self.dash_speed,self.back_ticks,self.back_speed,self.lunge,self.riposte,self.turnabout,self.reach,self.gate)
    }
}

/// 잔상을 쓰면 지나온 자취를 이 틱 동안 거꾸로 되짚어 간다. 그동안은 맞지 않는다.
pub const REWIND: u8 = 20;
/// 돌아온 뒤에도 이 틱 동안은 맞지 않는다. 적 한가운데로 돌아와도 한 번은 피할 수 있다.
pub const RETURN_GUARD: u8 = 18;

/// 앞으로 피하며 쳐낼 수 있는 틱. 이보다 일찍 누르면 그냥 지나친다.
pub const DEFLECT: u8 = 14;
/// 앞서 누른 회피에서 이만큼 지나지 않아 또 누르면, 쳐낼 수 있는 틱이 `HASTY`로 준다.
pub const PATIENCE: u8 = 45;
pub const HASTY: u8 = 3;
/// 쳐내면 적이 이만큼 비틀거린다. 검으로 맞부딪치면 때가 더 짧은 대신 더 오래 비틀거린다.
pub const DAZE: u8 = 40;
pub const CLASH: u8 = 66;
/// 쳐낸 바로 뒤에 맞지 않는 틱.
pub const DEFLECT_GUARD: u8 = 14;
/// 닿기 이만큼 앞에서 쳐낼 때를 알리는 별이 번쩍인다.
pub const GLINT: u8 = 28;
/// 회피하는 몸의 양옆으로 이만큼까지 온 공격은 스친 것으로 친다.
pub const BRUSH: f32 = 48.;
/// 띄운 적은 공중에서 이만큼 벤다. 마지막 한 대가 날려 버린다.
pub const AIR_HITS: u8 = 3;
/// 공중에서 벨 때마다 나와 적이 함께 이만큼 떠오른다. 둘의 중력이 같아서 높이가 어긋나지 않는다.
pub const AIR_POP: f32 = 4.5;
/// 떨어지던 나는 적이 다시 날갯짓하기까지.
pub const FLAP: u8 = 40;
/// 줄을 탄 공격의 수치. 시간은 틱, 빠르기는 틱마다 가는 거리다.
pub struct Tow {
    /// 닿기 전 이만큼 안에 처음 눌렀거나 닿은 뒤 `late` 안에 누르면 딱 맞춘 것이다.
    pub clean: u8,
    pub late: u8,
    /// 되날리는 빠르기와 위로 얹는 만큼.
    pub send: f32,
    pub send_clean: f32,
    pub lift: f32,
    /// 벽에 건 채 이만큼 안에, 이만큼 비켜서라도 닿을 적을 노린다.
    pub look: u8,
    pub swerve: f32,
    /// 벽에 건 채 스치는 적에게는 이만큼 떨어져서부터 몸을 틀어 파고든다.
    pub lunge: f32,
    /// 꿰뚫는 동안 가장 느린 빠르기와, 적의 뒤로 더 나가는 거리.
    pub pace: f32,
    pub past: f32,
    /// 이보다 빠르면 한 대씩 더 들어간다.
    pub rush: f32,
    pub fierce: f32,
    /// 휘두르는 문지기의 앞은 이보다 빨라야 뚫린다.
    pub through: f32,
    /// 다 지나간 뒤에도 맞지 않는 틱.
    pub shield: u8,
    /// 닿는 순간의 멈춤.
    pub stop: u8,
    pub stop_clean: u8,
    /// 몸짓이 남는 틱.
    pub show: u8,
}
pub const TOW: Tow = Tow {
    clean: 5,
    late: 3,
    send: 16.,
    send_clean: 20.,
    lift: 2.5,
    look: 16,
    swerve: 26.,
    lunge: 34.,
    pace: 13.,
    past: 30.,
    rush: 12.,
    fierce: 17.,
    through: 17.,
    shield: 6,
    stop: 5,
    stop_clean: 9,
    show: 18,
};
/// 띄우기를 기다렸다가 나가는 점프는 짧게 톡 쳤어도 이만큼 누른 것으로 친다. 보통 점프의 짧은 톡은 그대로 낮다.
pub const SPRING: u8 = 6;

/// 탐험에서 체력이 다하면 이 틱 동안 쓰러져 있다가 거점에서 다시 선다. 그동안 누른 것은 버린다.
/// 땅에서 맞으면 14틱에 떨어져 25틱에 다 눕고, 마지막 10틱에 옅어진다. 이보다 짧으면 다 눕기 전에 사라진다.
pub const FALL: u8 = 36;
/// 다 누운 이 틱부터 공격이나 점프를 새로 누르면 바로 거점에서 선다. 그 누름은 일어나는 데 쓰고 버린다.
pub const LAID: u8 = 25;
/// 공중에서 쓰러지면 떨어지는 만큼 늦게 눕는다. 바닥까지 이 높이마다 한 틱씩 늦춘다.
pub const SINK: f32 = 24.;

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
    /// 땅에서 스틱이 수평보다 이만큼(도) 위나 아래까지면 앞으로 수평하게 쏜다.
    /// 공중에서는 겨눈 그대로다.
    pub flat_up: f32,
    pub flat_down: f32,
    /// 옆으로 `hug` 안의 벽은 몸에 닿은 것으로 보고, `climb`보다 먼 자리에만 건다.
    pub hug: f32,
    pub climb: f32,
    /// 갈고리가 닿는 거리와 날아가는 빠르기.
    pub range: f32,
    pub shot: f32,
    /// 날아가는 갈고리가 틱마다 떨어지는 세기와, 아무 데도 안 닿을 때 거두는 틱.
    pub weight: f32,
    pub flight: u8,
    pub grab: f32,
    pub shed: f32,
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
    /// 땅에서 옆으로 겨누던 것을 더 벗어나야 푸는 각도(도).
    pub level: f32,
    /// 겨누는 동안 잡고 있던 적을 더 벗어나야 놓는 각도.
    pub clutch: f32,
    /// 끌어온 나는 적을 띄워 두는 앞쪽 거리. 검이 닿는다.
    pub serve: f32,
    /// 땅에 내려서지 않고 둘째 갈고리부터 `regain`에 더 차는 집중.
    pub bonus: f32,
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
    weight: 0.8,
    flight: 34,
    // 앞으로 쏜 길의 위아래로 이만큼 가까운 적까지 잡는다.
    grab: 30.,
    // 땅에서 끌려가다 걸린 자리에 이만큼 다가가면 놓는다.
    shed: 80.,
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
    level: 3.,
    clutch: 0.08,
    serve: 48.,
    bonus: 0.25,
    hop: 9.5,
    strain: 24,
    throw: 20.,
    windup: 3,
    active: 6,
    recovery: 8,
    rush: 10.5,
};

/// 위아래 살피기와 세로 문턱을 넘기까지 유지하는 시간.
pub const LOOK_HOLD: i8 = 18;
