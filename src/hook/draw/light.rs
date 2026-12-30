//! 베는 자리에 남는 빛.
use super::*;
/// 몸 가운데를 도는 휜 빛. 각도는 앞이 0이고 화면에서 시계 방향으로 는다.
#[derive(Clone, Copy)]
pub(super) struct Crescent {
    pub(super) mid: Vec2,
    pub(super) face: f32,
    pub(super) r: Vec2,
    pub(super) from: f32,
    pub(super) to: f32,
    /// 가장 두꺼운 자리(0~1).
    pub(super) peak: f32,
    pub(super) light: f32,
    pub(super) rush: bool,
}
impl Crescent {
    /// `stage`가 있으면 바닥에서 잘린다.
    pub(super) fn draw(&self, dim: f32, stage: Option<&Stage>) {
        let light = self.light * dim;
        let turn = |u: f32| {
            let v = Vec2::from_angle(self.from + (self.to - self.from) * u);
            vec2(v.x * self.face, v.y)
        };
        let n = 36;
        // 다 벤 뒤 짧아진 빛은 함께 가늘어진다. 허공에 둥근 점이 남지 않는다.
        let long = (self.to - self.from).abs() * self.r.max_element();
        for i in 0..n {
            let (u, v) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let x = if u < self.peak {
                u / self.peak * 0.5
            } else {
                0.5 + (u - self.peak) / (1. - self.peak).max(0.01) * 0.5
            };
            // 꼬리는 길게 가늘어지고 머리는 도톰하다.
            let taper = if u < self.peak { 0.95 } else { 0.5 };
            let thick = (x * (1. - x) * 4.).max(0.).powf(taper) * light;
            if thick <= 0. {
                continue;
            }
            let (a, b) = (turn(u), turn(v));
            // 납작한 빛은 두께도 함께 얇다.
            let w = if self.rush { 29. } else { 19. } * (0.4 + 0.6 * self.r.y / self.r.x).min(1.);
            let w = w.min(long * 0.2) * thick;
            let c = if self.rush { HOT } else { PALE };
            let at = |a: Vec2, w: f32| {
                let p = self.mid + a * (self.r - Vec2::splat(w));
                stage.map_or(p, |s| above(s, self.mid.y, p))
            };
            let (p0, p1) = (at(a, 0.), at(b, 0.));
            let (q0, q1) = (at(a, w), at(b, w));
            let (inner, next) = (at(a, w * 1.6), at(b, w * 1.6));
            draw_triangle(q0, q1, inner, fade(THREAD, light * 0.62));
            draw_triangle(inner, q1, next, fade(THREAD, light * 0.62));
            draw_triangle(p0, p1, q0, fade(c, light * 0.95));
            draw_triangle(q0, p1, q1, fade(c, light * 0.95));
            // 바닥에서 잘린 자리에는 흰 테가 없다.
            let whole = |a: Vec2, p: Vec2| p.y >= self.mid.y + a.y * self.r.y;
            if whole(a, p0) && whole(b, p1) {
                let wide = (long * 0.08).min(3.);
                draw_line(p0.x, p0.y, p1.x, p1.y, wide, fade(WHITE, light));
            }
        }
    }
}
/// 땅에서 앞을 베는 세 타와 띄운 적을 공중에서 베는 앞의 두 타의 빛. 그림을 구울 때 잰 검끝의 길을 그대로 따라간다.
#[derive(Clone, Copy)]
pub(super) struct Trail {
    /// 1~3은 땅의 세 타, 4와 5는 공중의 두 타.
    pub(super) chain: u8,
    pub(super) face: f32,
    /// 첫 판정 틱부터 잰 머리와 꼬리의 틱.
    pub(super) head: f32,
    pub(super) tail: f32,
    pub(super) light: f32,
    pub(super) rush: bool,
    /// 검끝의 길을 도는 가운데로 당기는 비율. 망치는 머리가 검끝보다 안쪽에 있다.
    pub(super) reach: f32,
    /// 올려 벤 빛의 배를 맞는 네모의 끝까지 앞으로 더 내미는 비율.
    pub(super) belly: f32,
    /// 그림자의 검이 남기는 빛.
    pub(super) dusk: bool,
}
impl Trail {
    pub(super) fn of(s: &Stage) -> Option<Self> {
        let h = &s.hero;
        let live = h.swing?.checked_sub(h.windup())? as f32;
        let chain = match (!h.aloft(), h.flurry) {
            (true, _) if h.swing_dir.y == 0. => h.tier().min(3),
            (false, n @ 1..=2) if !s.hanging() => 3 + n,
            _ => return None,
        };
        // 첫 타는 검이 등 뒤로 가면 앞쪽의 빛부터 바로 지운다.
        let last = T.active + if matches!(chain, 1 | 4) { 1 } else { 4 };
        let k = (live / last as f32).min(1.);
        // 머리는 그 틱에 그린 검끝이다. 꼬리는 칼을 당긴 자리에서 뒤따라온다.
        let (back, end) = match chain {
            1 => (-1., 5.),
            2 | 4 | 5 => (-1.6, 5.),
            _ => (-1.6, 1.),
        };
        Some(Self {
            chain,
            face: h.face,
            head: live.min(end),
            tail: back
                + (end - back)
                    * match chain {
                        1 | 4 => k.powf(1.5),
                        2 => k * k,
                        // 올려 벤 빛은 몸 앞에서 머리 위까지 이어진 채 잠깐 머문다.
                        5 => k * k * k,
                        _ => k * (2. - k),
                    },
            light: 1. - if chain == 5 { k * k * k } else { k * k },
            rush: chain == 3 || h.v.length() > T.rush,
            // 옆으로 도는 첫 타는 빛의 끝이 머리 앞으로 칼날처럼 삐져나오지 않게 더 당긴다.
            reach: match (s.weapon, chain) {
                (crate::combat::Weapon::Hammer, 1 | 4) => 0.78,
                (crate::combat::Weapon::Hammer, _) => 0.94,
                // 공중의 빛은 칼끝보다 조금 멀리 뻗는다. 맞는 네모가 땅에서보다 넓다.
                (_, 4) => 1.18,
                // 긴 창은 빛의 머리도 더 멀리 있다.
                (crate::combat::Weapon::Spear, 5) => 1.5,
                (_, 5) => 1.15,
                _ => 1.,
            },
            belly: match (s.weapon, chain) {
                (crate::combat::Weapon::Hammer, 5) => 0.2,
                (crate::combat::Weapon::Sword, 5) => 0.2,
                (crate::combat::Weapon::Spear, 5) => 0.35,
                _ => 0.,
            },
            dusk: false,
        })
    }
    /// 몸통을 감고 도는 납작한 베기인가.
    pub(super) fn wraps(&self) -> bool {
        matches!(self.chain, 1 | 4)
    }
    /// 빛이 도는 가운데.
    pub(super) fn hub(&self) -> Vec2 {
        match self.chain {
            1 => vec2(34. * self.face, -38.),
            4 => vec2(12. * self.face, -36.),
            5 => vec2(4. * self.face, -52.),
            _ => vec2(20. * self.face, -48.),
        }
    }
    /// 발에서 잰 자리와, 화면 안쪽으로 들어간 깊이.
    pub(super) fn at(&self, t: f32) -> (Vec2, f32) {
        let path = &super::super::cel_map::SWEEP[usize::from(self.chain) - 1];
        let i = ((t + 2.) * 8.).clamp(0., path.len() as f32 - 1.);
        let (a, b) = (path[i as usize], path[i.ceil() as usize]);
        let [x, y, z] = std::array::from_fn(|n| a[n] + (b[n] - a[n]) * i.fract());
        // 공중의 첫 타는 비스듬히 내려다본 고리라, 몸 앞을 지나는 쪽이 더 처진다.
        let y = if self.chain == 4 { y - z * 0.5 } else { y };
        let hub = self.hub();
        // 빛의 머리는 검끝에 붙고, 맞는 높이에서만 앞으로 나온다.
        let bulge = (1. - ((y + 45.) / 60.).powi(2)).max(0.);
        let reach = vec2(self.reach + self.belly * bulge, self.reach);
        (hub + (vec2(x * self.face, y) - hub) * reach, z)
    }
    /// `near`면 몸보다 앞에 있는 쪽만 그린다. 첫 타만 몸을 한 바퀴 감는다.
    pub(super) fn draw(&self, foot: Vec2, near: bool, stage: Option<&Stage>) {
        const N: usize = 40;
        if self.light <= 0. {
            return;
        }
        // 빛의 두께는 도는 가운데를 향한다. 납작하게 도는 첫 타는 위아래로 붙는다.
        let hub = self.hub();
        let flat = if self.wraps() { 0.3 } else { 1. };
        let along = |i: usize| self.tail + (self.head - self.tail) * i as f32 / N as f32;
        // 검이 멈춘 뒤에는 남은 길이 짧아지는 만큼 빛도 가늘어진다.
        let long: f32 = (1..=N)
            .map(|i| self.at(along(i)).0.distance(self.at(along(i - 1)).0))
            .sum();
        let width: f32 = [8., 14., 18., 18., 28.][usize::from(self.chain) - 1];
        let width = width.min(long * 0.2);
        let color = match (self.dusk, self.rush) {
            (true, _) => DUSK,
            (_, true) => HOT,
            _ => PALE,
        };
        let light = self.light;
        // 한 자리의 바깥 선, 빛, 붉은 꼬리. 두께는 휜 안쪽으로 붙는다.
        let section = |i: usize| {
            let u = i as f32 / N as f32;
            let (p, z) = self.at(along(i));
            let inward = ((hub - p) * vec2(flat, 1.)).normalize_or_zero();
            let x = if u < 0.7 {
                u / 0.7 * 0.5
            } else {
                0.5 + (u - 0.7) / 0.6
            };
            let w = inward * (width * (x * (1. - x) * 4.).max(0.).sqrt() * light);
            let set = [foot + p, foot + p + w, foot + p + w * 1.6];
            let cut = set.map(|q| stage.map_or(q, |s| above(s, foot.y + hub.y, q)));
            (z, cut, cut[0] == set[0])
        };
        let mut last = section(0);
        for i in 1..=N {
            let next = section(i);
            // 뻗은 팔과 검은 가리지 않는다. 몸통을 감는 쪽만 앞에 얹고, 팔에 닿기 전에
            // 가늘어져 몸 뒤의 빛으로 넘어간다.
            let front = self.wraps() && last.0 + next.0 < 0.;
            let wrap = |p: Vec2| ((26. - (p.x - foot.x) * self.face) / 36.).clamp(0., 1.);
            let (from, to) = (wrap(last.1[0]), wrap(next.1[0]));
            let shown = if near {
                front && from + to > 0.
            } else {
                !front || from.min(to) < 1.
            };
            if shown {
                let thin = |p: [Vec2; 3], k: f32| match near {
                    true => p.map(|q| p[0] + (q - p[0]) * k),
                    false => p,
                };
                let (a, b) = (thin(last.1, from), thin(next.1, to));
                for (j, c) in [fade(color, 0.95 * light), fade(THREAD, 0.62 * light)]
                    .into_iter()
                    .enumerate()
                {
                    draw_triangle(a[j], b[j], a[j + 1], c);
                    draw_triangle(a[j + 1], b[j], b[j + 1], c);
                }
                // 바닥에서 잘린 자리에는 흰 테가 없다.
                if last.2 && next.2 {
                    draw_line(a[0].x, a[0].y, b[0].x, b[0].y, 2., fade(WHITE, light));
                }
            }
            last = next;
        }
    }
}
impl Show {
    pub(super) fn slash(&self, s: &Stage, mid: Vec2, foot: Vec2, alpha: f32) {
        let h = &s.hero;
        if let Some((glow, age)) = self.ember.filter(|(_, age)| *age > 0) {
            let dim = 1. - age as f32 / EMBER as f32;
            match glow {
                Glow::Ring(ring) => ring.draw(dim, Some(s)),
                Glow::Path(t, foot) => Trail {
                    light: t.light * dim,
                    ..t
                }
                .draw(foot, false, Some(s)),
            }
        }
        let Some(age) = h.swing.filter(|_| cel::feat(s).is_none()) else {
            return;
        };
        // 내려앉으며 마저 도는 동안에는 공중에서 남긴 빛만 잦아든다.
        if age < h.windup() || h.rolls() {
            return;
        }
        let k = ((age - h.windup()) as f32 / (T.active + 4) as f32).min(1.);
        if k >= 1. {
            return;
        }
        if let Some(light) = Trail::of(s) {
            light.draw(foot, false, Some(s));
            return;
        }
        // 돌다가 막 내려앉은 몸의 빛도 바닥에서 잘린다.
        let cut = (!h.ground || self.landing > 0).then_some(s);
        self.crescent(s, mid, age, (k, alpha)).draw(1., cut);
    }
    /// 가로 베기의 빛에서 몸 앞을 지나는 쪽. 몸을 그린 다음에 얹는다.
    pub(super) fn near(&self, s: &Stage, foot: Vec2) {
        if let Some(light) = Trail::of(s).filter(|t| cel::feat(s).is_none() && t.wraps()) {
            light.draw(foot, true, Some(s));
        }
    }
    /// 위, 아래, 공중, 매달린 베기의 휜 빛.
    pub(super) fn crescent(
        &self,
        s: &Stage,
        mid: Vec2,
        age: u8,
        (k, alpha): (f32, f32),
    ) -> Crescent {
        let h = &s.hero;
        let light = (1. - k * k).max(0.);
        let of = |r: Vec2, from: f32, to: f32, peak: f32| Crescent {
            mid,
            face: h.face,
            r,
            from,
            to,
            peak,
            light,
            rush: h.v.length() > T.rush,
        };
        if !h.ground {
            // 빛의 머리는 그 틱의 검끝이고, 꼬리는 칼을 들어 올린 자리에서 뒤따라온다.
            let hanging = cel::hangs(s, &self.footing);
            // 날리는 베기는 더 크고 뜨겁게 돈다.
            let hurls = h.flurry == crate::tuning::AIR_HITS && !hanging;
            let edge = |age: u8| match hurls {
                true => cel::wheel(
                    (age + T.windup)
                        .saturating_sub(h.windup())
                        .min(T.windup + 6),
                ),
                false => cel::edge(false, h.swing_dir.y, hanging, age),
            };
            let (start, end) = (edge(h.windup() - 1), edge(h.windup() + 5));
            // 느려진 동안 몸이 틱 사이를 돌면 빛의 머리도 검끝을 따라간다.
            let last = edge(age - 1);
            let head = last + (edge(age) - last) * alpha;
            let from = start + (end - start) * k * k;
            if hurls {
                return Crescent {
                    rush: true,
                    ..of(vec2(94., 94.), from, head, 0.62)
                };
            }
            return of(vec2(82., 82.), from, head, 0.5);
        }
        let (start, head) = cel::sweep(h.swing_dir.y, age);
        if h.swing_dir.y > 0. {
            // 땅에 꽂은 검끝에서 가장 밝고, 바닥을 훑으며 앞뒤로 번졌다가 검끝으로 잦아든다.
            let tip = cel::edge(true, 1., false, h.windup() + 5);
            let (from, to) = (start + (tip - start) * k * k, head + (tip - head) * k * k);
            let peak = ((tip - from) / (to - from).max(0.01)).clamp(0.1, 0.85);
            let floor = |x: f32| {
                let foot = h.at + vec2(BODY.x * 0.5, BODY.y + 4.);
                s.map.get(Cell::at(foot + vec2(x, 0.))).blocks()
            };
            // 검끝은 바닥 높이에 있다.
            let deep = BODY.y * 0.5;
            let point = mid + vec2((deep / tip.tan() + 9.) * h.face, deep);
            if floor(point.x - mid.x) {
                return of(vec2(78., 45.), from, to, peak);
            }
            // 검끝 아래가 비었거나 널빤지면 그 아래까지 맞는다. 빛은 검끝에서 시작해
            // 빈 쪽으로 휘어 내려가고, 막힌 칸 위에는 그리지 않는다.
            let out = if floor(0.) { -h.face } else { h.face };
            // 벼랑에서는 맞는 네모가 몸 앞에서 끝나므로, 빛도 거의 곧게 내려간다.
            let size = if floor(0.) {
                vec2(HOOK.x * 0.35, HOOK.y)
            } else {
                HOOK
            };
            let hook = Crescent {
                mid: point - vec2(size.x * out, 0.),
                face: out,
                ..of(size, 0., 0., 0.4)
            };
            let past = f32::from(age - h.windup() + 1).min(3.) / 3.;
            let far = 1.75 * past * (1. - 0.7 * k * k);
            let clear = |a: f32| {
                let q = hook.mid + vec2(a.cos() * size.x * out, a.sin() * size.y);
                !s.map.get(Cell::at(q)).blocks()
            };
            let to = (1..=12)
                .map(|i| far * i as f32 / 12.)
                .take_while(|a| clear(*a))
                .last()
                .unwrap_or(0.);
            return Crescent { to, ..hook };
        }
        // 위로 벨 때 맞는 네모는 몸 앞뒤로 같은 폭이다. 검끝이 멈춘 뒤에도 빛은 그 폭의
        // 뒤쪽 끝까지 미끄러져 나간다.
        let end = cel::sweep(h.swing_dir.y, h.windup() + 5).1;
        of(vec2(78., 78.), start + (end - start) * k * k, head, 0.5)
    }
}
