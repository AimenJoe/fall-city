//! 겨눈 자리의 표시와 손에 든 바늘, 줄.
use super::*;
impl Show {
    /// 갈고리를 누르는 동안 무엇이 걸리는지 보인다. 모양이 저마다 다르다.
    pub fn sight(&self, s: &Stage, alpha: f32, (left, size): (Vec2, Vec2)) {
        self.refilled(s, alpha);
        if !s.sighted() {
            self.linger(s, alpha);
            return;
        }
        let aim = s.aim();
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 26.);
        // 길과 자리는 몸이 그려지는 곳에서 다시 잰다. 그러지 않으면 느려진 동안 틱마다 끊겨 뛴다.
        let near = s.aim_at(from);
        let same = std::mem::discriminant(&near.mark) == std::mem::discriminant(&aim.mark);
        let way = if same { near } else { aim };
        let to = match aim.mark {
            Mark::Crab(i) | Mark::Guard(i) => self.drawn(s, i, alpha),
            // 벽의 고리는 화면 끝에서 잘리지 않게 조금 안에 둔다.
            _ => {
                let edge = Vec2::splat(18.).min(size * 0.5);
                let shown = way.at.clamp(left + edge, left + size - edge);
                if (shown - way.at).length() < edge.x {
                    shown
                } else {
                    way.at
                }
            }
        };
        let d = to - from;
        let far = d.length().max(1.);
        let n = d / far;
        // A short gold notch shows manual aim when assistance bends the dotted line.
        let (intent, _) = s.heading();
        if intent.dot(way.shot.v.normalize_or(n)) < 0.99 {
            let u = vec2(-intent.y, intent.x);
            let tip = from + intent * 49.;
            for side in [-1., 1.] {
                let end = tip - intent * 8. + u * side * 5.;
                draw_line(tip.x, tip.y, end.x, end.y, 5., INK);
                draw_line(tip.x, tip.y, end.x, end.y, 2., BRASS);
            }
        }
        // 갈고리가 실제로 날아갈 휜 길을 점으로 긋는다.
        let mut next = 44. + (self.time % 24) as f32;
        // 줄처럼 점도 내밀 손의 높이에서 시작한다.
        let rise = if s.hanging() {
            Vec2::ZERO
        } else {
            let hand = vec2(0., BODY.y - 26.) + cel::REACH * vec2(s.hero.face, 1.);
            lift(s, &way, hand)
        };
        let (mut gone, mut last) = (0., way.shot.at(0.) + rise);
        let steps = (way.time * 8.).ceil();
        for i in 1..=steps as u32 {
            let k = i as f32 / steps;
            // 적이 틱 사이를 움직인 만큼도 길에 나눠 얹는다.
            let p = way.shot.at(way.time * k)
                + (to - way.shot.at(way.time)) * k * k
                + rise * ebb(&way, way.time * k);
            gone += (p - last).length();
            last = p;
            if gone >= next && (to - p).length() > 16. {
                // 흰 구름과 어두운 밤 어디서나 보이게 어두운 테를 두른다.
                draw_circle(p.x, p.y, 3.8, fade(INK, 0.88));
                draw_circle(p.x, p.y, 2., PALE);
                next += 24.;
            }
        }
        if let Mark::Crab(_) | Mark::Guard(_) = aim.mark {
            // 끌려오는 쪽을 화살표로: 작은 적은 나에게, 큰 적은 내가 간다.
            if s.hero.holding.is_none() {
                let k = if matches!(aim.mark, Mark::Crab(_)) {
                    -1.
                } else {
                    1.
                };
                let c = from + n * (far * 0.5 + self.beat() * 10. * k);
                let side = vec2(-n.y, n.x) * 9.;
                rimmed(c + n * 8. * k, c - n * 5. * k + side, HOT, 1.);
                rimmed(c + n * 8. * k, c - n * 5. * k - side, HOT, 1.);
            }
        }
        // 누른 순간과 새로 겨눈 자리에서 표시가 짧게 조여든다.
        let wide = self.focus.wide(alpha) + self.nip(alpha);
        self.sign(s, aim.mark, to, wide, 1.);
        let open = s.focus.shown();
        if open > 0. {
            let r = match aim.mark {
                Mark::Wall | Mark::Empty => 31.,
                Mark::Crack => 46.,
                Mark::Crab(i) | Mark::Guard(i) => s.foes[i].size().max_element() * 0.72 + 24.,
                Mark::Bell(_) => 60.,
            };
            // 화면 밖을 겨눠도 고리는 보이는 데에 남는다.
            // 위쪽에는 안내 글과 버튼이 있어 그 밑에 둔다.
            let edge = Vec2::splat(r + 8.).min(size * 0.5);
            let top = vec2(0., self.sign - 1.).min(size * 0.5 - edge);
            let mut at = to.clamp(left + edge + top, left + size - edge);
            if aim.mark == Mark::Empty {
                // 걸린 자리의 고리는 표시에서 떼지 않고, 빈 곳의 고리만 버튼을 비켜 내려온다.
                let ui = left - vec2(0., (540. - size.y) * 0.5);
                at = ui + crate::interface::below_corner(at - ui, r + 6., size.x);
            }
            dial::draw(at, r, s.focus.share(alpha), open);
        }
    }
    /// 적이 그려지는 자리의 한가운데. 막 맞은 적은 규칙의 자리를 둔 채 그림만 밀린다.
    pub(super) fn drawn(&self, s: &Stage, i: usize, alpha: f32) -> Vec2 {
        let f = &s.foes[i];
        let shoved = match f.kind {
            Kind::Crab if f.wings => None,
            Kind::Crab => self.crabs.get(i).map(|c| c.shoved(alpha)),
            Kind::Guard => self.guards.get(i).map(|g| g.shoved(alpha)),
        };
        mix(f.was, f.at, alpha) + f.size() * 0.5 + shoved.unwrap_or_default()
    }
    /// 땅에 내려서지 않고 이어 걸어 집중이 더 차면, 줄을 쥔 손끝에서 고리가 한 번 차오른다.
    pub(super) fn refilled(&self, s: &Stage, alpha: f32) {
        if let Some((share, open)) = self.refill.now(alpha).filter(|_| !s.focus.aiming()) {
            dial::draw(self.point(s, alpha).0, 19., share, open);
        }
    }
    /// 걸릴 자리의 표시. `a`는 짙기.
    pub(super) fn sign(&self, s: &Stage, mark: Mark, to: Vec2, wide: f32, a: f32) {
        let beat = self.beat();
        let both = |p: Vec2, q: Vec2| rimmed(p, q, HOT, a);
        match mark {
            Mark::Wall => {
                draw_circle_lines(to.x, to.y, 11. + wide, 7., fade(INK, a));
                draw_circle_lines(to.x, to.y, 10. + wide, 3., fade(PALE, a));
                draw_circle(to.x, to.y, 3., fade(PALE, a));
            }
            Mark::Crack => {
                // 뜯어진다: 톱니 고리.
                for i in 0..8 {
                    let t = i as f32 * TAU / 8.;
                    let (u, v) = (Vec2::from_angle(t), Vec2::from_angle(t + TAU / 16.));
                    let (r, k) = (17. + 4. * beat + wide, 27. + 5. * beat + wide);
                    both(to + u * r, to + v * k);
                    both(to + v * k, to + Vec2::from_angle(t + TAU / 8.) * r);
                }
            }
            Mark::Crab(i) | Mark::Guard(i) => {
                let half = s.foes[i].size() * 0.5 + Vec2::splat(11. + 4. * beat + wide);
                for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    let c = to + half * vec2(x, y);
                    both(c, c - vec2(x * 15., 0.));
                    both(c, c - vec2(0., y * 15.));
                }
            }
            Mark::Bell(i) => {
                // 종틀에 건 종은 규칙의 자리보다 높이 걸린다. 표시는 보이는 종을 두른다.
                let c = Self::peg(s, &s.bells[i]).0 + vec2(0., kit::BODY);
                draw_circle_lines(c.x, c.y, 40. + 5. * beat + wide, 4., fade(HOT, a));
            }
            Mark::Empty => {
                // 빈손이 될 길의 끝. 밝은 하늘에서도 보이게 어두운 테를 두른다.
                for (w, c) in [(8., INK), (3.6, PALE)] {
                    for k in [-1., 1.] {
                        let v = vec2(9.5, 9.5 * k) * (1. + wide * 0.06);
                        let (p, q) = (to - v, to + v);
                        draw_line(p.x, p.y, q.x, q.y, w, fade(c, a));
                    }
                }
            }
        }
    }
    /// 메뉴를 열면 틱이 멈춘다. 옅어지던 표시가 그 뒤에 남지 않게 지운다.
    pub fn unsight(&mut self) {
        self.trace.2 = 0;
    }
    /// 떼거나 거둔 뒤 표시가 뚝 끊기지 않고 옅어진다. 길과 화살표는 날아가는 바늘이 이어받는다.
    pub(super) fn linger(&self, s: &Stage, alpha: f32) {
        let (mark, at, left) = self.trace;
        // 걸린 적은 곧바로 끌려오거나 쓰러진다. 그 뒤를 표시가 따라다니지 않는다.
        let foe = |i: usize| s.foes.get(i).is_some_and(Foe::alive);
        let to = match mark {
            Mark::Crab(i) | Mark::Guard(i) => foe(i).then(|| self.drawn(s, i, alpha)),
            _ => Some(at),
        };
        let pulled = matches!(s.rope, Rope::Yank { .. });
        if let Some(to) = to.filter(|_| left > 0 && !pulled && s.hero.down == 0) {
            let a = (f32::from(left) - alpha) / f32::from(LINGER);
            self.sign(s, mark, to, 0., a.clamp(0., 1.));
        }
    }
    pub(super) fn beat(&self) -> f32 {
        0.5 + 0.5 * (self.time as f32 * 0.16).sin()
    }
    /// 갈고리를 누른 순간 조준점이 벌어졌다 조여든다. 쏘는 것은 뗄 때라, 눌린 것을 먼저 알린다.
    pub(super) fn nip(&self, alpha: f32) -> f32 {
        let left = 1. - self.answered(alpha);
        13. * left * left
    }
    /// 누른 대답이 지나간 몫. 다 지났으면 1.
    pub(super) fn answered(&self, alpha: f32) -> f32 {
        if self.ready < READY {
            ((f32::from(self.ready) - 1. + alpha) / f32::from(READY)).clamp(0., 1.)
        } else {
            1.
        }
    }
    /// 겨누는 동안 손에 든 고리.
    pub(super) fn held(&self, s: &Stage, alpha: f32) -> Option<ready::Held> {
        let (spot, belt) = cel::lead(s, &self.stance(s, alpha));
        self.aims.held(spot, belt, alpha)
    }
    /// 손과 허리 사이에 늘어진 줄. 몸 뒤에 그린다.
    pub(super) fn coil(&self, h: &ready::Held) {
        let low = mix(h.hand, h.belt, 0.45) + vec2(0., h.sag * 2.);
        let at = |k: f32| mix(mix(h.hand, low, k), mix(low, h.belt, k), k);
        for (w, c) in [(6.5, INK), (3.4, THREAD)] {
            for i in 0..10 {
                let (a, b) = (at(i as f32 / 10.), at((i + 1) as f32 / 10.));
                draw_line(a.x, a.y, b.x, b.y, w, c);
            }
        }
    }
    /// 손에 든 바늘. 몸 앞에 그린다.
    pub(super) fn hook(&self, h: &ready::Held) {
        self.part(
            sheet::NEEDLE,
            h.tip,
            h.turn,
            false,
            Vec2::splat(1.1 * h.size),
            WHITE,
        );
    }
    /// 누른 순간 손끝에서 바늘이 번쩍인다. 던질 것을 든 손에는 두지 않는다.
    pub(super) fn glint(&self, s: &Stage, alpha: f32) {
        let k = self.answered(alpha);
        if k >= 1. || s.hero.holding.is_some() || s.hero.swing.is_some() || s.hero.hurt > 0 {
            return;
        }
        let hand = if matches!(s.rope, Rope::Idle) {
            // 줄이 없으면 앞으로 내밀 손의 자리다.
            let at = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, BODY.y);
            at + cel::REACH * vec2(s.hero.face, 1.)
        } else {
            self.point(s, alpha).0
        };
        let dir = (s.aim_at(s.hero.chest()).at - s.hero.chest()).normalize_or(Vec2::X);
        let at = hand + dir * (10. + 14. * k);
        let long = 21. * (1. - k) * (0.4 + k).min(1.);
        for (u, n) in [(dir, 1.), (dir.perp(), 0.45)] {
            let v = u * long * n;
            draw_line(at.x - v.x, at.y - v.y, at.x + v.x, at.y + v.y, 5., INK);
        }
        for (u, n) in [(dir, 1.), (dir.perp(), 0.45)] {
            let v = u * long * n;
            draw_line(at.x - v.x, at.y - v.y, at.x + v.x, at.y + v.y, 2.4, WHITE);
        }
    }
    /// 줄의 두 끝과 바늘의 각도, 늘어진 길이.
    pub(super) fn point(&self, s: &Stage, alpha: f32) -> (Vec2, Vec2, f32, f32) {
        let mut hand = cel::hand(s, &self.footing, self.lean(alpha));
        if cel::aloft(s, &self.footing) {
            hand = self.ease.carry(hand, alpha);
        }
        let grip = vec2(0., BODY.y) + hand;
        let from = mix(s.hero.was, s.hero.at, alpha) + vec2(BODY.x * 0.5, 0.) + grip;
        let (tip, slack) = match s.rope {
            Rope::Idle => return (from, from, self.needle, 0.),
            Rope::Fly { tip, aim, age } => {
                let tip =
                    tip + lift(s, &aim, from - at_chest(s, alpha)) * ebb(&aim, f32::from(age));
                // 규칙의 바늘은 가슴에서 나간다. 첫 틱에 아직 손보다 뒤에 있으면 손끝에 던진 쪽으로 놓는다.
                let d = aim.shot.v.normalize_or_zero();
                let at = mix(s.hero.was, s.hero.at, alpha);
                let tip = match self.aims.loosed() {
                    // 매달린 채 던지면 바늘은 줄을 쥔 손이 아니라 내밀던 손에서 떠난다.
                    Some(hand) => at + hand + d * 34.,
                    None if (tip - from).dot(d) < 34. => from + d * 34.,
                    None => tip,
                };
                (tip, 0.)
            }
            Rope::Back { tip } => (tip, 0.),
            Rope::Yank { foe, .. } => {
                let f = &s.foes[foe];
                (mix(f.was, f.at, alpha) + f.size() * 0.5, 0.)
            }
            Rope::Stuck { at, len, foe, .. } => {
                let at = foe.map_or(at, |i| {
                    let f = &s.foes[i];
                    mix(f.was, f.at, alpha) + f.size() * 0.5
                });
                // 널빤지는 칸의 위쪽에만 그려져 있다. 바늘은 허공이 아니라 나무에 박힌다.
                let over = Cell::at(at - vec2(0., 1.));
                let cable = foe.is_none().then(|| cable::caught(s, at)).flatten();
                let at = if let Some(at) = cable {
                    at + vec2(0., self.cable.sag(at.x, alpha))
                } else if foe.is_none() && s.map.get(over) == Tile::Plank {
                    vec2(at.x, at.y.min(over.1 as f32 * TILE + 8.))
                } else {
                    at
                };
                // 줄 길이는 손이 아니라 가슴에서 잰 규칙의 값이다.
                let chest = mix(s.hero.was, s.hero.at, alpha) + s.hero.chest() - s.hero.at;
                (at, (len - (at - chest).length()).max(0.))
            }
        };
        // 날아가는 바늘은 제가 가는 쪽을 본다.
        let d = match &s.rope {
            Rope::Fly { aim, age, .. } if *age > 0 => aim.shot.speed(f32::from(*age)),
            _ => tip - from,
        };
        let turn = if d.length() < 8. {
            self.needle
        } else {
            d.y.atan2(d.x)
        };
        (from, tip, turn, slack)
    }
    /// 줄을 따라 기운 만큼. 시간이 느려져도 몸이 끊겨 돌지 않게 틱 사이를 채운다.
    pub(super) fn lean(&self, alpha: f32) -> f32 {
        self.sway_was + (self.sway - self.sway_was) * alpha
    }
    pub(super) fn braces(&self) -> bool {
        cel::wall_cell(&self.footing).is_some()
    }
    pub(super) fn rope(&self, s: &Stage, alpha: f32) {
        if let (Rope::Idle, Some(l)) = (&s.rope, self.line.loose()) {
            // 몸이 줄 앞에 그려져 뿌리가 허공에 뜨지 않는다.
            let at = mix(s.hero.was, s.hero.at, alpha);
            let back = cel::collar(s, &self.stance(s, alpha)).0 + vec2(-9. * s.hero.face, 13.);
            // 매달려 뻗었던 몸이 바닥에 서거나 줄을 놓고 적을 치면 옛 주먹 자리는 허공이다.
            let moved = s.hero.ground || s.hero.feat.is_some();
            let hand = l.root(at, back, moved, alpha);
            let tip = l.tip(hand, alpha);
            let d = tip - hand;
            // 고리가 앞서 끌려오므로 바늘 끝은 늘 손의 반대쪽을 본다.
            let turn = l.turn + ease_turn(d.to_angle() - l.turn);
            self.strand(s, hand, tip, (turn, 0., false), |k, far| {
                l.bow(k, far, alpha)
            });
            return;
        }
        if matches!(s.rope, Rope::Idle) {
            return;
        }
        let (from, tip, turn, slack) = self.point(s, alpha);
        // 몸 앞을 지나는 줄은 주먹을 덮지 않고 그 밑에서 나온다.
        let grip = if cel::crosses(s, &self.footing) {
            7.
        } else {
            0.
        };
        let from = from + (tip - from).clamp_length_max(grip);
        let turn = if self.reeling { self.needle } else { turn };
        let sag = (slack * 0.4).min(60.);
        // 풀려 나간 줄은 갈고리가 지나온 휜 길에 놓인다.
        let arch = match &s.rope {
            Rope::Fly { aim, age, .. } => {
                let (t, up) = (f32::from(*age), lift(s, aim, from - at_chest(s, alpha)).y);
                0.5 * aim.shot.drop * t * t - up * (1. - ebb(aim, t))
            }
            _ => 0.,
        };
        // 앞으로 쏜 줄은 거의 물결치지 않고 곧게 뻗는다.
        let wave = match &s.rope {
            Rope::Fly { aim, .. } if aim.shot.grab > 0. => 0.15,
            _ => 1.,
        };
        // 손이 바늘에 바짝 붙으면 바늘은 돌 속으로 더 깊이 박힌다. 고리가 얼굴 앞에 늘어지지 않는다.
        let deep = match s.rope {
            Rope::Stuck { foe: None, .. } => (30. - (tip - from).length()).clamp(0., 19.),
            _ => 0.,
        };
        // 벽을 짚은 동안에는 박힌 바늘의 고리가 벽 밖에 나와 있고, 줄은 거기서 주먹까지 곧다.
        let wall = matches!(s.rope, Rope::Stuck { .. }) && self.braces();
        let (turn, deep) = if wall {
            (if s.hero.face < 0. { PI } else { 0. }, 15.)
        } else {
            (turn, deep)
        };
        self.strand(s, from, tip, (turn, deep, wall), |k, far| {
            // 짧은 줄은 물결치거나 처질 길이가 없다. 손에 뭉쳐 보이지 않게 곧게 편다.
            let calm = ((far - 14.) / 46.).clamp(0., 1.);
            let bow = self.line.bow(k, far, alpha);
            (
                bow * calm * wave,
                sag * calm * (k * PI).sin() - arch * k * (1. - k),
            )
        });
    }
    /// 손에서 바늘까지 한 가닥. `bow`는 그 자리가 옆과 아래로 벗어난 만큼이다.
    pub(super) fn strand(
        &self,
        s: &Stage,
        from: Vec2,
        tip: Vec2,
        (turn, deep, tied): (f32, f32, bool),
        bow: impl Fn(f32, f32) -> (f32, f32),
    ) {
        // 줄은 바늘 끝이 아니라 그 뒤의 고리에 묶여 있다.
        let ring = tip + Vec2::from_angle(turn).rotate(RING + vec2(deep, 0.));
        let near = if tied {
            1.
        } else {
            (tip - from).length() / RING.length()
        };
        let d = mix(tip, ring, near.min(1.)) - from;
        let (far, across) = (d.length(), d.normalize_or_zero().perp());
        let n = 24;
        let path: Vec<Vec2> = (0..=n)
            .map(|i| {
                let k = i as f32 / n as f32;
                let (side, sag) = bow(k, far);
                let p = from + d * k;
                // 벽에 붙은 자리에서는 물결이 돌 속으로 들어가지 않는다.
                let q = p + across * side;
                let p = if s.map.get(Cell::at(q)).blocks() {
                    p
                } else {
                    q
                };
                // 처진 줄은 바닥 속으로 들어가지 않고 그 위에 눕는다.
                let (top, low) = (Cell::at(p), p.y + sag);
                let floor = (top.1 + 1..=Cell::at(vec2(p.x, low)).1)
                    .find(|y| !s.map.get(top).blocks() && s.map.get(Cell(top.0, *y)).blocks())
                    .map_or(low, |y| y as f32 * TILE - 4.);
                vec2(p.x, low.min(floor.max(p.y)))
            })
            .collect();
        for (w, c) in [(8., INK), (4.4, THREAD)] {
            for (i, l) in path.windows(2).enumerate() {
                draw_line(l[0].x, l[0].y, l[1].x, l[1].y, w, c);
                if i > 0 {
                    // 꺾인 자리가 벌어지지 않는다.
                    draw_circle(l[0].x, l[0].y, w * 0.5, c);
                }
            }
        }
        // 실의 꼬임. 붉은색이 안 보여도 줄이 읽힌다.
        let twists = (far / 22.).clamp(3., 24.);
        let along = |k: f32| {
            let x = k.clamp(0., 1.) * n as f32;
            let i = (x as usize).min(n - 1);
            mix(path[i], path[i + 1], x - i as f32)
        };
        for i in 0..twists as usize {
            let (a, b) = (
                along((i as f32 + 0.35) / twists),
                along((i as f32 + 0.65) / twists),
            );
            draw_line(a.x, a.y, b.x, b.y, 1.8, PALE);
        }
        let mut needle = sheet::NEEDLE;
        let hidden = deep * DENSE / 1.1;
        needle.w -= hidden;
        needle.px -= hidden;
        needle.py += hidden * 0.12;
        self.part(needle, tip, turn, false, Vec2::splat(1.1), WHITE);
    }
}
