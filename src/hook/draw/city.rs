//! 한 화면을 넘어 이어진 도시를 그린다. 보이는 칸만 칠하므로 지도가 커도 그리는 양은 같다.
use super::*;
/// 주인공은 화면 끝에서 이만큼 안쪽에 늘 있다. 되감거나 튕겨 날아가도 놓치지 않는다.
const KEEP: Vec2 = vec2(150., 96.);
/// 화면 밖이라도 이만큼까지는 그린다. 종틀과 적의 그림이 자리보다 크다.
const MARGIN: f32 = 220.;
impl Show {
    /// 종 곁에서 다시 서면 화면이 먼 길을 훑지 않고 바로 거기서 시작한다.
    pub fn follow(&mut self, s: &Stage) {
        if (s.hero.at + BODY * 0.5 - self.mid).length() > 400. {
            self.lens = lens::Lens::new(s.hero.at);
        }
    }
    /// 주인공을 따라가는 화면의 왼쪽 위와 크기. 빠를수록 조금 넓게 본다.
    pub fn view(&self, s: &Stage, screen: Vec2, alpha: f32) -> (Vec2, Vec2) {
        self.screen.set(screen);
        let size = screen / self.lens.zoom;
        let hero = mix(s.hero.was, s.hero.at, alpha);
        let (near, far) = self.edges(s, size, hero.y);
        let mid = hero + BODY * 0.5;
        let slack = (size * 0.5 - KEEP).max(Vec2::ZERO);
        let c = self.lens.seen(alpha).clamp(mid - slack, mid + slack);
        let mut c = c.clamp(near, far) + self.shake(alpha);
        if self.touch {
            // 화면 효과까지 더한 자리에서 엄지가 가리는 만큼을 비킨다.
            let zoom = self.lens.zoom;
            let x = (mid.x - c.x) * zoom + screen.x * 0.5;
            c.x += crate::interface::hook_shift(x, screen.x) / zoom;
        }
        (c - size * 0.5, size)
    }
    /// 먼 하늘. 지도를 다니는 동안 조금만 따라 움직인다.
    pub fn far(&self, s: &Stage, sky: &Texture2D, (left, size): (Vec2, Vec2)) {
        let c = left + size * 0.5;
        let k = (c / s.map.size()).clamp(Vec2::ZERO, Vec2::ONE);
        // 왼쪽의 기운 탑은 가까운 물건이라 뺀다.
        let w = size.x * 1.72;
        let h = w * 9. / 16.;
        draw_texture_ex(
            sky,
            -(w * 0.3 + k.x * (w * 0.7 - size.x)),
            -k.y * (h * 0.8 - size.y).max(0.),
            color_u8!(176, 196, 214, 255),
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        air::veil(size, c.x, k.y, self.time as f32, color_u8!(8, 26, 48, 96));
    }
    /// 보이는 만큼의 땅과 종.
    pub fn land(&self, s: &Stage, (left, size): (Vec2, Vec2), alpha: f32) {
        let a = Cell::at(left - vec2(0., 20.));
        self.tiles(s, a, Cell::at(left + size), alpha);
        let end = left.y + size.y;
        let deep = s.map.size().y;
        if end > deep {
            draw_rectangle(left.x, deep, size.x, end - deep, INK);
        }
        let near = |p: Vec2| {
            let d = (p - left - size * 0.5).abs();
            d.cmple(size * 0.5 + Vec2::splat(MARGIN)).all()
        };
        for (i, b) in s.bells.iter().enumerate().filter(|(_, b)| near(b.at)) {
            self.bell(s, i, b, alpha);
        }
        for w in &self.wrecks {
            self.wreck(w, alpha);
        }
    }
}
