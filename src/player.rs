use crate::{collision::Aabb, ground::Ground, input::Actions, tuning::Tuning};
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
        if self.look_ticks.abs() >= 18 {
            self.look_ticks.signum() as f32
        } else {
            0.
        }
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
        self.dash = 0;
        true
    }
    pub fn tick(&mut self, a: Actions, t: Tuning, ground: &dyn Ground) {
        if a.vertical != self.look_ticks.signum() {
            self.look_ticks = 0;
        }
        if a.attack || a.jump || a.dodge || self.attack_age.is_some() || self.dash > 0 {
            self.look_ticks = 0;
        } else {
            self.look_ticks = (self.look_ticks + a.vertical).clamp(-18, 18);
        }
        self.hurt = self.hurt.saturating_sub(1);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.dash_invul = self.dash_invul.saturating_sub(1);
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
        if (a.dodge || a.jump && self.coyote > 0) && self.chain != 0 && self.attack_age.is_some() {
            self.cancel();
        }
        if self.attack_age.is_none() && self.grace == 0 {
            self.chain = 0;
        }
        if self.dash > 0 {
            self.dash -= 1;
        }
        if self.dash == 0 && self.attack_age.is_none() && a.axis.abs() > 0.01 {
            self.face = a.axis.signum();
        }
        if self.dodge_buffer > 0
            && self.cooldown == 0
            && self.dash == 0
            && self.attack_age.is_none()
        {
            self.rising = false;
            self.jumping = false;
            self.dash = t.dash_ticks;
            self.dash_invul = self.dash_invul.max(t.dash_invul);
            self.cooldown = t.dash_cooldown;
            self.dodge_buffer = 0;
            self.vy = 0.;
        }
        if self.jump_buffer > 0 && self.coyote > 0 {
            if self.dash > 0 {
                self.vx = self.face * t.dash_speed;
                self.dash = 0;
                self.dash_invul = 0;
            }
            self.jumping = true;
            self.vy = -t.jump;
            self.grounded = false;
            self.coyote = 0;
            self.jump_buffer = 0;
        }
        if self.attack_buffer > 0 && self.attack_age.is_none() {
            self.link = false;
            self.dash_cut = self.dash > 0;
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
            self.attack_id = self.attack_id.wrapping_add(1);
            self.attack_buffer = 0;
        }
        if self.dash > 0 {
            self.vx = self.face * t.dash_speed;
            self.vy = 0.;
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
