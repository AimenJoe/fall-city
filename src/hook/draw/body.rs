//! 주인공의 자세를 고르고 그린다.
use super::*;
// 한 셀의 접지 중 지나간 거리 일부만 상쇄한다. 전부 잠그면 몸통도 계단처럼 움직인다.
fn planted_offset(distance: f32) -> f32 {
    let step = STRIDE / 16.;
    // 각 그림은 32단계 중 두 칸이다. 중심은 첫 칸에서 1/4 보폭 뒤다.
    let phase = distance / step + 0.25;
    let weight = match phase.floor().rem_euclid(8.) as usize {
        0 | 4 => 0.25,
        1..=3 => 0.5,
        _ => 0.,
    };
    (0.5 - phase.rem_euclid(1.)) * step * weight
}

#[test]
fn stance_tracks_the_ground_only_on_contact() {
    let step = STRIDE / 16.;
    for n in 0..16 {
        let x = n as f32 * step;
        let delta = planted_offset(x + step * 0.5) - planted_offset(x);
        if n % 8 >= 5 {
            assert_eq!(delta, 0.);
        } else {
            assert!(delta < 0. && delta >= -step * 0.25);
        }
        assert_eq!(planted_offset(x + step * 0.25), 0.);
    }
}

impl Show {
    /// 16 columns of 128 px cells. Pose interpolation is baked in tools/hero_motion.
    /// 공중에서 다 벤 뒤에 내려앉는 중이다. 맞는 네모가 이미 없으니 벌떡 서지 않고
    /// 웅크려 받는다. 벨 수 있는 동안에는 규칙을 따라 땅에서 베는 그림이 된다.
    pub(super) fn lands_after(&self, s: &Stage, age: u8) -> bool {
        s.hero.ground && age >= s.hero.windup() + T.active
    }
    /// 베는 그림을 그릴 틱. 다 휘두르고 딴 몸짓으로 넘어간 뒤에는 없다.
    pub(super) fn cuts(&self, s: &Stage) -> Option<u8> {
        s.hero.swing.filter(|_| !self.settled && !cel::spent(s))
    }
    /// 첫 타를 다 휘두른 뒤 계속 달린다. 검이 이미 뒤에 있으니 멈춘 채 미끄러지지 않고
    /// 거두는 동안 다리가 먼저 달려 나간다.
    pub(super) fn departs(&self, s: &Stage, age: u8) -> bool {
        let h = &s.hero;
        let level = h.ground && h.swing_dir.y == 0. && h.tier() < 2;
        level && age >= FIRST && h.v.x * h.face > 0.8
    }
    pub fn pose(&self, s: &Stage, alpha: f32) -> usize {
        let h = &s.hero;
        let t = self.time as usize;
        if h.down > 0 {
            212
        } else if let Some(held) = h.holding {
            if self.grabbing > 0 && h.ground {
                160 + (11 - self.grabbing as usize) * 15 / 11
            } else if !h.ground {
                288 + (self.air(s) - 67) * 15 / 22
            } else if h.v.x.abs() > 0.8 {
                256 + self.stride_frame(s, alpha, STRIDE)
            } else {
                let age = s.foes[held].age as usize;
                176 + (age / 2 + age * age / 160) % 16
            }
        } else if h.thrown > 0 {
            // The simulation owns the projectile from the first tick of release.
            200 + (14 - h.thrown as usize) * 8 / 14
        } else if self.tossed > 0 && h.hurt > 40 && h.swing.is_none() {
            // 맞은 손은 줄을 놓친다.
            self.air(s)
        } else if cel::hangs(s, &self.footing)
            // 매달리지 않았으면 줄이 있어도 베는 몸짓이 먼저다.
            || !matches!(s.rope, Rope::Idle)
                && self.footing.cuts(s).is_none()
                && !cel::trails(s, &self.footing)
        {
            96 + t * 32 / 40 % 32
        } else if let Some(age) = self.cuts(s).or(self.footing.coast()) {
            128 + age as usize * 32 / h.duration() as usize
        } else if self.recoil > 0 && h.ground {
            208 + 11_usize.saturating_sub(self.recoil.into()) * 15 / 11
        } else if !h.ground {
            self.air(s)
        } else if striding(h.v.x, self.walk) {
            32 + self.stride_frame(s, alpha, STRIDE)
        } else if self.landing > 0 {
            // Compress into the last jump pose, then extend from the crouch.
            64 + [31, 31, 30, 30, 29, 28, 27, 26][self.landing as usize - 1]
        } else {
            (self.idle * 32 / BREATH) as usize
        }
    }
    /// 솟을 때부터 떨어질 때까지. 67에서 89까지.
    pub(super) fn air(&self, s: &Stage) -> usize {
        let v = s.hero.v.y;
        let k = v.min(0.) / T.jump + v.max(0.) / T.fall;
        64 + (14. + k * 11.).clamp(3., 25.).round() as usize
    }
    pub(super) fn stride_frame(&self, s: &Stage, alpha: f32, cycle: f32) -> usize {
        let distance = self.travel - (1. - alpha) * ground_distance(s, self.walk);
        (distance.rem_euclid(cycle) * 32. / cycle).round() as usize % 32
    }
    pub fn stairs(&self, s: &Stage, alpha: f32, foot: Vec2, phase: f32, depth: f32) {
        let mut pose = self.stance(s, alpha);
        pose.index = 32 + ((phase * 32.) as usize % 32);
        pose.foot = foot;
        pose.pivot = foot;
        pose.tint = Color::new(
            1. - 0.28 * depth,
            1. - 0.21 * depth,
            1. - 0.1 * depth,
            1. - depth.powi(6),
        );
        self.cloth
            .draw(foot, cel::collar(s, &pose).0, alpha, pose.tint);
        self.cel.draw(s, &self.clamp, pose, None);
    }
    pub(super) fn hero(&self, s: &Stage, alpha: f32) {
        let h = &s.hero;
        let at = mix(h.was, h.at, alpha);
        let at = at + vec2(self.heft_was + (self.heft - self.heft_was) * alpha, 0.);
        let foot = at + vec2(BODY.x * 0.5, BODY.y);
        if h.down == 0 {
            self.shadow(s, foot, h.ground, 25.);
        }
        self.slash(s, at + BODY * 0.5, foot, alpha);
        if let Some(b) = &self.blaze {
            b.under();
        }
        let pose = self.stance(s, alpha);
        if h.down > 0 {
            // 큰 적 앞에 누워도 몸이 갈려 보이게, 등이 닿은 뒤부터 뒤가 은은히 밝다.
            let rests = self.fall.as_ref().map_or(0., cel::Fall::rests);
            let at = pose.foot - vec2(0., 20.);
            for i in 1..=18 {
                let r = vec2(4.6, 1.7) * i as f32;
                let light = 0.032 * rests * pose.tint.a;
                draw_ellipse(at.x, at.y, r.x, r.y, 0., fade(PALE, light));
            }
        }
        let neck = cel::collar(s, &pose).0;
        if !self.bare {
            self.cloth.draw(pose.foot, neck, alpha, pose.tint);
        }
        let chest = pose.foot - vec2(0., 46.);
        self.parry.draw(chest, cel::point(s, &pose), h.face, |p| {
            above(s, chest.y, p)
        });
        self.cel.draw(
            s,
            &self.clamp,
            pose,
            self.unarmed.then_some((self.idle, self.forward_jump)),
        );
        self.near(s, foot);
        if self.wake > 0 {
            self.gathers(foot, alpha);
        }
    }
    /// 맞은 표시. 어두운 테를 두른 흰 가시별이 터진다. 붉은빛이 보이지 않는
    /// 눈에도 밝기와 뾰족한 모양으로 읽힌다.
    pub(super) fn scar((at, side, age): (Vec2, f32, u8), alpha: f32) {
        let k = ((f32::from(age) + alpha) / f32::from(SCAR + 1)).clamp(0., 1.);
        let left = 1. - k;
        let r = 14. + 30. * (1. - left * left);
        // 조준 표시의 고리와 헷갈리지 않게, 둥근 고리 대신 조각난 획이 밖으로 튀어 나간다.
        for (w, more, c) in [(7., 1.6, INK), (3.2, 0., PALE)] {
            for i in 0..7 {
                let turn = Vec2::from_angle((i as f32 + 0.5) * TAU / 7. - 0.2);
                let dir = vec2(turn.x * side, turn.y);
                let (a, b) = (at + dir * (r - more), at + dir * (r + 11. * left + more));
                draw_line(a.x, a.y, b.x, b.y, w * left, c);
            }
        }
        // 처음 여섯 틱 동안 크게 벌어졌다가 가늘게 오므라든다.
        let burst = (1. - (k - 0.18).abs() / 0.5).clamp(0., 1.);
        if burst <= 0. {
            return;
        }
        let tip = |i: usize, grow: f32| {
            // 맞은 쪽으로 길고 몸 쪽으로 짧다.
            let long = [27., 17., 22., 13., 15., 21., 18.][i];
            let turn = Vec2::from_angle(i as f32 * TAU / 7. - 0.2);
            at + vec2(turn.x * side, turn.y) * (long * burst + grow)
        };
        let notch = |i: usize, grow: f32| {
            let turn = Vec2::from_angle((i as f32 + 0.5) * TAU / 7. - 0.2);
            at + vec2(turn.x * side, turn.y) * (7. * burst + grow)
        };
        for (grow, c) in [(3.4, INK), (0., WHITE)] {
            for i in 0..7 {
                let (a, b) = (notch((i + 6) % 7, grow * 0.7), notch(i, grow * 0.7));
                draw_triangle(a, tip(i, grow * 1.6), b, c);
                draw_triangle(at, a, b, c);
            }
        }
        draw_circle(at.x, at.y, 4.2 * burst, THREAD);
    }
    /// 쓰러진 동안 몸 뒤의 세상을 덮는 어둠.
    pub fn dusk(&self, area: Rect) {
        if self.dusk > 0. {
            let shade = Color::new(0.01, 0.03, 0.07, 0.55 * self.dusk);
            draw_rectangle(area.x, area.y, area.w, area.h, shade);
        }
    }
    /// 다시 나온 몸이 다 모인 몫.
    pub(super) fn waking(&self, alpha: f32) -> f32 {
        let k = ((WAKE - self.wake) as f32 + alpha) / WAKE as f32;
        k.clamp(0., 1.)
    }
    /// 사방에서 휘어 들어오는 실. 머리부터 발까지 저마다 제자리로 간다.
    pub(super) fn gathers(&self, foot: Vec2, alpha: f32) {
        let k = self.waking(alpha);
        for i in 0..11 {
            let n = i as f32;
            let home = foot + vec2((n * 2.3).sin() * 8., -6. - n * 5.2);
            let far = |k: f32| {
                let turn = Vec2::from_angle(n * 2.4 + (1. - k) * 1.3);
                let p = home + turn * (1. - k) * (44. + (n * 1.7).sin() * 12.);
                vec2(p.x, p.y.min(foot.y - 2.))
            };
            let (a, b) = (far(k), far((k - 0.16).max(0.)));
            // 몸에 닿은 실은 몸이 되어 보이지 않는다.
            let wide = ((1. - k) * 5.).min(1.);
            draw_line(a.x, a.y, b.x, b.y, 5.5 * wide, fade(INK, wide));
            draw_line(a.x, a.y, b.x, b.y, 3. * wide, THREAD);
        }
    }
    /// 시간이 느려지면 몸의 자리는 틱 사이를 이어 가는데 자세만 틱마다 바뀌어 끊겨 보인다.
    /// 새 틱의 자세를 앞 틱에 그린 목과 기울기에서 시작하게 한다.
    pub(super) fn bridge(&mut self, s: &Stage) {
        let spot = |me: &Self, alpha: f32, at: Vec2| {
            let pose = me.joined(s, alpha);
            let (neck, lean) = cel::collar(s, &pose);
            (neck - at, lean * pose.face)
        };
        let h = &s.hero;
        let air = cel::aloft(s, &self.footing);
        self.ease.slip_turn(0.);
        if let Some((neck, lean, was)) = self.worn.filter(|_| self.fall.is_none()) {
            self.ease.slip_turn(lean - spot(self, 0., h.was).1);
            // 막 뛰어오른 몸은 틱 사이에 아직 바닥을 딛고 있다.
            let room = match (was, air) {
                (false, true) => 0.,
                (_, true) => cel::clearance(s),
                _ => 80.,
            };
            let gap = neck - spot(self, 0., h.was).0;
            self.ease.slip_neck(gap, room, was && !air);
        }
        let (neck, lean) = spot(self, 1., h.at);
        self.worn = Some((neck, lean, air));
    }
    /// 칼을 쥐거나 내려놓는다. 쥐는 틱에는 어깨 위로 뽑은 검을 앞으로 내린다.
    pub fn arms(&mut self, armed: bool) {
        if armed && self.unarmed {
            self.wield.raise();
        }
        self.unarmed = !armed;
    }
    /// 앞 몸짓과 앞 틱에 이은 자세.
    pub(super) fn joined(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let mut pose = self.bare(s, alpha);
        pose.pass = self.wield.pass().or(pose.pass);
        let hung = cel::hangs(s, &self.footing) && s.hero.swing.is_none();
        self.ease
            .apply(&mut pose, cel::aloft(s, &self.footing), hung, alpha);
        pose
    }
    /// 지금 몸을 어떤 자세로 어디에 그릴지.
    pub(super) fn stance(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let mut pose = self.joined(s, alpha);
        if let Some(pull) = self.hauling {
            // 빈손 견인 셀. 발밑을 축으로 뒤로 눕고 한 걸음마다 팔을 다시 뻗는다.
            pose.own = Some(100);
            pose.turn = None;
            pose.pass = None;
            pose.pivot = pose.foot;
            pose.swing = crate::opening::strain(pull);
        }
        pose.stretch *= Vec2::ONE + vec2(0.08, -0.12) * self.flinch.press(alpha);
        if self.wake > 0 {
            // 가늘고 길게 나타나 제 몸이 된다.
            let k = self.waking(alpha);
            pose.stretch *= Vec2::ONE + vec2(-0.34, 0.12) * (1. - k);
            pose.tint = fade(WHITE, 0.25 + 0.75 * k);
        }
        if !pose.walk
            && (32..64).contains(&pose.index)
            && pose.pass.is_none()
            && pose.own.is_none()
            && s.hero.ground
            && s.hero.holding.is_none()
            && s.hero.swing.is_none()
            && matches!(s.rope, Rope::Idle)
            && self.wake == 0
        {
            let d = self.travel - (1. - alpha) * ground_distance(s, false);
            let dx = planted_offset(d) * pose.face;
            pose.foot.x += dx;
            pose.pivot.x += dx;
        }
        pose
    }
    /// 앞에 든 무기가 한 장에 등 뒤로 가거나 그 반대로 오지 않게, 사이의 칸을 한두 틱 지난다.
    /// 손에 줄이나 고리를 든 동안에는 손의 자리가 먼저다.
    pub(super) fn crosses(&mut self, s: &Stage, hurt: bool) {
        if s.freeze > 0 {
            return;
        }
        let h = &s.hero;
        let first = self.wield.draws(h.swing == Some(0));
        let bare = self.bare(s, 1.);
        let free = matches!(s.rope, Rope::Idle)
            && !cel::hangs(s, &self.footing)
            && self.tossed == 0
            && (self.recoil == 0 || !h.ground)
            && h.holding.is_none()
            && h.thrown == 0
            && h.down == 0;
        let (goal, cell) = cel::wielded(s, &bare);
        let start = h.swing.filter(|t| *t < 2 && !hurt && h.chain < 2);
        let low_sword = free
            && h.ground
            && !hurt
            && !self.unarmed
            && !self.aims.on()
            && h.swing.is_none()
            && self.parry.cell().is_none()
            && s.weapon == crate::combat::Weapon::Sword;
        let cells = match cell {
            // 낮은 칼에서 출발할 때 C31로 멀리 뻗지 않고 허리 옆에서 뒤로 넘긴다.
            Some(112) if low_sword && self.gather == 4 && self.wield.levels() => cel::LOW_START,
            // 줄을 쥐고 달리다 베면 달리는 다리 그대로 검부터 뒤로 넘긴다.
            None if start.is_some() && h.ground && !matches!(s.rope, Rope::Idle) => cel::PULLS,
            // 달리다 고리를 들면 등 뒤의 검이 허리를 지나 앞으로 온다.
            Some(c @ 106..=112) if self.wield.ran() => &cel::TAKES[c - 106..=c - 106],
            // 위로 벤 채 고리를 던지면 치켜든 무기부터 내린다.
            Some(100..=116)
                if h.ground && !hurt && self.wield.high() && !matches!(s.rope, Rope::Idle) =>
            {
                cel::LETS_DOWN
            }
            // 줄을 쥐고 달리다 서면 한두 걸음을 더 디디며 검을 앞에 세운다.
            Some(100) if self.wield.slung() => &[cel::TRAILED],
            Some(100) if self.aims.on() || !matches!(s.rope, Rope::Idle) => {
                let cycle = if self.wield.ran() { STRIDE } else { HAUL };
                cel::HALTS[usize::from(self.travel.rem_euclid(cycle) > cycle * 0.5)]
            }
            // 어깨 너머까지 후려친 무기는 그대로 등 뒤로 내린다.
            Some(8..=23 | 101..=116)
                if h.ground && self.wield.slung() && self.parry.cell().is_none() =>
            {
                &[247]
            }
            // 앞에 겨누거나 치켜든 검은 달리기 전에 앞의 아래를 지난다.
            Some(8..=23 | 101..=116) if h.ground && self.wield.levels() => cel::LOWERS,
            // 끌려온 적을 치려고 기다리거나 막 붙잡는 몸은 앞의 검을 허리로 지나 당긴다.
            None if s.meet && matches!(s.rope, Rope::Yank { .. }) => cel::HALTS[1],
            Some(cel::TRAILED | 38..=61) if h.ground => cel::HALTS[1],
            // 뒤에 있던 검은 웅크려 멈추는 몸의 허리를 지나 앞으로 온다.
            Some(30 | 31) if h.ground && !hurt && self.wield.high() => &[239],
            Some(30 | 31) if h.ground && !hurt && h.holding.is_none() => cel::STOOPS,
            // 줄에 끌려 뛰던 몸이 앞에 든 검은 달리는 다리 그대로 뒤로 넘긴다.
            Some(101..=116) if !self.wield.behind() => cel::PULLS,
            Some(8..=23) if h.ground && !self.wield.behind() => cel::PULLS,
            // 돌아서며 피하기를 마치거나 뒤늦게 피하는 몸도 검을 아래로 넘긴다.
            Some(71..=77) => &[248, 255, 260, 291],
            Some(172..=174) => &[185, 174],
            // 공중에서 피하다 겨누는 검은 앞의 아래를 지난다.
            Some(246) if self.wield.behind() => &[289, 288],
            // 치켜든 무기를 든 채 서는 몸은 머리 위를 지나 앞으로 내린다.
            Some(0..=7 | 117..=140 | 183..=186)
                if free && (self.wield.high() || self.wield.slung()) =>
            {
                &[240, 241, 243]
            }
            _ if !free || self.parry.cell().is_some() => &[],
            // 어깨 너머에 있던 검은 등 뒤로 내려온다. 앞을 돌아오지 않는다.
            Some(24..=29 | 187..=191 | 232..=233) if self.wield.slung() => cel::SLINGS,
            // 앞 위로 치켜든 검은 앞으로 내린다.
            Some(24..=29 | 187..=191 | 232..=233) if self.wield.high() => &[29, 191],
            // 고리를 들었거나 줄을 놓고 내려오는 손은 제자리를 지킨다.
            Some(32..=37) if self.wield.turning() => &[214, 215, 217],
            Some(187 | 188)
                if !self.wield.turning()
                    && (self.aims.on() || cel::letting_go(&self.footing).is_some()) =>
            {
                &[]
            }
            Some(c) if self.cuts(s).is_none() => cel::between(c),
            None if h.aloft() && h.flurry > 0 => {
                cel::joins(h.flurry * u8::from(h.swing.is_some_and(|t| t < 2)))
            }
            // 치켜든 검으로 위를 베면 앞으로 내렸다가 올린다.
            None if start.is_some() && h.ground && h.swing_dir.y < 0. && self.wield.high() => {
                &[240, 243]
            }
            None if start.is_some() && !h.ground && self.wield.high() => &[234],
            // 앞에 치켜든 검은 머리 위로 넘겨 당긴다.
            None if start.is_some() && h.ground && self.wield.high() => &[241, 242],
            None if first && (h.chain < 2 || self.linked == 0) => cel::draws(h.ground),
            None if start.is_some() && !h.ground => cel::draws(false),
            _ => &[],
        };
        self.wield.cross(goal, cells);
    }
    /// 피하는 동안의 칸.
    pub(super) fn slides(&self, s: &Stage) -> Option<usize> {
        let ((age, left), h) = (self.dash, &s.hero);
        let cell = match (self.retreat, h.ground) {
            // 일어서는 동안에는 새로 달리거나 겨누는 몸짓이 먼저다.
            (true, _) if left == 0 && age > 0 => {
                let still = h.ground && h.v.x * h.face < 0.8 && !self.aims.on();
                cel::RISES
                    .get(usize::from(self.rest))
                    .copied()
                    .filter(|_| still)
            }
            (true, true) if (1..=2).contains(&age) => Some(self.draws[usize::from(age) - 1]),
            (true, ground) => cel::retreat(ground, age, left),
            (false, true) if (1..=2).contains(&age) && (left > 2 || age == 1) => {
                Some(self.draws[usize::from(age) - 1])
            }
            (false, ground) => cel::dodge(ground, age, left),
        };
        cell.filter(|_| h.hurt <= 40 && matches!(s.rope, Rope::Idle))
    }
    /// 앞 몸짓과 잇기 전의 자세.
    pub(super) fn bare(&self, s: &Stage, alpha: f32) -> cel::Pose {
        let h = &s.hero;
        let at = mix(h.was, h.at, alpha);
        let back = mix(vec2(self.heft_was, 0.), vec2(self.heft, 0.), alpha);
        let mut foot = at + back + vec2(BODY.x * 0.5 + self.flinch.buzz(), BODY.y);
        if h.ground && matches!(s.rope, Rope::Idle) {
            // 휜 널빤지를 딛고 함께 내려간다.
            foot.y += self.props.sag(foot, alpha).max(0.);
        }
        let index = self.pose(s, alpha);
        if !h.ground && matches!(index, 64..=95 | 128..=159) {
            foot += self.footing.settle();
        }
        if h.rolls() {
            // 머리가 바닥에 묻히지 않게 조금 떠서 돈다.
            foot.y -= 10.;
        }
        let tint = if self.flinch.press(0.) >= 1. {
            // 맞은 순간의 몸짓은 옅어지지 않고 또렷이 보인다.
            color_u8!(255, 170, 150, 255)
        } else if h.hurt > 0 && h.hurt % 10 < 5 {
            Color::new(1., 0.75, 0.7, 0.6)
        } else {
            WHITE
        };
        let scale = 1. / 1.2;
        // Rotate around the gripping hand. Rope and sprite share the same pivot.
        // Keep soles planted on acceleration, and compress without stopping the stride.
        let free = matches!(index, 0..=95 | 256..=303);
        let pivot = if free {
            foot
        } else {
            foot + vec2(25. * h.face, -47.)
        };
        let load = if free {
            self.squash.clamp(-0.15, 0.32) * 0.36
        } else {
            0.
        };
        let size = vec2(1. + load * 0.45, 1. - load) * scale;

        let swing = if free {
            let drive = h.v.x * 0.018;
            ((drive - self.lean) * 0.55 + self.lean * 0.24).clamp(-0.13, 0.13)
        } else {
            0.
        };
        // 보는 쪽과 반대로 끌려가거나, 달리기보다 빠르게 앞으로 끌려가는 동안에는 뛰지 않고 버틴다.
        let runs = h.v.x * h.face > 0.8 && self.drag == 0;
        let stride = runs.then(|| self.stride_frame(s, alpha, HAUL));
        // 던진 두 틱 동안은 무기가 돌아오는 칸을 지난다.
        let passing = self.wield.cell();
        let stride = stride.or(passing.filter(|c| *c < 117).map(|c| (c - 101) * 2));
        let (foot, pivot, swing) = if (96..128).contains(&index) {
            // 매달린 몸은 가운데를 축으로 줄을 따라 기운다. 디딘 발은 돌리지 않는다.
            let foot = foot + cel::sink(s, &self.footing);
            (foot, foot + cel::CORE, self.lean(alpha))
        } else if (64..96).contains(&index) && !h.ground {
            // 크게 기운 채 줄을 놓으면 몇 틱에 걸쳐 바로 선다.
            (foot, foot + cel::CORE, swing + self.lean(alpha))
        } else {
            (foot, pivot, swing)
        };
        let fall = self.fall.as_ref();
        let skid = match index {
            32..=63 if cel::skid(s).is_some() => cel::skid(s),
            // 멈춰 서는 한두 틱에 벌떡 섰다가 다시 달리지 않는다.
            0..=31 if self.skid > 0 => Some(174),
            0..=95 if self.falls.is_some() => self.falls,
            0..=63 if self.halt > 0 => cel::halt(self.halt),
            32..=63 if self.gather > 0 => {
                Some([115, 114, 113, 112, 31, 239][self.gather as usize - 1])
            }
            // 다 벤 몸이 뒤로 밀리며 내려앉으면 뛰지 않고 웅크린 채 미끄러진다.
            32..=63 if h.swing.is_some() && h.v.x * h.face < -0.8 => Some(31),
            _ => None,
        };
        let soar = self.soar.filter(|_| (64..96).contains(&index));
        let dodge = self.slides(s).filter(|_| index < 96);
        let ready = (index < 96)
            .then(|| self.aims.cell(s, self.legs.frame, stride))
            .flatten()
            .map(|c| passing.filter(|p| matches!(p, 214..=219)).unwrap_or(c));
        let blow = self.blow.cell(self.tossed, self.righting, index);
        let foot = match blow {
            Some(_) if h.ground => foot + vec2(0., self.blow.sink()),
            _ => foot,
        };
        let own = fall
            .map(cel::Fall::cell)
            .or(blow)
            .or(dodge)
            // 꿰뚫고 돌아서는 몸은 미끄러지며 선 뒤에 고리를 든다.
            .or(ready.filter(|_| !cel::spent(s) || skid.is_none()))
            .or(skid)
            .or(cel::hurl(s, index))
            .or(soar.map(|f| self.wield.arm(f.cell(), false)))
            .or(cel::letting_go(&self.footing).filter(|_| (64..96).contains(&index)))
            // 앞에 든 검은 뛰어오르는 팔과 함께 넘기지 않고 아래로 내린다.
            .or((64..96)
                .contains(&index)
                .then(|| self.wield.leap(cel::painted_cell(index, 0))));
        let swing = if skid.or(dodge).is_some() { 0. } else { swing };
        let swing = soar.map_or(swing, |f| swing + f.tilt * h.face);
        // 누운 몸은 잠깐 남았다가 실이 풀리듯 옅어진다.
        let (foot, pivot, swing, tint) = fall.map_or((foot, pivot, swing, tint), |f| {
            // 달리던 기울기는 두고, 등이 땅에 묻히지 않게 놓는다.
            let foot = mix(f.was, f.at, alpha) + vec2(BODY.x * 0.5, BODY.y - f.bed());
            (foot, foot, 0., fade(WHITE, (h.down as f32 / FADE).min(1.)))
        });
        let hold = cel::hold(s, &self.footing);
        // 달리다 던지고 선 몸은 고리가 걸릴 때까지 검을 뒤에 둔다. 끌려가거나 적을 붙잡는 몸도
        // 검을 뒤에 둔다.
        let waits = self.trails && stride.is_none() && h.ground && hold == cel::Hold::Tow;
        let (pivot, swing) = match cel::trick_cell(s) {
            Some(_) => (foot + cel::CORE, cel::trick_turn(s)),
            None => (pivot, swing),
        };
        let backstep = if self.unarmed
            || s.weapon != crate::combat::Weapon::Sword
            || !h.ground
            || h.holding.is_some()
            || h.swing.is_some()
            || h.hurt > 40
            || !matches!(s.rope, Rope::Idle)
            || self.aims.on()
            || self.hauling.is_some()
            || fall.is_some()
            || blow.is_some()
            || self.footing.coast().is_some()
        {
            None
        } else if self.ground_back && self.retreat && dodge.is_some() {
            cel::backstep(self.dash, self.rest)
        } else if index < 32 && own.is_none() && !waits && self.dash.1 == 0 && h.v.x.abs() <= 0.8 {
            Some(0)
        } else {
            None
        };
        // 서 있을 때만 기존 호흡 주기를 이어 간다. 디딘 발과 목도리, 검도 같은 변환이다.
        let breath = if backstep == Some(0) && dodge.is_none() {
            1. + ((self.idle as f32 + alpha) * std::f32::consts::TAU / BREATH as f32).sin() * 0.006
        } else {
            self.aims.breath(h.ground, alpha)
        };
        cel::Pose {
            backstep,
            walk: self.walk,
            index,
            legs: self.legs.frame,
            turn: None,
            pass: self.parry.cell(),
            hold,
            held: cel::held_cell(&self.footing)
                .map(|c| self.wield.arm(c, hold == cel::Hold::Hang))
                .or(cel::drag_cell(self.drag).filter(|_| hold == cel::Hold::Tow))
                .or(self.aims.hung().or(passing).filter(|c| match c {
                    101..=116 => false,
                    214..=217 => hold == cel::Hold::Reach,
                    _ => cel::hangs(s, &self.footing),
                }))
                .or(cel::on_toes(&self.footing)),
            stride,
            face: match cel::feat(s) {
                Some(f) if f.dir.x.abs() > 0.2 && !cel::spent(s) => f.dir.x.signum(),
                _ => fall.map_or(h.face, |f| f.face),
            },
            own: own.or(waits.then_some(cel::TRAILED)),
            coast: self.footing.coast(),
            rewind: h.swing.and_then(|t| cel::rewind(h.chain, t, self.linked)),
            foot,
            pivot,
            size,
            lift: if h.ground {
                cel::lift(self.grabbing)
            } else {
                7
            },
            clasp: self.clasp,
            grip: h
                .holding
                .and_then(|i| self.crabs.get(i))
                .map_or((0., false, Vec2::splat(0.75)), crab::Crab::held),
            stretch: vec2(1., breath),
            swing,
            tint,
        }
    }
}
