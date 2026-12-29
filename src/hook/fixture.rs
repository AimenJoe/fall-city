//! Historical non-scrolling-room simulation, compiled only for the rope regression suite.
use super::*;
impl Stage {
    pub fn step(&mut self, input: Input) {
        let fire = self.trigger(&input);
        let h = &mut self.hero;
        // 멈춘 동안에도 누름은 받아 둔다.
        let arm = |on: bool, left: &mut u8, busy: bool| {
            if on {
                *left = T.buffer
            } else if !busy {
                *left = left.saturating_sub(1)
            }
        };
        let busy = self.freeze > 0;
        // Keep a flick with its own button. A live direction wins on execution.
        if input.jump {
            h.jump_aim = input.stick;
        }
        if fire {
            h.hook_aim = self.stick;
        }
        if input.attack {
            h.cut_aim = input.stick;
        }
        arm(input.jump, &mut h.jump_buffer, busy);
        arm(input.attack, &mut h.attack_buffer, busy);
        if input.attack && h.linkable() && h.swing.is_some() {
            h.attack_buffer = 12;
        }
        arm(fire, &mut h.hook_buffer, busy);
        // On the last frozen tick alpha resumes. Never interpolate back
        // to the position just before contact.
        self.hero.was = self.hero.at;
        for f in &mut self.foes {
            f.was = f.at;
        }
        for s in &mut self.slabs {
            s.was = s.at;
        }
        if self.freeze > 0 {
            self.freeze -= 1;
            return;
        }
        self.ticks += 1;
        for b in &mut self.bells {
            b.sway = b.sway.saturating_sub(1);
        }
        self.moved |= input.stick != Vec2::ZERO || input.hook || input.jump || input.attack;
        if self.moved && self.done.is_none() {
            self.clock += self.spent();
        }
        if self.hero.down > 0 {
            self.hero.down -= 1;
            if self.hero.down == 0 {
                let (face, id) = (self.hero.face, self.hero.swing_id);
                self.hero = Hero::new(self.home);
                self.hero.face = face;
                self.hero.swing_id = id;
                self.hero.hurt = 60;
                self.events.push(Event::Wake(self.hero.chest()));
            }
        } else {
            let neutral = input.stick.length() <= 0.2;
            let live = self.stick;
            if self.hero.hook_buffer > 0 {
                self.stick = self.hero.hook_aim;
            }
            let mut motion = input;
            // 겨누는 동안 스틱은 겨누기만 한다. 톡 치는 동안에는 달리던 발을 멈추지 않는다.
            let rest = self.resting();
            if rest {
                motion.stick = Vec2::ZERO;
                if live.x.abs() > 0.2 && self.hero.swing.is_none() {
                    self.hero.face = live.x.signum();
                }
            }
            self.hooks_tick(motion.stick);
            self.stick = live;
            let was_ground = self.hero.ground;
            if neutral
                && !rest
                && self.hero.jump_buffer > 0
                && (self.hero.ground || self.hero.coyote > 1 || self.hanging())
            {
                motion.stick = self.hero.jump_aim;
            }
            self.hero_tick(motion);
            self.rest(was_ground);
            let cut = if neutral && self.hero.attack_buffer > 0 {
                self.hero.cut_aim
            } else {
                input.stick
            };
            self.blade(cut);
            self.escape_tick();
            self.touch_bells();
        }
        self.foes_tick();
        self.slabs_tick();
    }
    pub(super) fn escape_tick(&mut self) {
        let Some(i) = self.hero.holding else {
            return;
        };
        if self.foes[i].age < BREAK_FREE {
            return;
        }
        self.hero.holding = None;
        let f = &mut self.foes[i];
        let size = f.size();
        let base = self.hero.at + (BODY - size) * 0.5;
        let side = -self.hero.face;
        let sites = [
            f.at,
            base,
            base + vec2(side * 12., 0.),
            base - vec2(side * 12., 0.),
        ];
        if let Some(at) = sites.into_iter().find(|p| self.map.free(*p, size)) {
            f.at = at;
            f.v = vec2(side * 8., -5.);
            f.mood = Mood::Rest;
            f.age = 0;
            f.ground = false;

            self.events.push(Event::Release(f.mid()));
        } else {
            // A narrow shaft must not lock an enemy inside the wall.
            let hp = f.hp;
            f.reset();
            f.hp = hp;
        }
    }
    pub(super) fn hero_tick(&mut self, input: Input) {
        let hanging = self.hanging();
        let wind = self.map.wind;
        let plank = self.on_plank();
        let h = &mut self.hero;
        h.hurt = h.hurt.saturating_sub(1);
        h.thrown = h.thrown.saturating_sub(1);
        h.drop = h.drop.saturating_sub(1);
        h.coyote = if h.ground {
            T.coyote
        } else {
            h.coyote.saturating_sub(1)
        };
        let x = if input.stick.x.abs() > 0.2 {
            input.stick.x.clamp(-1., 1.)
        } else {
            0.
        };
        // Rejecting an impossible midair jump must not erase an air slash.
        if h.jump_buffer > 0
            && (hanging || h.coyote > 0 || (h.ground && input.stick.y > 0.6 && plank))
        {
            h.cancel_cut();
        }
        if x != 0. && h.swing.is_none() {
            h.face = x.signum();
        }
        // 점프는 줄부터 놓는다. 땅에 서 있었다면 이어서 보통 점프가 된다.
        let hop = h.jump_buffer > 0 && hanging;
        if hop && !h.ground {
            h.jump_buffer = 0;
        } else if h.jump_buffer > 0 {
            if h.ground && input.stick.y > 0.6 && plank {
                h.jump_buffer = 0;
                h.drop = 12;
                h.ground = false;
            } else if h.coyote > 0 {
                h.jump_buffer = 0;
                h.coyote = 0;
                h.v.y = -T.jump;
                h.jumping = true;
                h.ground = false;
                self.events
                    .push(Event::Jump(h.at + vec2(BODY.x * 0.5, BODY.y)));
            }
        }
        if hop {
            self.release(true);
        }
        let hanging = self.hanging();
        let h = &mut self.hero;
        if h.jumping && !input.jump_held && h.v.y < -T.jump * T.jump_cut {
            h.v.y = -T.jump * T.jump_cut;
        }
        // 좌우
        if h.ground && !hanging {
            // Plant the foot for the cut. Never brake a launch, jump or grapple.
            let plant =
                h.swing.is_some_and(|age| age <= h.windup()) && h.v.length() <= T.run + 0.01;
            let want = x * T.run * if plant { 0.68 } else { 1. };
            let rate = if plant {
                T.run / 3.
            } else if x == 0. || h.v.x.abs() > T.run {
                T.run_brake
            } else {
                T.run_accel
            };
            h.v.x += (want - h.v.x).clamp(-rate, rate);
        } else if !hanging && x != 0. {
            // 스틱은 미는 힘만 더한다. 같은 쪽으로 더 빠르면 그대로 둔다.
            let along = h.v.x * x.signum();
            if along < T.air * x.abs() {
                h.v.x += x.signum() * T.air_accel.min(T.air * x.abs() - along);
            }
        }
        h.v.y += if h.v.y < 0. {
            T.gravity_up
        } else {
            T.gravity_down
        };
        self.tension();
        let h = &mut self.hero;
        if let Some((l, r, top)) = wind {
            let c = h.chest();
            if c.x > l && c.x < r && c.y > top - 150. {
                h.v.y = (h.v.y - 2.4).max(-16.5);
            }
        }
        self.move_hero();
        // 바람을 놓쳐 아래로 빠지면 쉬던 자리로 돌아간다.
        if self.hero.at.y > self.map.size().y + 200. {
            self.fallen();
        }
        if let Some(i) = self.hero.holding {
            let h = &self.hero;
            let f = &mut self.foes[i];
            let size = f.size();
            f.at = vec2(h.at.x + (BODY.x - size.x) * 0.5, h.at.y - size.y - 6.);
            f.v = h.v;
            f.mood = Mood::Held;
        }
    }
    pub(super) fn on_plank(&self) -> bool {
        let foot = self.hero.at + vec2(0., BODY.y);
        let mut all = Map::cover(foot, vec2(BODY.x, 1.));
        !all.any(|c| self.map.get(c).blocks())
    }
    pub(super) fn move_hero(&mut self) {
        let was_ground = self.hero.ground;
        let v = self.hero.v;
        let planks = self.hero.drop == 0;
        let mut at = self.hero.at;
        let (hx, hy, ground) = self.map.slide(&mut at, BODY, v, planks);
        // 모서리에 살짝 걸린 것은 비켜 준다. 줄을 탈 때 흐름이 끊기지 않는다.
        if hx && !hy {
            for up in [6., 12., 18., 24.] {
                let mut p = self.hero.at - vec2(0., up);
                if self.map.free(p, BODY)
                    && self.map.free(p + vec2(v.x.signum() * 6., 0.), BODY)
                    && (v.y >= 0. || self.hanging())
                {
                    self.map.slide(&mut p, BODY, vec2(v.x, 0.), planks);
                    self.hero.at = p;
                    self.hero.v.y = v.y.min(0.);
                    self.hero.ground = false;
                    return;
                }
            }
        }
        if hy && v.y < -2. {
            for dx in [6., -6., 12., -12., 18., -18.] {
                let mut p = self.hero.at + vec2(dx, 0.);
                if self.map.free(p, BODY) && self.map.free(p - vec2(0., 8.), BODY) {
                    self.map.slide(&mut p, BODY, vec2(0., v.y), planks);
                    self.hero.at = p;
                    self.hero.ground = false;
                    return;
                }
            }
        }
        let hanging = self.hanging();
        let h = &mut self.hero;
        h.at = at;
        h.ground = ground;
        let mid = h.at + BODY * 0.5;
        if hx {
            if v.x.abs() > 9. {
                self.events
                    .push(Event::Bump(mid + vec2(v.x.signum() * BODY.x * 0.5, 0.)));
            }
            // 매달렸을 때는 벽을 차고 튄다.
            h.v.x = if v.x.abs() > 5. && !ground {
                -v.x * 0.3
            } else {
                0.
            };
        }
        if hy {
            if ground {
                if !was_ground && v.y > 4. {
                    self.events
                        .push(Event::Land(mid + vec2(0., BODY.y * 0.5), v.y));
                }
                h.jumping = false;
                h.v.y = 0.;
            } else {
                if v.y < -9. {
                    self.events.push(Event::Bump(mid - vec2(0., BODY.y * 0.5)));
                }
                h.v.y = if hanging { -v.y * 0.15 } else { 0. };
            }
        }
    }
    pub(super) fn fallen(&mut self) {
        self.hero.hp = 0;
        self.rope = Rope::Idle;
        self.drop_held();
        self.hero.down = 50;
    }
    pub(super) fn drop_held(&mut self) {
        if let Some(i) = self.hero.holding.take() {
            self.foes[i].mood = Mood::Stunned;
            self.foes[i].age = 0;
        }
        if let Rope::Yank { foe, .. } = self.rope {
            self.foes[foe].mood = Mood::Stunned;
            self.foes[foe].age = 0;
            self.rope = Rope::Idle;
        }
    }
    pub(super) fn hurt(&mut self, from: Vec2) {
        let h = &mut self.hero;
        if h.hurt > 0 || h.down > 0 {
            return;
        }
        h.hp = h.hp.saturating_sub(1);
        h.hurt = 80;
        h.cancel_cut();
        h.attack_buffer = 0;
        h.jumping = false;
        h.v = vec2(if h.chest().x < from.x { -7. } else { 7. }, -7.);
        h.ground = false;
        let at = h.chest();
        self.events.push(Event::Hurt(at));
        self.freeze = 5;
        self.rope = match self.rope {
            Rope::Yank { .. } => self.rope,
            _ => Rope::Idle,
        };
        self.drop_held();
        if self.hero.hp == 0 {
            self.hero.down = 60;
        }
    }
    pub(super) fn blade(&mut self, stick: Vec2) {
        let h = &mut self.hero;
        let grounded = h.ground && h.holding.is_none() && matches!(self.rope, Rope::Idle);
        let vertical = stick.y.abs() > 0.6 && stick.y.abs() > stick.x.abs();
        if !grounded {
            h.grace = 0;
        }
        let mut link = grounded && !vertical && h.linkable() && h.grace > 0;
        if let Some(age) = h.swing {
            let next = age + 1;
            if next >= h.duration() {
                h.swing = None;
                if grounded && h.linkable() {
                    h.grace = 6;
                    link = !vertical;
                }
            } else if h.attack_buffer > 0
                && grounded
                && !vertical
                && h.linkable()
                && next >= h.windup() + T.active + 2
            {
                h.swing = None;
                link = true;
            } else {
                h.swing = Some(next);
            }
        } else {
            h.grace = h.grace.saturating_sub(1);
        }
        if h.attack_buffer > 0 && h.swing.is_none() {
            h.attack_buffer = 0;
            h.chain = if link {
                h.chain + 1
            } else if grounded && !vertical {
                1
            } else {
                0
            };
            h.grace = 0;
            if let Some(i) = h.holding.take() {
                let aim = {
                    self.hero.holding = Some(i);
                    let a = self.aim();
                    self.hero.holding = None;
                    a
                };
                self.throw(i, aim);
                return;
            }
            if !vertical && stick.x.abs() > 0.2 && grounded {
                h.face = stick.x.signum();
            }
            h.swing = Some(0);
            h.swing_id += 1;
            h.swing_dir = if vertical {
                vec2(0., stick.y.signum())
            } else {
                vec2(h.face, 0.)
            };
            self.events.push(Event::Slash);
        }
        let Some((at, size)) = self.strike() else {
            return;
        };
        let rush = self.hero.v.length() > T.rush;
        let id = self.hero.swing_id;
        let mid = self.hero.at + BODY * 0.5;
        // 벽돌은 겨눈 쪽만 판다. 빠르게 날면 지나는 쪽을 뚫는다.
        let dir = if rush {
            self.hero.v.normalize()
        } else {
            self.hero.swing_dir
        };
        let dig = if dir.y.abs() > dir.x.abs() {
            vec2(BODY.x + 14., 56.)
        } else {
            vec2(56., BODY.y + 6.)
        };
        let reach = if rush { 40. } else { 34. };
        self.dig(mid + dir * reach - dig * 0.5, dig, 9.);
        let overlap = |p: Vec2, s: Vec2| {
            at.x < p.x + s.x && at.x + size.x > p.x && at.y < p.y + s.y && at.y + size.y > p.y
        };
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            if !f.solid() || f.last_hit == id || !overlap(f.at, f.size()) {
                continue;
            }
            let p = f.mid();
            let from_front = (mid.x - p.x) * f.face > 0.;
            let block = f.kind == Kind::Guard && from_front && f.mood != Mood::Stunned;
            self.foes[i].last_hit = id;
            if block {
                // 앞치마 갑옷. 검은 튕기고 곧바로 되받아친다.
                self.events.push(Event::Clang((p + mid) * 0.5));
                self.freeze = self.freeze.max(4);
                self.hero.v.x = (mid.x - p.x).signum() * 8.;
                self.foes[i].provoke();
                continue;
            }
            let finish = self.hero.chain == 3 && self.hero.ground;
            let hard = rush || finish;
            let hit = if hard { 2 } else { 1 };
            self.freeze = self.freeze.max(if finish {
                10
            } else if rush {
                RUSH_STOP
            } else if self.hero.chain == 2 {
                6
            } else {
                CUT_STOP
            });
            self.events.push(Event::Hit(p, hard));
            // Catch the light enemy before it launches. An active charge
            // and the guard's armored tell remain dangerous.
            if self.hero.linkable() && self.hero.ground && !hard {
                self.foes[i].interrupt_windup();
            }
            let push = (p.x - mid.x).signum()
                * if hard {
                    7.
                } else if self.hero.linkable() && self.hero.ground {
                    1.4
                } else {
                    3.5
                };
            if self.foes[i].wound(hit, push) {
                self.burst(i);
            }
        }
        for c in Map::cover(at, size) {
            if self.map.get(c) == Tile::Crack {
                self.collapse(c);
                break;
            }
        }
    }
    pub(super) fn touch_bells(&mut self) {
        let c = self.hero.at + BODY * 0.5;
        let fast = self.hero.v.length() > 2.;
        let blade = self.strike();
        for i in 0..self.bells.len() {
            let p = self.bells[i].at;
            let near = (p - c).abs();
            let cut = blade.is_some_and(|(at, size)| {
                let q = p.clamp(at, at + size);
                (q - p).length() < 26.
            });
            if cut || fast && near.x < 48. && near.y < 56. {
                self.ring(i);
            }
        }
    }
    pub(super) fn ring(&mut self, i: usize) {
        let b = &mut self.bells[i];
        if b.sway > 0 && b.rung {
            return;
        }
        b.sway = 120;
        self.events.push(Event::Bell(b.at));
        if b.rung {
            return;
        }
        b.rung = true;
        self.freeze = self.freeze.max(6);
        self.hero.hp = HP;
        if self.rung() == self.bells.len() {
            self.done = Some(self.clock);
            self.events.push(Event::Win);
        }
    }
    /// 네모에 `edge`보다 깊이 걸친 벽돌을 부순다.
    pub(super) fn dig(&mut self, at: Vec2, size: Vec2, edge: f32) -> bool {
        let e = Vec2::splat(edge);
        let mut any = false;
        for c in Map::cover(at + e, size - e * 2.) {
            if self.map.get(c) == Tile::Brick {
                self.map.set(c, Tile::Air);
                self.events.push(Event::Brick(c.mid()));
                any = true;
            }
        }
        any
    }
    pub(super) fn blast(&mut self, at: Vec2, r: f32) {
        for c in Map::cover(at - Vec2::splat(r), Vec2::splat(r * 2.)) {
            if (c.mid() - at).length() > r {
                continue;
            }
            match self.map.get(c) {
                Tile::Brick => {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                Tile::Crack => self.collapse(c),
                _ => {}
            }
        }
        for i in 0..self.bells.len() {
            if (self.bells[i].at - at).length() < r + 20. {
                self.ring(i);
            }
        }
    }
    pub(super) fn slabs_tick(&mut self) {
        for k in 0..self.slabs.len() {
            if !self.slabs[k].falling {
                continue;
            }
            let (at, size) = (self.slabs[k].at, self.slabs[k].size);
            let v = (self.slabs[k].v + 0.75).min(18.);
            self.slabs[k].v = v;
            let next = at + vec2(0., v);
            let inside = |p: Vec2, s: Vec2| {
                p.x < next.x + size.x
                    && p.x + s.x > next.x
                    && p.y < next.y + size.y
                    && p.y + s.y > at.y
            };
            for i in 0..self.foes.len() {
                if self.foes[i].solid() && inside(self.foes[i].at, self.foes[i].size()) {
                    self.freeze = self.freeze.max(4);
                    self.burst(i);
                }
            }
            for i in 0..self.bells.len() {
                if inside(self.bells[i].at - Vec2::splat(20.), Vec2::splat(40.)) {
                    self.ring(i);
                }
            }
            if self.hero.down == 0 && !self.slabs[k].hit && inside(self.hero.at, BODY) {
                self.slabs[k].hit = true;
                self.hurt(next + size * 0.5);
            }
            // 벽돌은 뚫고, 돌에 닿으면 멈춰 파이는 돌무더기가 된다.
            let (mut stone, mut brick) = (false, vec![]);
            for c in Map::cover(vec2(next.x, at.y), size + vec2(0., v)) {
                match self.map.get(c) {
                    Tile::Brick => brick.push(c),
                    Tile::Stone | Tile::Slab => stone = true,
                    _ => {}
                }
            }
            if !brick.is_empty() {
                for c in brick {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                self.slabs[k].v *= 0.86;
                self.events.push(Event::Crash(next + size * 0.5, 0.4));
            }
            if next.y > self.map.size().y + 300. {
                self.slabs[k].falling = false;
                self.slabs[k].landed = true;
                continue;
            }
            if !stone {
                self.slabs[k].at = next;
                continue;
            }
            let row = (at.y / TILE).round();
            let y = [row + 1., row, row - 1.]
                .into_iter()
                .find(|y| {
                    Map::cover(vec2(at.x, y * TILE), size)
                        .all(|c| !matches!(self.map.get(c), Tile::Stone | Tile::Slab))
                })
                .unwrap_or(row);
            let rest = vec2(at.x, y * TILE);
            self.slabs[k].at = rest;
            self.slabs[k].falling = false;
            self.slabs[k].landed = true;
            for c in Map::cover(rest, size) {
                if self.map.get(c) == Tile::Air {
                    self.map.set(c, Tile::Brick);
                }
            }
            self.events
                .push(Event::Crash(rest + size * vec2(0.5, 1.), 1.));
            for i in 0..self.foes.len() {
                let p = self.foes[i].at;
                if self.foes[i].solid() && !self.map.free(p, self.foes[i].size()) {
                    self.burst(i);
                }
            }
            self.unstick();
        }
    }
    /// 돌무더기에 묻히면 가장 가까운 빈자리로 꺼낸다.
    pub(super) fn unstick(&mut self) {
        if self.map.free(self.hero.at, BODY) {
            return;
        }
        for r in 1..60 {
            for (x, y) in [
                (0., -1.),
                (1., 0.),
                (-1., 0.),
                (1., -1.),
                (-1., -1.),
                (0., 1.),
            ] {
                let p = self.hero.at + vec2(x, y) * r as f32 * 8.;
                if self.map.free(p, BODY) {
                    self.hero.at = p;
                    self.hero.was = p;
                    return;
                }
            }
        }
    }
    /// 적이 부서진다. 던진 적이면 둘레의 벽돌도 함께 터진다.
    pub(super) fn burst(&mut self, i: usize) {
        let f = &mut self.foes[i];
        let (p, big) = (f.mid(), f.kind == Kind::Guard);
        let flung = f.mood == Mood::Flung;
        f.die();
        if self.hero.holding == Some(i) {
            self.hero.holding = None;
        }
        self.events.push(Event::Burst(p, big));
        if flung {
            self.blast(p, 78.);
        }
    }
}
