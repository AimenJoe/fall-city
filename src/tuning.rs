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
