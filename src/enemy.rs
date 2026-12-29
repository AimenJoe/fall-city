use crate::collision::{move_body, Aabb};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dummy,
    Patrol,
    Leaper,
    Flyer,
    Boss,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Approach,
    Tell,
    Attack,
    Recover,
    Stagger,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Swipe,
    Leap,
    Shot,
    Rush,
    Slam,
    Double,
}
#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub body: Aabb,
    pub vx: f32,
    pub life: u8,
    pub reflected: bool,
}
#[derive(Clone)]
pub struct Enemy {
    pub kind: Kind,
    pub body: Aabb,
    pub hp: u8,
    pub max_hp: u8,
    pub phase: Phase,
    pub age: u8,
    pub pattern: Pattern,
    pub face: f32,
    pub last_attack: u64,
    pub last_echo: u64,
    pub contacted: bool,
    pub target: f32,
    pub vx: f32,
    pub vy: f32,
    cycle: u8,
    pub motion: crate::combat::Motion,
}
impl Enemy {
    pub fn new(kind: Kind, x: f32) -> Self {
        let (w, h, hp, y) = match kind {
            Kind::Dummy => (36., 56., 99, 424.),
            Kind::Patrol => (36., 48., 4, 432.),
            Kind::Leaper => (38., 42., 4, 438.),
            Kind::Flyer => (42., 34., 3, 350.),
            Kind::Boss => (62., 78., 20, 402.),
        };
        Self {
            kind,
            body: Aabb::new(x, y, w, h),
            hp,
            max_hp: hp,
            phase: Phase::Approach,
            age: 0,
            pattern: Pattern::Swipe,
            face: -1.,
            last_attack: 0,
            last_echo: 0,
            contacted: false,
            target: x,
            vx: 0.,
            vy: 0.,
            cycle: 0,
            motion: Default::default(),
        }
    }
    pub fn take_strike(&mut self, id: u64) -> bool {
        if self.hp == 0 || self.last_attack == id {
            return false;
        }
        self.last_attack = id;
        self.damage()
    }
    pub fn damage(&mut self) -> bool {
        self.hp -= 1;
        if !matches!(self.kind, Kind::Boss | Kind::Dummy) && self.phase != Phase::Attack {
            self.enter(Phase::Stagger);
        }
        true
    }
    fn enter(&mut self, p: Phase) {
        self.phase = p;
        self.age = 0;
        self.contacted = false;
    }
    fn choose_pattern(&mut self) {
        self.pattern = match self.kind {
            Kind::Dummy | Kind::Patrol => Pattern::Swipe,
            Kind::Leaper => Pattern::Leap,
            Kind::Flyer => Pattern::Shot,
            Kind::Boss => {
                let seq = if self.hp * 2 > self.max_hp {
                    [Pattern::Rush, Pattern::Slam, Pattern::Double]
                } else {
                    [Pattern::Double, Pattern::Rush, Pattern::Slam]
                };
                let p = seq[(self.cycle % 3) as usize];
                self.cycle = self.cycle.wrapping_add(1);
                p
            }
        }
    }
    pub fn tell_ticks(&self) -> u8 {
        match self.pattern {
            Pattern::Swipe => 30,
            Pattern::Leap => 33,
            Pattern::Shot => 36,
            Pattern::Rush => 32,
            Pattern::Slam => 40,
            Pattern::Double => 28,
        }
    }
    pub fn attack_ticks(&self) -> u8 {
        match self.pattern {
            Pattern::Swipe => 8,
            Pattern::Leap => 36,
            Pattern::Shot => 8,
            Pattern::Rush => 22,
            Pattern::Slam => 30,
            Pattern::Double => 32,
        }
    }
    pub fn recovery_ticks(&self) -> u8 {
        match self.pattern {
            Pattern::Swipe => 34,
            Pattern::Leap => 36,
            Pattern::Shot => 32,
            Pattern::Rush => 39,
            Pattern::Slam => 44,
            Pattern::Double => 46,
        }
    }
    fn forward(&self, w: f32, h: f32) -> Aabb {
        Aabb::new(
            if self.face > 0. {
                self.body.right() - 6.
            } else {
                self.body.x - w + 6.
            },
            self.body.bottom() - h,
            w,
            h,
        )
    }
    pub fn danger(&self) -> Option<Aabb> {
        if self.phase != Phase::Attack {
            return None;
        }
        match self.pattern {
            Pattern::Swipe => Some(self.forward(70., 42.)),
            Pattern::Leap => Some(self.body),
            Pattern::Shot => None,
            Pattern::Rush => Some(self.body),
            Pattern::Slam if self.age >= 20 && (self.body.bottom() - 480.).abs() < 0.01 => Some(
                Aabb::new(self.body.mid() - 84., self.body.bottom() - 22., 168., 22.),
            ),
            Pattern::Double if self.age < 7 || (self.age >= 17 && self.age < 25) => {
                Some(self.forward(92., 57.))
            }
            _ => None,
        }
    }
    pub fn telegraph(&self) -> Option<Aabb> {
        if self.phase != Phase::Tell {
            return None;
        }
        Some(match self.pattern {
            Pattern::Swipe => self.forward(70., 42.),
            Pattern::Double => self.forward(92., 57.),
            Pattern::Rush => Aabb::new(
                if self.face > 0. {
                    self.body.x
                } else {
                    self.body.x - 198.
                },
                self.body.y,
                260.,
                self.body.h,
            ),
            Pattern::Leap => Aabb::new(self.target - 45., 448., 90., 32.),
            Pattern::Slam => Aabb::new(self.target - 84., 458., 168., 22.),
            Pattern::Shot => Aabb::new(
                if self.face > 0. {
                    self.body.mid()
                } else {
                    self.body.mid() - 720.
                },
                self.body.y + 12.,
                720.,
                10.,
            ),
        })
    }
    pub fn tick(&mut self, player: Aabb, terrain: &[Aabb]) -> Option<Projectile> {
        if self.hp == 0 || self.kind == Kind::Dummy {
            return None;
        }
        self.age = self.age.saturating_add(1);
        let mut shot = None;
        let distance = player.mid() - self.body.mid();
        match self.phase {
            Phase::Approach => {
                self.face = if distance >= 0. { 1. } else { -1. };
                let threshold = match self.kind {
                    // 칼끝은 중심에서 96까지 닿는다. 더 멀리서 멈추면 가만히 선 사람을 늘 놓친다.
                    Kind::Patrol => 90.,
                    Kind::Leaper => 185.,
                    Kind::Flyer => 340.,
                    Kind::Boss => 250.,
                    _ => 0.,
                };
                self.vx = self.face
                    * if self.kind == Kind::Boss {
                        1.65
                    } else if self.kind == Kind::Flyer {
                        1.8
                    } else {
                        2.15
                    };
                if distance.abs() < threshold {
                    self.choose_pattern();
                    let limit = match self.pattern {
                        Pattern::Slam => 96.,
                        Pattern::Leap => 168.,
                        _ => 960.,
                    };
                    self.target = (self.body.mid() + distance.clamp(-limit, limit))
                        .clamp(self.body.w * 0.5, 960. - self.body.w * 0.5);
                    self.enter(Phase::Tell);
                    self.vx = 0.;
                }
            }
            Phase::Tell => {
                self.vx = 0.;
                if self.age >= self.tell_ticks() {
                    self.enter(Phase::Attack);
                    match self.pattern {
                        Pattern::Leap => {
                            self.vx = ((self.target - self.body.mid()) / 24.).clamp(-7., 7.);
                            self.vy = -10.;
                        }
                        Pattern::Slam => {
                            self.vx = ((self.target - self.body.mid()) / 12.).clamp(-8., 8.);
                            self.vy = -6.;
                        }
                        Pattern::Rush => {
                            self.vx = self.face * 9.;
                        }
                        Pattern::Shot => {
                            shot = Some(Projectile {
                                body: Aabb::new(self.body.mid(), self.body.y + 12., 16., 10.),
                                vx: self.face * 6.8,
                                life: 120,
                                reflected: false,
                            });
                        }
                        _ => {}
                    }
                }
            }
            Phase::Attack => {
                if self.pattern == Pattern::Leap && self.age >= 24 {
                    self.vx = 0.;
                }
                if self.pattern == Pattern::Slam && self.age >= 12 {
                    self.vx = 0.;
                    self.vy = 15.;
                }
                if self.pattern == Pattern::Double && self.age == 17 {
                    self.contacted = false;
                }
                if self.age >= self.attack_ticks() {
                    self.enter(Phase::Recover);
                    self.vx = 0.;
                }
            }
            Phase::Recover => {
                self.vx = 0.;
                if self.age >= self.recovery_ticks() {
                    self.enter(Phase::Approach);
                }
            }
            Phase::Stagger => {
                self.vx = 0.;
                if self.age >= 12 {
                    self.enter(Phase::Approach);
                }
            }
        }
        if self.kind != Kind::Flyer {
            self.vy = (self.vy + 0.50).min(18.);
        } else {
            self.vy = 0.;
        }
        let hit = move_body(&mut self.body, self.vx, self.vy, terrain);
        if hit.0 {
            self.vx = 0.;
        }
        if hit.1 {
            self.vy = 0.;
        }
        shot
    }
}
