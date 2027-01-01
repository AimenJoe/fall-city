use crate::{
    collision::Aabb,
    ground::Ground,
    input::Actions,
    tuning::{Tuning, DEFLECT, DEFLECT_GUARD, HASTY, LOOK_HOLD, PATIENCE},
};
/// 회피가 몸을 옮기는 길.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Evade {
    /// 보는 쪽으로 달려 나간다. 스틱을 밀면 그쪽을 본다.
    #[default]
    Ahead,
    /// 보는 쪽은 그대로 두고 뒤로 물러난다.
    Back,
    /// 줄에서 얻은 빠르기를 이어 날아간다.
    Carry,
    /// 물러난 자리에서 앞으로 파고들며 벤다.
    Lunge,
}
#[derive(Clone, Debug)]
pub struct Player {
    pub chain: u8,
    grace: u8,
    pub tethered: bool,
    pub body: Aabb,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub hp: u8,
    pub grounded: bool,
    pub attack_age: Option<u8>,
    pub attack_id: u64,
    pub aim: i8,
    buffered_aim: i8,
    pub dash_cut: bool,
    pub evade: Evade,
    /// 앞으로 피하는 몸이 공격을 쳐낼 수 있는 남은 틱.
    pub brace: u8,
    /// 회피를 마지막으로 누른 뒤 지난 틱.
    calm: u8,
    /// 그때 서두르지 않고 눌렀다.
    steady: bool,
    /// 이번에 물러나다 벽이나 발판 끝에 막혔다.
    pub(crate) cornered: bool,
    /// 되받아칠 수 있는 남은 틱.
    pub(crate) slip: u8,
    /// 파고들거나 쳐내려 할 때 앞의 적까지 남은 거리. 적을 지나쳐 가지 않는다.
    pub(crate) leash: f32,
    /// 앞의 문지기가 아직 치는 중이다. 다 물러난 뒤 그 자리에서 벤다.
    pub(crate) wary: bool,
    pub link: bool,
    /// 띄우는 베기가 닿을 때까지 맡아 둔 점프.
    pub(crate) leap: bool,
    /// 맡아 둔 점프로 뜬 뒤, 손을 떼었어도 이 틱 동안은 누르고 있는 것으로 친다.
    pub(crate) spring: u8,
    pub look_ticks: i8,
    pub dash: u8,
    pub cooldown: u8,
    pub hurt: u8,
    pub coyote: u8,
    jump_buffer: u8,
    attack_buffer: u8,
    dodge_buffer: u8,
    pub rising: bool,
    pub(crate) jumping: bool,
    pub impact: f32,
    pub dash_invul: u8,
}
impl Player {
    pub fn new() -> Self {
        Self {
            chain: 0,
            grace: 0,
            tethered: false,
            body: Aabb::new(140., 432., 28., 48.),
            vx: 0.,
            vy: 0.,
            face: 1.,
            hp: 6,
            grounded: true,
            attack_age: None,
            attack_id: 0,
            aim: 0,
            buffered_aim: 0,
            dash_cut: false,
            evade: Evade::Ahead,
            brace: 0,
            calm: u8::MAX,
            steady: true,
            cornered: false,
            slip: 0,
            leash: f32::INFINITY,
            wary: false,
            link: false,
            leap: false,
            spring: 0,
            look_ticks: 0,
            dash: 0,
            cooldown: 0,
            hurt: 0,
            coyote: 0,
            jump_buffer: 0,
            attack_buffer: 0,
            dodge_buffer: 0,
            rising: false,
            jumping: false,
            impact: 0.,
            dash_invul: 0,
        }
    }
    pub fn look(&self) -> f32 {
        if self.grounded && self.look_ticks.abs() >= LOOK_HOLD {
            self.look_ticks.signum() as f32
        } else {
            0.
        }
    }
    pub(crate) fn clear_jump_buffer(&mut self) {
        self.jump_buffer = 0;
    }
    pub fn drop_through(&mut self) {
        self.body.y += 1.;
        self.grounded = false;
        self.coyote = 0;
        self.jump_buffer = 0;
        self.vy = 2.;
    }
    pub fn lift(&mut self, v: f32) {
        self.vy = -v;
        self.grounded = false;
        self.jumping = false;
        self.rising = true;
        self.coyote = 0;
        self.jump_buffer = 0;
    }
    pub fn can_be_hit(&self) -> bool {
        self.hurt == 0 && self.dash_invul == 0 && self.hp > 0
    }
    pub(crate) fn end_chain(&mut self) {
        self.grace = 0;
    }
    pub fn cancel(&mut self) {
        self.chain = 0;
        self.grace = 0;
        self.attack_age = None;
        self.attack_buffer = 0;
        self.link = false;
        self.leap = false;
        self.spring = 0;
    }
    /// 떠서 따라 벨 때 보는 내 둘레.
    pub(crate) fn around(&self, t: Tuning) -> Aabb {
        let wide = t.reach + 14.;
        Aabb::new(
            self.body.mid() - wide,
            self.body.y - 16.,
            wide * 2.,
            self.body.h + 32.,
        )
    }
    /// 띄우는 베기가 앞에서 걷어 올리는 자리.
    pub(crate) fn scoop(&self, t: Tuning) -> Aabb {
        let wide = t.reach + 14.;
        let x = self.body.mid() - if self.face > 0. { 0. } else { wide };
        Aabb::new(x, self.body.y, wide, self.body.h)
    }
    /// 스틱을 `axis`로 두고 지금 회피하면 가는 길과 쪽.
    /// 줄을 놓고 날던 몸은 빠르기를 버리지 않는다. 스틱을 거꾸로 밀 때만 되돌아선다.
    pub fn way(&self, axis: f32, t: Tuning) -> (Evade, f32) {
        let flies = !self.grounded && self.vx.abs() > t.speed * 1.3;
        if flies && axis * self.vx >= 0. {
            (Evade::Carry, self.vx.signum())
        } else if axis.abs() > 0.01 {
            (Evade::Ahead, axis.signum())
        } else {
            (Evade::Back, -self.face)
        }
    }
    /// 물러나는 앞 절반. 이때 누른 공격은 다 물러날 때까지 맡아 둔다.
    fn recoils(&self, t: Tuning) -> bool {
        let left = if self.wary { 0 } else { t.back_ticks / 2 };
        self.evade == Evade::Back && self.dash > left
    }
    /// 회피한 바로 뒤. 물러났으면 파고들며 베고, 지나쳤으면 돌아서서 벤다.
    pub(crate) fn slips(&self) -> bool {
        self.slip > 0
    }
    /// 방금 시작한 베기를 파고들며 베는 것으로 바꾼다.
    pub(crate) fn lunge(&mut self, t: Tuning) {
        (self.slip, self.brace) = (0, 0);
        self.evade = Evade::Lunge;
        self.dash = t.windup + t.active;
        self.dash_cut = true;
        self.chain = 0;
        self.attack_age = Some(0);
        self.vx = 0.;
    }
    /// 회피로 맞지 않는 동안.
    pub(crate) fn slides(&self, t: Tuning) -> bool {
        self.dash_invul > 0 && self.cooldown + t.dash_invul > t.dash_cooldown
    }
    fn leash_left(&self) -> f32 {
        if self.face < 0. {
            self.leash
        } else {
            f32::INFINITY
        }
    }
    fn leash_right(&self) -> f32 {
        if self.face > 0. {
            self.leash
        } else {
            f32::INFINITY
        }
    }
    /// 공격을 쳐냈다. 그 자리에 서서 바로 벨 수 있다.
    pub(crate) fn deflected(&mut self) {
        (self.dash, self.brace, self.slip) = (0, 0, 0);
        self.vx = 0.;
        self.dash_invul = self.dash_invul.max(DEFLECT_GUARD);
        self.cooldown = self.cooldown.min(8);
        self.calm = u8::MAX;
    }
    /// 뒤는 보이지 않는다. 물러나다 발 디딜 데가 없으면 그 앞에서 멈춘다.
    pub(crate) fn stay_on(&mut self, was: Aabb) {
        if self.dash > 0 && self.evade == Evade::Back && !self.grounded {
            self.body = was;
            (self.vx, self.vy) = (0., 0.);
            self.grounded = true;
            self.cornered = true;
        }
    }
    /// 이번 틱에 회피가 새로 나갈 수 있다.
    pub(crate) fn evades(&self, a: &Actions) -> bool {
        (a.dodge || self.dodge_buffer > 1)
            && self.cooldown <= 1
            && self.dash == 0
            && (self.attack_age.is_none() || self.chain != 0 && a.dodge)
    }
    pub fn windup(&self, t: Tuning) -> u8 {
        t.windup + if self.chain == 3 { 3 } else { 0 }
    }
    pub fn recovery(&self, t: Tuning) -> u8 {
        t.recovery + if self.chain == 3 { 4 } else { 0 }
    }
    pub fn strike(&self, t: Tuning) -> Option<Aabb> {
        let age = self.attack_age?;
        if age < self.windup(t) || age >= self.windup(t) + t.active {
            return None;
        }
        if self.aim != 0 {
            let y = if self.aim < 0 {
                self.body.y - t.reach
            } else {
                self.body.bottom()
            };
            return Some(Aabb::new(self.body.mid() - 26., y, 52., t.reach));
        }
        let reach = if self.dash_cut {
            t.reach + 16.
        } else {
            t.reach
        };
        let x = if self.face > 0. {
            self.body.right()
        } else {
            self.body.x - reach
        };
        Some(Aabb::new(x, self.body.y + 3., reach, self.body.h - 6.))
    }
    pub fn hurt_by(&mut self, origin: f32) -> bool {
        if !self.can_be_hit() {
            return false;
        }
        self.jumping = false;
        self.rising = false;
        self.hp -= 1;
        self.hurt = 45;
        self.vx = if self.body.mid() < origin { -5. } else { 5. };
        self.vy = -5.;
        self.cancel();
        (self.slip, self.brace) = (0, 0);
        self.dash = 0;
        true
    }
    pub fn tick(&mut self, a: Actions, t: Tuning, ground: &dyn Ground) {
        if a.vertical != self.look_ticks.signum() {
            self.look_ticks = 0;
        }
        // 공중의 세로 입력은 검과 줄에만 쓴다. 착지 다음 틱부터 지상 시간을 잰다.
        if !self.grounded
            || a.attack
            || a.jump
            || a.dodge
            || self.attack_age.is_some()
            || self.dash > 0
        {
            self.look_ticks = 0;
        } else {
            self.look_ticks = (self.look_ticks + a.vertical).clamp(-LOOK_HOLD, LOOK_HOLD);
        }
        self.hurt = self.hurt.saturating_sub(1);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.dash_invul = self.dash_invul.saturating_sub(1);
        // 다 물러난 뒤에는 문지기의 공격이 끝날 때까지 기다려 준다. 일찍 물러난 손도 헛친 빈틈에 파고든다.
        if !(self.wary && self.dash == 0) {
            self.slip = self.slip.saturating_sub(1);
        }
        self.brace = self.brace.saturating_sub(1);
        self.calm = self.calm.saturating_add(1);
        // 마구 누르는 손은 쳐내지 못한다. 때를 보고 한 번 눌러야 한다.
        let poised = self.calm >= PATIENCE;
        if a.dodge {
            self.calm = 0;
            self.steady = poised;
        }
        if self.grounded {
            self.coyote = t.coyote
        } else {
            self.coyote = self.coyote.saturating_sub(1)
        }
        self.jump_buffer = if a.jump {
            t.jump_buffer
        } else {
            self.jump_buffer.saturating_sub(1)
        };
        self.attack_buffer = if a.attack {
            self.buffered_aim = a.aim;
            if matches!(self.chain, 1 | 2) {
                12
            } else {
                t.buffer
            }
        } else if self.recoils(t) {
            self.attack_buffer
        } else {
            self.attack_buffer.saturating_sub(1)
        };
        self.dodge_buffer = if a.dodge {
            t.buffer
        } else {
            self.dodge_buffer.saturating_sub(1)
        };
        if self.link && (a.jump || !self.grounded && self.attack_buffer > 0) {
            self.attack_age = None;
            self.link = false;
        }
        self.grace = self.grace.saturating_sub(1);
        if let Some(age) = self.attack_age {
            let next = age + 1;
            let link = matches!(self.chain, 1 | 2) && self.grounded;
            let live_end = self.windup(t) + t.active;
            if next >= live_end + self.recovery(t)
                || (link
                    && next >= live_end + 2
                    && self.attack_buffer > 0
                    // 앞으로 이어 베거나, 위로 띄우며 이어 간다.
                    && self.buffered_aim <= 0)
            {
                self.attack_age = None;
                self.grace = if link { 6 } else { 0 };
            } else {
                self.attack_age = Some(next);
            }
        }
        if a.dodge || (a.jump && self.coyote > 0) || !self.grounded {
            self.grace = 0;
        }
        if (a.dodge && self.cooldown == 0 || a.jump && self.coyote > 0)
            && self.chain != 0
            && self.attack_age.is_some()
        {
            self.cancel();
        }
        if self.attack_age.is_none() && self.grace == 0 {
            self.chain = 0;
        }
        if self.dash > 0 {
            self.dash -= 1;
        }
        if self.dash == 0 && self.attack_age.is_none() && a.axis.abs() > 0.01 {
            let face = a.axis.signum();
            if face != self.face && self.evade == Evade::Back {
                // 물러난 쪽으로 돌아서면 파고들 앞이 없다.
                self.evade = Evade::Ahead;
            }
            self.face = face;
        }
        if self.dodge_buffer > 0
            && self.cooldown == 0
            && self.dash == 0
            && self.attack_age.is_none()
        {
            self.evade = self.way(a.axis, t).0;
            self.cornered = false;
            self.brace = match (self.evade, self.steady) {
                (Evade::Back | Evade::Lunge, _) => 0,
                (_, true) => DEFLECT,
                _ => HASTY,
            };
            if self.evade == Evade::Carry {
                self.vx = self.vx.signum() * self.vx.abs().max(t.dash_speed);
                self.vy = self.vy.min(0.);
            } else {
                self.rising = false;
                self.vy = 0.;
            }
            self.jumping = false;
            (self.dash, self.slip) = if self.evade == Evade::Back {
                (t.back_ticks, t.riposte)
            } else {
                (t.dash_ticks, t.turnabout)
            };
            self.dash_invul = self.dash_invul.max(t.dash_invul);
            self.cooldown = t.dash_cooldown;
            self.dodge_buffer = 0;
        }
        if self.jump_buffer > 0 && self.coyote > 0 {
            if self.dash > 0 {
                self.vx = match self.evade {
                    Evade::Back => -self.face * t.dash_speed * 0.6,
                    _ => self.face * t.dash_speed,
                };
                self.dash = 0;
                self.dash_invul = 0;
            }
            self.slip = 0;
            self.jumping = true;
            self.vy = -t.jump;
            self.grounded = false;
            self.coyote = 0;
            self.jump_buffer = 0;
        }
        if self.attack_buffer > 0 && self.attack_age.is_none() && !self.recoils(t) {
            self.link = false;
            let back = self.evade == Evade::Back;
            let lunge = back && self.slips() && self.buffered_aim == 0;
            self.dash_cut = self.dash > 0 && !back;
            self.aim = if self.dash_cut || (self.buffered_aim > 0 && self.grounded) {
                0
            } else {
                self.buffered_aim
            };
            self.chain = if self.grounded && self.aim == 0 && !self.dash_cut && !self.tethered {
                if self.grace > 0 {
                    self.chain + 1
                } else {
                    1
                }
            } else {
                0
            };
            self.grace = 0;
            self.attack_age = Some(if self.dash_cut { t.windup } else { 0 });
            if lunge {
                self.lunge(t);
            } else if self.aim != 0 {
                // 위나 아래로 벤 뒤의 콤보는 되받아치기가 끼어들지 않는다.
                self.slip = 0;
            }
            self.attack_id = self.attack_id.wrapping_add(1);
            self.attack_buffer = 0;
        }
        if self.dash > 0 {
            let ahead = self.face * t.dash_speed;
            let left = f32::from(self.dash) / f32::from(t.back_ticks);
            self.vx = match self.evade {
                Evade::Ahead => ahead,
                Evade::Back => -self.face * t.back_speed * left,
                Evade::Carry => self.vx,
                Evade::Lunge => {
                    let pace = t.lunge / f32::from(t.windup + t.active);
                    let most = if self.wary { 0. } else { self.leash };
                    self.face * pace.min(most)
                }
            };
            self.vy = if self.evade == Evade::Carry {
                (self.vy + t.gravity).min(0.)
            } else {
                0.
            };
        } else if self.tethered {
            self.vy += t.gravity;
            self.jumping = false;
        } else {
            let target = a.axis * t.speed * if self.attack_age.is_some() { 0.65 } else { 1. };
            // Keep knockback and post-dash carry separate from normal steering.
            let rate = if self.hurt > 40 || self.vx.abs() > t.speed {
                1.3
            } else if self.grounded {
                if target == 0. {
                    3.6
                } else if self.vx * target < 0. {
                    5.25
                } else {
                    t.accel
                }
            } else if self.vx * target < 0. {
                5.75
            } else if self.jumping && target.abs() < self.vx.abs() {
                // Relaxing the stick coasts. Reversing above still brakes immediately.
                0.16
            } else if target != 0. {
                3.5
            } else {
                2.0
            };
            self.vx += (target - self.vx).clamp(-rate, rate);
            if !self.rising && !a.jump_held && self.vy < -t.jump * t.cut_jump {
                self.vy = -t.jump * t.cut_jump;
            }
            // Only normal jump arcs change. Keep lift, hit and ledge falls intact.
            let g = if self.jumping {
                if a.jump_held && self.vy.abs() < 1.25 {
                    // Give held jumps a short window to correct the landing.
                    0.38
                } else if self.vy < 0. {
                    0.62
                } else {
                    0.84
                }
            } else {
                t.gravity
            };
            self.vy = (self.vy + g).min(18.);
        }
        if self.brace > 0 {
            // 칠 참인 적 앞에서 버틴다.
            self.vx = self.vx.clamp(-self.leash_left(), self.leash_right());
        }
        self.vy = self.vy.max(ground.top() - self.body.y);
        self.impact = self.vy;
        if self.vy >= 0. {
            self.rising = false;
        }
        let hit = ground.walk(
            &mut self.body,
            macroquad::math::vec2(self.vx, self.vy),
            self.tethered,
        );
        if hit.0 {
            self.cornered |= self.dash > 0 && self.evade == Evade::Back;
            self.vx = 0.;
        }
        if hit.1 {
            self.vy = 0.;
        }
        self.grounded = hit.2;
        if self.grounded {
            self.jumping = false;
        }
    }
}
