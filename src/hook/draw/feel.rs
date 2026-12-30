//! 사건 하나가 화면에 남기는 불꽃, 흔들림, 몸짓의 시작.
use super::*;
impl Show {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn spray(
        &mut self,
        at: Vec2,
        n: usize,
        speed: f32,
        size: f32,
        color: Color,
        look: Look,
        life: f32,
    ) {
        self.bits.spray(at, n, speed, size, color, look, life);
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn jet(
        &mut self,
        at: Vec2,
        dir: Vec2,
        wide: f32,
        n: usize,
        speed: f32,
        size: f32,
        color: Color,
        look: Look,
        life: f32,
    ) {
        let kind = Spray {
            speed,
            size,
            color,
            look,
            life,
        };
        self.bits.jet(at, dir, wide, n, &kind);
    }
    /// `p`에 닿은 힘의 방향. 던져진 적이 왔으면 그 적이 날던 쪽, 아니면 벤 쪽이다.
    pub(super) fn blow(&self, p: Vec2) -> Vec2 {
        self.flung
            .iter()
            .filter(|f| (f.0 - p).length() < 130.)
            .min_by(|a, b| (a.0 - p).length().total_cmp(&(b.0 - p).length()))
            .map(|f| f.1.normalize_or(Vec2::X))
            .unwrap_or_else(|| {
                if self.cutting < 16 {
                    self.cut
                } else {
                    (p - self.mid).normalize_or(Vec2::X)
                }
            })
    }
    pub(super) fn ring(&mut self, at: Vec2, size: f32, color: Color, life: f32) {
        self.bits
            .add(Bit::new(at, Vec2::ZERO, life, size, color, Look::Ring));
    }
    pub(super) fn jolt(&mut self, n: f32) {
        self.lens.shake(n);
    }
    /// 몸에서 `p` 쪽으로 화면을 민다.
    pub(super) fn push(&mut self, p: Vec2, n: f32) {
        self.lens.push(p - self.mid, n);
    }
    pub fn feel(&mut self, e: Event) {
        let brick = color_u8!(186, 116, 84, 255);
        let stone = color_u8!(150, 170, 180, 255);
        match e {
            Event::Stick(p) => {
                self.spray(p, 7, 6., 9., HOT, Look::Spark, 14.);
                self.ring(p, 26., PALE, 12.);
                self.push(p, 2.5);
            }
            Event::Miss(p) => self.spray(p, 3, 2.5, 7., stone, Look::Dust, 14.),
            // 벽에서 바늘이 빠진 자리에 돌가루가 인다. 몸에는 먼지를 두지 않는다.
            Event::Release(_) => {
                if let Some(at) = self.line.bitten() {
                    let out = (self.mid - at).normalize_or(Vec2::Y);
                    self.jet(at, out, 0.8, 4, 2.6, 7., stone, Look::Dust, 18.);
                }
            }
            Event::Jump(p) => {
                self.squash = -0.22;
                self.bits.puff(p, 0., 6, 2.6, 8., stone);
            }
            Event::Land(p, v) => {
                self.landing = 9;
                self.trod = Some((p, v));
                self.squash = (v / 40.).min(0.34);
                let n = (v * 0.7) as usize;
                self.bits.puff(p, 0., n, 2.2 + v * 0.2, 7. + v * 0.3, stone);
                if v > 13. {
                    self.lens.push(Vec2::Y, 4.5);
                }
            }
            Event::Bump(p) => {
                // 부딪힌 벽이나 천장을 따라 양쪽으로 퍼진다.
                let d = p - self.mid;
                let along = if d.x.abs() > 8. { Vec2::Y } else { Vec2::X };
                for side in [-1., 1.] {
                    self.jet(
                        p,
                        along * side - d * 0.02,
                        0.35,
                        4,
                        4.,
                        8.,
                        stone,
                        Look::Dust,
                        18.,
                    );
                }
                self.push(p, 3.);
            }
            Event::Hit(p, hard) => {
                let cut = self.cut;
                let slam = hard && self.slams;
                // 키 큰 적을 내려쳐도 힘은 바닥에서 갈라진다. 별이 얼굴이나 투구를 지나지 않는다.
                let low = self.mid.y + BODY.y * 0.5 - 20.;
                let p = if slam { vec2(p.x, p.y.max(low)) } else { p };
                self.impact = Some(Star {
                    at: p,
                    turn: if slam {
                        vec2(cut.x, 0.).to_angle()
                    } else {
                        cut.to_angle()
                    },
                    n: if slam {
                        11
                    } else if hard {
                        9
                    } else {
                        6
                    },
                    slam,
                });
                if slam {
                    // 내려친 힘이 바닥에 부딪혀 양옆으로 길게 갈라진다.
                    // 몸 쪽은 바닥에 붙어 얼굴 밑으로 지나간다.
                    let ahead = vec2(cut.x.signum(), -0.2);
                    self.jet(p, ahead, 0.3, 13, 19., 17., HOT, Look::Spark, 17.);
                    let under = vec2(-ahead.x, 0.12);
                    self.jet(p, under, 0.1, 7, 16., 15., HOT, Look::Spark, 12.);
                    self.jet(p, -Vec2::Y, 0.7, 5, 11., 12., HOT, Look::Spark, 14.);
                } else {
                    let (n, v) = if hard { (15, 15.) } else { (8, 10.) };
                    self.jet(p, cut, 0.55, n, v, 13., HOT, Look::Spark, 16.);
                    self.jet(p, -cut, 0.9, n / 3, v * 0.5, 9., HOT, Look::Spark, 11.);
                }
                self.ring(p, if hard { 74. } else { 38. }, PALE, 12.);
                self.push(p, if hard { 9. } else { 5. });
            }
            Event::Feat(p, trick, clean) => self.trick(p, trick, clean),
            Event::Clang(p) => {
                // 검과 갑옷이 부딪힌 자리에서 위로 솟는다. 얼굴 앞을 지나지 않는다.
                let side = (p.x - self.mid.x).signum();
                let at = p + (p - self.mid) * 0.7;
                self.impact = Some(Star {
                    at,
                    turn: -PI * 0.5 + side * 0.5,
                    n: 5,
                    slam: false,
                });
                self.jet(
                    at,
                    vec2(side * 0.15, -1.),
                    0.6,
                    12,
                    12.,
                    13.,
                    PALE,
                    Look::Spark,
                    14.,
                );
                self.push(self.mid * 2. - p, 5.);
            }
            Event::Grab(p) => {
                self.grabbing = 12;
                self.ring(p, 44., PALE, 12.);
                self.squash = 0.14;
            }
            Event::Throw(p) => {
                self.push(p + vec2(self.facing, 0.), 3.);
            }
            Event::Hurt(p) => {
                self.recoil = 12;
                self.wound = Some(p);
            }
            Event::Slam(p) => {
                for side in [-1., 1.] {
                    self.jet(
                        p - vec2(0., 8.),
                        vec2(side, -0.45),
                        0.4,
                        8,
                        12.,
                        13.,
                        HOT,
                        Look::Spark,
                        18.,
                    );
                }
                self.bits.puff(p, 0., 16, 9., 15., stone);
                self.ring(p, 120., HOT, 16.);
                self.lens.push(Vec2::Y, 8.);
                self.jolt(0.35);
            }
            Event::Smash(p) => {
                let blow = self.blow(p);
                self.impact = Some(Star {
                    at: p,
                    turn: blow.to_angle(),
                    n: 9,
                    slam: false,
                });
                self.jet(p, blow, 0.6, 14, 17., 15., HOT, Look::Spark, 18.);
                self.jet(p, -blow, 0.8, 5, 8., 11., HOT, Look::Spark, 13.);
                self.ring(p, 90., PALE, 14.);
                self.push(p, 9.);
            }
            Event::Burst(p, big) => {
                let n = if big { 3 } else { 1 };
                let wood = color_u8!(226, 190, 146, 255);
                // 날아온 적은 온 쪽으로 튀어 나오고, 먼지는 부딪힌 면을 따라 퍼진다.
                let flung = self.flung.iter().any(|f| (f.0 - p).length() < 70.);
                let blow = self.blow(p);
                let (out, wide) = if flung {
                    (-blow - Vec2::Y * 0.5, 1.)
                } else {
                    (blow - Vec2::Y * 0.35, 0.9)
                };
                self.jet(p, out, wide, 6 * n, 12., 11., wood, Look::Chunk, 46.);
                self.jet(p, out, wide, 6 * n, 10., 9., BRASS, Look::Chunk, 50.);
                self.spray(p, 4 * n, 7., 9., wood, Look::Chunk, 46.);
                if flung {
                    // 먼지는 부딪힌 면을 알아야 깔 수 있다. 지도를 보는 `tick`에서 낸다.
                    self.crushed.push((p, blow, 4 * n));
                } else {
                    let near =
                        |f: &&Vec2| (f.x - p.x).abs() < 40. && (0. ..90.).contains(&(f.y - p.y));
                    let foot = self.stood.iter().find(near).copied();
                    if let Some(foot) = foot {
                        // 쓰러지는 몸이 보이게 먼지는 발밑에만 깔린다.
                        self.bits.puff(foot, 0., 8 * n, 5., 11., stone);
                    } else {
                        self.spray(p, 5, 5., 13., stone, Look::Dust, 22.);
                    }
                }
                self.ring(p, 80. * n as f32, PALE, 18.);
                self.push(p, 3.);
                self.jolt(if big { 0.7 } else { 0.2 });
            }
            Event::Brick(p) => {
                self.spray(p, 6, 6., 13., brick, Look::Chunk, 44.);
                self.spray(p, 2, 3., 22., brick, Look::Dust, 26.);
                self.lens.rumble(0.07);
            }
            Event::Crack(p) => {
                // 큰 덩어리로 갈라져 넘어간 다음에 부서진다. 처음에는 부스러기만 튄다.
                self.broken.push(Cell::at(p));
                self.spray(p, 3, 4., 6., PALE, Look::Chunk, 34.);
                self.spray(p, 1, 1.6, 15., stone, Look::Dust, 20.);
                self.jolt(0.16);
            }
            Event::Crash(p, k) => {
                for x in [-150., -75., 0., 75., 150.] {
                    let q = p + vec2(x, 0.);
                    self.spray(q, (9. * k) as usize, 8., 15., stone, Look::Chunk, 50.);
                    self.spray(q, (9. * k) as usize, 7., 30., stone, Look::Dust, 44.);
                }
                // 층마다는 작게, 마지막 한 번은 크게 떤다. 멀리서 무너지면 약하게만 전해진다.
                let near = (1. - ((p - self.mid).length() - 300.) / 800.).clamp(0.25, 1.);
                self.lens.rumble(if k < 1. { k * 0.6 } else { k } * near);
            }
            Event::Bell(p) => {
                self.struck = Some(p);
                self.jolt(0.3);
            }
            // 흩어졌던 실이 모여 몸이 된다. 조작은 첫 틱부터 된다.
            // 쓰러져 어두워진 세상이 다시 밝아지며 깨어난다.
            Event::Wake(_) => (self.wake, self.dusk) = (WAKE, 1.),
            Event::Win => self.cheer = 300,
            Event::Ready => self.ready = 0,
            Event::Shoot | Event::Slash | Event::Tell(_) | Event::Glint(_) | Event::Dread(_) => {}
        }
    }
}
