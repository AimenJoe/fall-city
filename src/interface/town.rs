//! 도시의 지도. 가 본 곳만 보이고, 지금 자리와 종을 모양으로 가른다.
//! 칸을 찍지 않고 윤곽을 화면의 화소에 맞춰 그리므로 어느 화면에서나 또렷하다.
use super::{
    board::{Facts, Loom, Mark, News, Part, Tone},
    pen::{bow, Pen},
    *,
};
use crate::{
    hook::{Cell, TILE},
    route::{Trail, TO_HALL},
};
use plan::{Plan, Shape, STREET};
use std::{
    cell::Cell as Kept,
    f32::consts::{PI, TAU},
};

mod plan;
#[cfg(test)]
pub use plan::reach;

const NIGHT: Color = color_u8!(5, 15, 26, 255);
/// 하늘 그림이 덮는 높이.
const HORIZON: f32 = STREET + 6.;
const LINE: Color = color_u8!(226, 232, 226, 255);
/// 동네의 이름을 놓는 칸. 이름은 `Words::towns`에 같은 차례로 있다: 거리, 다리, 종탑, 기둥집, 벽돌집, 지하.
pub(super) const TOWNS: [[f32; 2]; 6] = [
    [25., 44.5],
    [72., 48.6],
    [120.5, 52.],
    [163.5, 51.9],
    [187., 28.6],
    [104.5, 70.5],
];
/// 크게 볼 때의 배율. 가까운 남은 종이 멀면 이 사이에서 줄인다.
const CLOSE: (f32, f32) = (1.7, 3.1);
/// 안 가 본 곳의 윤곽의 굵기.
const FAINT: f32 = 1.3;
/// 이보다 깊은 칸에 가 봐야 지하를 안다. 거리의 틈에 떨어져 널빤지에 선 몸 둘레에도 발밑 몇 칸이 든다.
const DEEP: i32 = 68;
/// 스틱이나 방향키로 한 초에 옮겨 보는 칸.
const PACE: f32 = 60.;

/// 동네의 아무 데나 가 봤으면 그 이름을 안다.
fn known(trail: &Trail, size: Vec2) -> [bool; 6] {
    let mut out = [false; 6];
    for y in (0..size.y as i32).step_by(4) {
        for x in (0..size.x as i32)
            .step_by(4)
            .filter(|&x| trail.been(Cell(x, y)))
        {
            let i = quarter(Cell(x + 1, y + 1).mid());
            out[i] |= i != 5 || y >= DEEP;
        }
    }
    out
}
/// 안 가 본 곳의 윤곽의 진하기. `hair`는 화소 하나의 크기다. 화소가 성기면 가는 선이 번져 묽어지므로
/// 더 진하게 그려, 어느 화면에서나 어두운 바탕과 3 대 1쯤 벌어진다.
fn faint(hair: f32) -> f32 {
    0.4 + 0.16 * ((hair - 0.5) / 0.9).clamp(0., 1.)
}
/// 크게 볼 때의 배율과 가운데. 지금 자리와 다음 종이 함께 들어오게 잡는다.
fn aim(me: Vec2, bell: Option<Vec2>, whole: Vec2) -> (f32, Vec2) {
    let to = bell.unwrap_or(me);
    let gap = (to - me).abs() + vec2(18., 10.);
    let zoom = (whole / gap).min_element().clamp(CLOSE.0, CLOSE.1);
    let span = whole / zoom;
    // 너무 멀어 다 못 담으면 지금 자리를 놓치지 않는 만큼만 종 쪽으로 간다.
    let most = span * 0.5 - vec2(9., 5.);
    (zoom, me + ((to - me) * 0.5).clamp(-most, most))
}

/// 그 자리의 동네. 종에 닿았을 때와 멈췄을 때 어디인지 알린다.
pub fn quarter(at: Vec2) -> usize {
    let c = Cell::at(at);
    match c.0 {
        _ if c.1 > STREET as i32 => 5,
        ..46 => 0,
        46..96 => 1,
        96..138 => 2,
        138..196 => 3,
        _ => 4,
    }
}
/// 지도 위의 이름. 자리를 못 찾으면 번호를 찍고 풀이에 적는다.
pub(super) enum Label {
    Here(Pane<Part>),
    Listed(Vec2),
}
/// 아는 동네의 이름을 지도 `frame` 안에, 종과 문과 지금 자리와 서로를 비켜 놓는다. `near`는 크게 볼 때의 배율과 가운데 칸이다.
/// 가장자리에 걸린 이름은 안으로 당겨 잘리지 않게 한다.
pub(super) fn labels(
    f: &Facts,
    m: &Loom,
    frame: Rect,
    near: Option<(f32, Vec2)>,
) -> Vec<(usize, Label)> {
    if f.news.station {
        return vec![];
    }
    let (zoom, mid) = near.unwrap_or((1., f.town * 0.5));
    let s = frame.w / f.town.x * zoom;
    let at = |p: Vec2| frame.center() + (p - mid) * s;
    let size = if near.is_some() { 24 } else { 18 };
    let known = TOWNS.iter().enumerate().filter(|(i, _)| f.news.towns[*i]);
    let known = known.filter(|(_, t)| frame.contains(at((**t).into())));
    let all: Vec<_> = known
        .map(|(i, p)| {
            let node = m.text(f.words.towns[i], Type::serif(size), Part::Say(Tone::Cream));
            let node = Node::Cell {
                least: Vec2::ZERO,
                pad: Pad::even(16., 0.),
                side: Side::Middle,
                tag: Part::Blank,
                body: Box::new(node),
            };
            let wide = node.natural(m.ruler).min(frame.w);
            let pane = Pane::whole(&node, Vec2::ZERO, wide, m.ruler);
            (i, at((*p).into()), pane)
        })
        .collect();
    let wishes: Vec<_> = all
        .iter()
        .map(|(_, p, pane)| {
            let half = pane.size() * 0.5;
            let (lo, hi) = (frame.point() + half, frame.point() + frame.size() - half);
            (p.max(lo).min(hi.max(lo)), pane.size())
        })
        .collect();
    let marks: Vec<Rect> = marks(&f.news, near.is_some())
        .into_iter()
        .map(|(p, r)| (at(p), r))
        .filter(|(p, _)| frame.contains(*p))
        .map(|(p, r)| Rect::new(p.x - r, p.y - r, 2. * r, 2. * r))
        .collect();
    let spots = scatter(&wishes, frame, &marks, 60.);
    let spots = all.into_iter().zip(spots);
    spots
        .map(|((i, p, pane), spot)| {
            let label = match spot {
                Place::Here(r) => Label::Here(pane.moved(r.point())),
                Place::Listed => Label::Listed(p),
            };
            (i, label)
        })
        .collect()
}
/// 지도 위의 표시들의 칸과, 화면에서 차지하는 반지름. 이름은 이것을 덮지 않는다.
pub(super) fn marks(n: &News, near: bool) -> Vec<(Vec2, f32)> {
    let r = if near { 13. } else { 9. };
    let bell = |i| r * if n.next == Some(i) { 1.9 } else { 1. };
    let bells = n.bells.iter().enumerate().map(|(i, &b)| (b, bell(i)));
    let gate = (GATE, if near { 15.6 } else { 12.1 });
    let me = n.me.map(|p| (p, if near { 25. } else { 20. }));
    bells.chain([gate]).chain(me).collect()
}
/// 회랑으로 가는 문의 칸.
const GATE: Vec2 = vec2(TO_HALL / TILE, STREET - 4.4);
/// 칸을 화면으로 옮기는 자.
#[derive(Copy, Clone)]
struct Lens {
    frame: Rect,
    from: Vec2,
    s: f32,
    k: f32,
}
impl Lens {
    fn at(&self, p: Vec2) -> Vec2 {
        self.frame.point() + (p - self.from) * self.s
    }
    fn all(&self, p: &[Vec2]) -> Vec<Vec2> {
        p.iter().map(|&q| self.at(q)).collect()
    }
    /// 표시가 놓이는 자리. 지도의 끝에 있어도 테두리에 잘리지 않게 안으로 당긴다.
    fn mark(&self, p: Vec2, r: f32) -> Vec2 {
        let (f, at) = (self.frame, self.at(p));
        if !f.contains(at) {
            return at;
        }
        at.clamp(f.point() + r, f.point() + f.size() - r)
    }
    fn sees(&self, p: &[Vec2]) -> bool {
        let (mut a, mut b) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for &q in p {
            (a, b) = (a.min(self.at(q)), b.max(self.at(q)));
        }
        let f = self.frame;
        a.x < f.right() && b.x > f.x && a.y < f.bottom() && b.y > f.y
    }
    fn tone(&self, c: Color, a: f32) -> Color {
        Color {
            a: c.a * a * self.k,
            ..c
        }
    }
}
/// 한 번 떠 두고 다시 쓰는 것: 윤곽, 돌 무늬, 안개.
pub struct Town {
    plan: Plan,
    /// 지금 도시에 있는가, 지도를 키웠는가.
    pub here: bool,
    pub near: bool,
    /// 크게 볼 때의 배율과 가운데 칸. 아직 안 정했으면 다음 그림에서 정한다.
    view: Kept<Option<(f32, Vec2)>>,
    /// 마지막에 그린 네모와 한 칸의 크기.
    drawn: Kept<(Rect, f32)>,
    /// 지도를 끄는 손가락과 그 자리.
    drag: Option<(u64, Vec2)>,
    /// 화살표가 가리키는 종의 자리.
    pub next: Option<Vec2>,
    /// 크게 보는 동안 방향이 지도를 옮기지 않고 밑의 칸을 고르는가.
    pub below: bool,
    names: Kept<[bool; 6]>,
    /// 돌과 벽돌의 무늬. 멀리서 볼 것과 가까이서 볼 것.
    skins: [[Texture2D; 2]; 2],
    /// 어둡고 흐린 하늘. 또렷하면 앞의 돌과 다투고, 키우면 화소가 보인다.
    sky: [Texture2D; 2],
    fog: Texture2D,
    seen: Kept<Option<Trail>>,
}
impl Town {
    pub fn new(sky: &Image) -> Self {
        let plan = Plan::new();
        let atlas = Image::from_file_with_format(
            include_bytes!("../../assets/hook/atlas.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        // 줄여 놓으면 어두워 보여서 돌만 한 단계 밝힌다.
        let lift = |c: Vec3| (c.lerp(Vec3::splat(c.element_sum() / 3.), 0.2) * 1.36).min(Vec3::ONE);
        let cut = |x, y| {
            let art = atlas.sub_image(Rect::new(x, y, 384., 384.));
            [4, 1].map(|n| {
                let t = Texture2D::from_image(&shrink(&art, n, lift));
                t.set_filter(FilterMode::Linear);
                t
            })
        };
        // 왼쪽의 기운 탑은 가까운 물건이라 뺀다.
        let (sw, sh) = (sky.width() as f32, sky.height() as f32);
        let wide = sw * 0.7;
        let view = Rect::new(sw * 0.3, sh * 0.24, wide, wide * HORIZON / plan.size.x);
        let fog = Texture2D::from_image(&Image::gen_image_color(
            plan.size.x as u16,
            plan.size.y as u16,
            NIGHT,
        ));
        fog.set_filter(FilterMode::Linear);
        Self {
            skins: [cut(2., 2.), cut(390., 2.)],
            sky: [(1, 1), (1, 3)].map(|(n, soft)| {
                let t = Texture2D::from_image(&dusk(&sky.sub_image(view), n, soft));
                t.set_filter(FilterMode::Linear);
                t
            }),
            plan,
            here: false,
            near: false,
            fog,
            seen: Default::default(),
            view: Default::default(),
            drawn: Default::default(),
            drag: None,
            next: None,
            below: false,
            names: Default::default(),
        }
    }
    /// 크게 보기와 작게 보기를 오간다. 크게 볼 때마다 볼 자리를 새로 잡는다.
    pub fn turn(&mut self) {
        self.near = !self.near;
        self.center();
    }
    /// 화면을 새로 열 때마다 도시 전체부터 보이고, 볼 자리도 새로 잡는다.
    pub fn settle(&mut self) {
        self.near = false;
        self.center();
    }
    fn center(&mut self) {
        self.view.set(None);
        self.drag = None;
        self.below = false;
    }
    /// 손가락이나 마우스로 끈다. 지도 위에서 누른 것만 받는다.
    pub fn touch(&mut self, kind: u32, id: u64, p: Vec2) {
        let (frame, s) = self.drawn.get();
        match (kind, self.drag) {
            (1, _) if self.near && frame.contains(p) => self.drag = Some((id, p)),
            (2, Some((k, from))) if k == id => {
                self.slide((from - p) / s.max(1.));
                self.drag = Some((id, p));
            }
            (3.., Some((k, _))) if k == id => self.drag = None,
            _ => {}
        }
    }
    pub fn holds(&self, id: u64) -> bool {
        self.drag.is_some_and(|d| d.0 == id)
    }
    /// 스틱과 방향키로 옮긴다. 크게 보는 동안에는 칸을 고르는 대신 지도가 움직인다.
    pub fn pan(&mut self, v: Vec2, dt: f32) {
        self.slide(v * PACE * dt);
    }
    /// 크게 보는 동안 위아래를 새로 눌렀다. 지도의 바닥에서 한 번 더 내려가면 밑의 칸으로 간다.
    pub fn shift(&mut self, up: bool, down: bool) {
        let more = self.view.get().map_or(0., |(zoom, at)| {
            self.plan.size.y - at.y - self.plan.size.y / zoom * 0.5
        });
        self.below = below(self.below, up, down, more);
    }
    fn slide(&mut self, by: Vec2) {
        if let Some((zoom, at)) = self.view.get() {
            self.view
                .set(Some((zoom, within(at + by, self.plan.size, zoom))));
        }
    }
    pub(super) fn size(&self) -> Vec2 {
        self.plan.size
    }
    /// 가 볼 수 있는 칸의 수와, 이름을 아는 동네.
    pub(super) fn known(&self) -> (u32, [bool; 6]) {
        (self.plan.reach, self.names.get())
    }
    /// 가 본 곳의 가장자리를 번지게 해서 안개로 만든다. 새로 간 곳이 있을 때만 다시 한다.
    pub(super) fn drift(&self, trail: &Trail) {
        if self.seen.replace(Some(*trail)) == Some(*trail) {
            return;
        }
        self.names.set(known(trail, self.plan.size));
        let (w, h) = (self.plan.size.x as i32, self.plan.size.y as i32);
        let mut a: Vec<f32> = (0..w * h)
            .map(|i| {
                // 지도의 끝에서는 안개가 안으로 번지지 않는다.
                f32::from(u8::from(!trail.been(Cell(i % w, i / w))))
            })
            .collect();
        for _ in 0..3 {
            for (dx, dy) in [(1, 0), (0, 1)] {
                a = (0..w * h)
                    .map(|i| {
                        let (x, y) = (i % w, i / w);
                        let get = |d: i32| {
                            let x = (x + dx * d).clamp(0, w - 1);
                            let y = (y + dy * d).clamp(0, h - 1);
                            a[(y * w + x) as usize]
                        };
                        (-2..=2).map(get).sum::<f32>() / 5.
                    })
                    .collect();
            }
        }
        let mut image = Image::gen_image_color(w as u16, h as u16, NIGHT);
        for (i, v) in a.iter().enumerate() {
            let t = ((v - 0.25) / 0.6).clamp(0., 1.);
            image.set_pixel(
                i as u32 % w as u32,
                i as u32 / w as u32,
                Color {
                    a: t * t * (3. - 2. * t),
                    ..NIGHT
                },
            );
        }
        self.fog.update(&image);
    }
}
impl Panel {
    /// 지도의 자리는 풀이가 정해 준다. 풀이가 길어지면 지도가 조금 준다.
    pub(super) fn town(&self, w: &World, board: &Board, k: f32) {
        let town = &self.town;
        let near = town.near;
        let r = &w.route;
        let whole = town.plan.size;
        let frame = board.map;
        let s = frame.w / whole.x;
        let body = &w.player.body;
        let me = vec2(body.mid(), body.y + body.h * 0.5) / TILE;
        if near && town.view.get().is_none() {
            let bell = self
                .news
                .next
                .filter(|_| !self.news.station)
                .map(|i| self.news.bells[i]);
            let (zoom, at) = aim(me, bell, whole);
            town.view.set(Some((zoom, within(at, whole, zoom))));
        }
        let (zoom, at) = town
            .view
            .get()
            .filter(|_| near)
            .unwrap_or((1., whole * 0.5));
        let leaf = self.news.book.current();
        let (zoom, at) = if let Some(entry) = leaf {
            let mut center = entry.at();
            let mut width: f32 = 40.;
            if entry == super::journal::Entry::Home {
                let far = self.news.book.clues().map(|p| p.x).fold(center.x, f32::max);
                width = width.max(far - center.x + 14.);
                center.x = (center.x + far) * 0.5;
            }
            let scale = (frame.w / width).min(frame.h / 26.);
            let scale = scale.max(frame.w / whole.x).max(frame.h / whole.y);
            let half = frame.size() * 0.5 / scale;
            (scale / s, center.clamp(half, whole - half))
        } else if self.news.station && !near {
            let zoom = (whole.x / 91.).min(whole.y / 36.);
            (
                zoom,
                within(
                    vec2(
                        0.,
                        if self.news.me.is_some_and(|m| m.y > 56.) {
                            58.
                        } else {
                            43.
                        },
                    ),
                    whole,
                    zoom,
                ),
            )
        } else {
            (zoom, at)
        };
        let span = if leaf.is_some() {
            frame.size() / (s * zoom)
        } else {
            whole / zoom
        };
        town.drawn.set((frame, s * zoom));
        let lens = Lens {
            frame,
            from: at - span * 0.5,
            s: s * zoom,
            k,
        };
        self.clip(Some(frame));
        self.paper(&lens);
        if self.news.station || leaf.is_some() {
            survey(w, &lens, span);
        } else {
            self.yonder(&lens);
            self.works(&lens);
            draw_texture_ex(
                &town.fog,
                lens.at(Vec2::ZERO).x,
                lens.at(Vec2::ZERO).y,
                Color::new(1., 1., 1., k),
                DrawTextureParams {
                    dest_size: Some(whole * lens.s),
                    ..Default::default()
                },
            );
            self.ghost(&lens);
        }
        if leaf.is_none() || leaf == Some(super::journal::Entry::Home) {
            let mut pen = Pen::new();
            for clue in self.news.book.clues() {
                let p = lens.mark(clue, 20.) - vec2(0., 13.);
                let ink = lens.tone(color_u8!(120, 240, 224, 255), 1.);
                let dx = vec2(6., 0.);
                let dy = vec2(0., 8.);
                pen.fill(&[p - dx, p - dy, p + dx, p + dy], lens.tone(NIGHT, 1.));
                pen.fill(
                    &[p - dx * 0.65, p - dy * 0.65, p + dx * 0.65, p + dy * 0.65],
                    ink,
                );
            }
        }
        if let Some(entry) = leaf {
            flag(&lens, entry);
            self.clip(None);
            self.border(frame, k);
            return;
        }
        self.names(&lens, board, near.then_some((zoom, at)));
        let mut pen = Pen::new();
        let home = r.bell.map(usize::from);
        let r2 = if near { 13. } else { 9.5 };
        if !self.news.station {
            gate(&mut pen, lens.mark(GATE, r2), r2, k);
        }
        let r0 = if near { 13. } else { 9. };
        for (i, b) in w.line.bells.iter().enumerate() {
            if self.news.station && home != Some(i) {
                continue;
            }
            let on = r.rang & (1 << i) != 0;
            let ring = match () {
                _ if home == Some(i) => Ring::Home,
                _ if self.news.next == Some(i) => Ring::Next,
                _ => Ring::None,
            };
            let room = r0 * if ring == Ring::None { 1.2 } else { 1.9 };
            chime(&mut pen, lens.mark(b.at / TILE, room), r0, on, ring, k);
        }
        let r1 = if near { 10. } else { 8. };
        if let Some(entry) = self.news.book.pending() {
            pen.flush();
            flag(&lens, entry);
        }
        here(&mut pen, lens.mark(me, r1 * 2.5), r1, k);
        drop(pen);
        if near {
            // 방향이 밑의 칸을 고르는 동안에는 꺾쇠가 물러난다.
            let k = if town.below { k * 0.35 } else { k };
            more(frame, at - span * 0.5, whole - at - span * 0.5, k);
        }
        self.clip(None);
        self.border(frame, k);
    }
    /// 네모 밖을 그리지 않는다.
    pub(super) fn clip(&self, r: Option<Rect>) {
        // 태블릿은 위아래로 더 보이고, 가운데가 270이다.
        let k = screen_width() * screen_dpi_scale() / self.width;
        let top = (screen_height() * screen_dpi_scale() / k - 540.) * 0.5;
        let r = r.map(|r| {
            let p = [r.x, r.y + top, r.w, r.h].map(|v| (v * k).round() as i32);
            (p[0], p[1], p[2], p[3])
        });
        unsafe { get_internal_gl() }.quad_gl.scissor(r);
    }
    /// 바탕. 땅 위는 하늘, 아래는 땅속이다.
    fn paper(&self, l: &Lens) {
        let mut pen = Pen::new();
        let f = l.frame;
        let quad = [
            f.point(),
            vec2(f.right(), f.y),
            vec2(f.right(), f.bottom()),
            vec2(f.x, f.bottom()),
        ];
        let (high, low) = (color_u8!(10, 32, 50, 255), color_u8!(14, 44, 60, 255));
        pen.face(&quad, |q| {
            let c = if q.y > f.center().y { low } else { high };
            (Vec2::ZERO, l.tone(c, 1.))
        });
        pen.flush();
        let sky = &self.town.sky[usize::from(l.s > 6.)];
        let top = l.at(Vec2::ZERO);
        draw_texture_ex(
            sky,
            top.x,
            top.y,
            Color::new(1., 1., 1., l.k),
            DrawTextureParams {
                dest_size: Some(vec2(self.town.plan.size.x, HORIZON) * l.s),
                ..Default::default()
            },
        );
        let deep = l.at(vec2(0., STREET)).y;
        let cave = [
            vec2(f.x, deep),
            vec2(f.right(), deep),
            vec2(f.right(), f.bottom()),
            vec2(f.x, f.bottom()),
        ];
        pen.fill(&cave, l.tone(color_u8!(6, 18, 30, 255), 0.86));
    }
    /// 뒤에 선 건물. 딛는 땅이 아니라 옅은 칠과 가는 선뿐이다.
    fn yonder(&self, l: &Lens) {
        let mut pen = Pen::new();
        let wash = color_u8!(7, 24, 39, 255);
        let thin = color_u8!(74, 116, 134, 255);
        let lit = color_u8!(255, 196, 110, 255);
        let (a, b, hair) = (0.86, 0.5, 0.8);
        let mut mass = |p: &[Vec2]| {
            let p = l.all(p);
            // 지붕과 몸통을 따로 칠한다. 처마가 들어간 자리에서 겹치지 않게.
            let c = l.tone(wash, a);
            if p.len() == 7 {
                pen.fill(&[p[2], p[3], p[4]], c);
                pen.fill(&[p[0], p[1], p[5], p[6]], c);
            } else {
                pen.fill(&p, c);
            }
            pen.stroke(&p, true, hair, l.tone(thin, b));
        };
        // 거리: 박공지붕의 높은 집.
        mass(&house(8.6, 22., 15., 8.8, STREET));
        mass(&house(28., 41., 9., 3.4, STREET));
        // 종탑: 둥근 지붕의 큰 탑.
        let mut dome = bow(vec2(120.5, 13.5), vec2(16.4, 11.), PI, TAU);
        dome.extend([vec2(137., STREET), vec2(104., STREET)]);
        mass(&dome);
        // 벽돌집: 지붕 둘과 굴뚝.
        mass(&house(197., 217., 13., 6.6, 51.));
        mass(&house(217., 235., 13., 4.6, 51.));
        let mut thread = |p: &[Vec2], wide: f32, k: f32| {
            pen.stroke(&l.all(p), false, wide, l.tone(thin, k));
        };
        // 종탑의 층과 지붕의 살, 꼭대기의 첨탑.
        for y in [13.5, 24., 34., 45.] {
            thread(&[vec2(104., y), vec2(137., y)], hair, b);
        }
        for x in [0.35, 0.7] {
            for side in [-1., 1.] {
                let rib = bow(vec2(120.5, 13.5), vec2(16.4 * x * side, 11.), -PI * 0.5, 0.);
                thread(&rib, hair * 0.8, b * 0.7);
            }
        }
        thread(&[vec2(120.5, 2.6), vec2(120.5, 0.4)], hair * 1.6, 0.9);
        for y in [25., 35.] {
            thread(&[vec2(8.6, y), vec2(22., y)], hair, b * 0.8);
        }
        // 다리: 기둥 사이의 아치. 끊어진 자리는 점선으로 잇는다.
        for (x0, x1) in [(50., 54.), (77., 81.)] {
            let mid = vec2((x0 + x1) * 0.5, 30.4);
            thread(&bow(mid, vec2(2., 3.2), PI, TAU), 1.4, 0.9);
        }
        for (x0, x1) in [(56., 64.), (66., 75.), (83., 92.)] {
            let mid = vec2((x0 + x1) * 0.5, 33.);
            let r = vec2((x1 - x0) * 0.5, 5.4);
            for i in 0..9 {
                let t = PI + PI * (i as f32 + 0.2) / 9.;
                thread(&bow(mid, r, t, t + 0.2), hair, 0.75);
            }
        }
        for (i, &p) in self.town.plan.rooms.iter().enumerate() {
            let on = i % 3 == 0;
            let c = if on { lit } else { thin };
            window(&mut pen, l, p, 1.3, if on { 0.85 } else { 0.3 }, c);
        }
        for (x, y) in [
            (11.5, 19.),
            (18., 19.),
            (18., 29.5),
            (11.5, 39.),
            (18., 39.),
        ] {
            window(&mut pen, l, vec2(x, y), 1.1, 0.7, lit);
        }
        for y in [15.5, 27., 36.5, 47.5] {
            for x in [113., 128.] {
                window(&mut pen, l, vec2(x, y), 1.5, 0.7, lit);
            }
        }
    }
    /// 딛고 거는 땅.
    fn works(&self, l: &Lens) {
        let plan = &self.town.plan;
        let near = l.s > 6.;
        let ink = l.tone(color_u8!(6, 14, 24, 255), 1.);
        let bold = if near { 2.2 } else { 1.3 };
        let mut pen = Pen::new();
        for p in &plan.posts {
            for x in [-0.26, 0.26] {
                let off = vec2(x, 0.);
                let c = l.tone(LINE, 0.85);
                pen.line(l.at(p[0] + off), l.at(p[1] + off), bold * 0.6, c);
            }
        }
        for r in plan.ropes.iter().filter(|r| l.sees(r)) {
            let p = l.all(r);
            pen.stroke(
                &p,
                false,
                bold * 0.95,
                l.tone(color_u8!(232, 206, 160, 255), 1.),
            );
            if r.len() > 2 {
                // 난간 줄과 매단 끈.
                let up: Vec<Vec2> = p.iter().map(|q| *q - vec2(0., l.s * 0.75)).collect();
                let c = l.tone(color_u8!(232, 206, 160, 255), 0.55);
                pen.stroke(&up, false, bold * 0.4, c);
                for (a, b) in p.iter().zip(&up).step_by(if near { 2 } else { 4 }) {
                    pen.line(*a, *b, bold * 0.4, c);
                }
            }
        }
        drop(pen);
        let kinds = [
            (&plan.stone, &self.town.skins[0], 0),
            (&plan.brick, &self.town.skins[1], 1),
            (&plan.slab, &self.town.skins[0], 2),
        ];
        for (shape, skin, kind) in kinds {
            skinned(shape, &skin[usize::from(near)], l, kind);
            let mut pen = Pen::new();
            for e in shape.edges.iter().filter(|e| l.sees(e)) {
                pen.stroke(&l.all(e), true, bold, ink);
            }
            // 윗면에는 달빛이 앉는다. 딛는 땅이 색이 아니라 이 밝은 선으로 읽힌다.
            for t in shape.tops.iter().filter(|t| l.sees(t)) {
                let p: Vec<Vec2> = t.iter().map(|&q| l.at(q) + vec2(0., bold * 0.3)).collect();
                pen.stroke(&p, false, bold * 1.5, l.tone(LINE, 1.));
            }
        }
        let mut pen = Pen::new();
        for (i, &p) in plan.panes.iter().enumerate() {
            let on = i % 4 == 1;
            let c = if on {
                color_u8!(255, 206, 128, 255)
            } else {
                NIGHT
            };
            window(&mut pen, l, p, 0.9, 0.95, c);
        }
    }
    /// 안개 위로 비치는 온 도시의 옅은 윤곽. 안 가 본 쪽도 어디로 이어지는지 보인다.
    fn ghost(&self, l: &Lens) {
        let mut pen = Pen::new();
        let plan = &self.town.plan;
        let c = l.tone(LINE, faint(pen.hair));
        for shape in [&plan.stone, &plan.brick, &plan.slab] {
            for e in shape.edges.iter().filter(|e| l.sees(e)) {
                pen.stroke(&l.all(e), true, FAINT, c);
            }
        }
        for r in plan.ropes.iter().filter(|r| l.sees(r)) {
            pen.stroke(&l.all(r), false, FAINT, c);
        }
    }
    fn names(&self, l: &Lens, board: &Board, near: Option<(f32, Vec2)>) {
        let cream = l.tone(color_u8!(255, 244, 220, 255), 1.);
        let still = Scroll::default();
        for (i, label) in labels(&self.facts(), &self.loom(), l.frame, near) {
            let (pane, pointed) = match label {
                Label::Here(pane) => (pane, true),
                // 크게 볼 때는 풀이가 바뀌지 않는다. 거기에 적힌 동네만 번호를 찍는다.
                Label::Listed(p) => {
                    let Some(n) = board.listed.iter().position(|j| *j == i) else {
                        continue;
                    };
                    let node = numbered(n);
                    let pane = Pane::whole(&node, p, 26., &self.letters);
                    let half = pane.size() * 0.5;
                    (pane.moved(-half), false)
                }
            };
            let (p, r) = (pane.window().center(), pane.window());
            let mut pen = Pen::new();
            let tip = if pointed { 6. } else { 0. };
            let half = vec2(r.w * 0.5 - 1. - tip, r.h * 0.485);
            let tag = [
                p + vec2(-half.x - tip, 0.),
                p - half,
                p + vec2(half.x, -half.y),
                p + vec2(half.x + tip, 0.),
                p + half,
                p + vec2(-half.x, half.y),
            ];
            pen.shape(&tag, l.tone(NIGHT, 0.82));
            pen.stroke(&tag, true, 0.9, l.tone(BRASS, 0.7));
            drop(pen);
            for (line, _) in pane.lines(still) {
                self.letters.write(&line, cream, true);
            }
        }
    }
    /// 네 귀만 세운 테두리.
    fn border(&self, f: Rect, k: f32) {
        let mut pen = Pen::new();
        let c = Color {
            a: 0.9 * k,
            ..BRASS
        };
        let all = [
            f.point() - 5.,
            vec2(f.right() + 5., f.y - 5.),
            f.point() + f.size() + 5.,
            vec2(f.x - 5., f.bottom() + 5.),
        ];
        pen.stroke(
            &all,
            true,
            0.8,
            Color {
                a: 0.35 * k,
                ..BRASS
            },
        );
        for (i, &p) in all.iter().enumerate() {
            let to = |q: Vec2| p + (q - p).normalize() * 24.;
            let path = [to(all[(i + 3) % 4]), p, to(all[(i + 1) % 4])];
            pen.stroke(&path, false, 2.2, c);
        }
    }
    /// 지도 밑의 풀이에 놓는 표시. 지도의 그림과 같은 모양이다.
    pub(super) fn token(&self, mark: Mark, r: Rect, k: f32) {
        let (pen, p) = (&mut Pen::new(), r.center());
        let line = Color { a: k, ..LINE };
        match mark {
            Mark::Here => here(pen, p, 7., k),
            Mark::Rung => chime(pen, p, 9., true, Ring::None, k),
            Mark::Left => chime(pen, p, 9., false, Ring::None, k),
            Mark::Home => chime(pen, p, 9., true, Ring::Home, k),
            Mark::Next => chime(pen, p, 9., false, Ring::Next, k),
            Mark::Gate => gate(pen, p, 9.5, k),
            Mark::Been => {
                let r = [vec2(-9., -8.), vec2(9., -8.), vec2(9., 8.), vec2(-9., 8.)];
                let r = r.map(|q| p + q);
                let blue = color_u8!(40, 82, 102, 255);
                pen.fill(&r, Color { a: k, ..blue });
                pen.stroke(&r, true, 1.4, line);
            }
            Mark::Number => {
                let q = r.point() + r.size();
                let r = [r.point(), vec2(q.x, r.y), q, vec2(r.x, q.y)];
                pen.fill(&r, Color { a: k, ..NIGHT });
                pen.stroke(&r, true, 1.4, line);
            }
        }
    }
}
/// 그림을 `n`분의 1로 고르게 줄인다. 그냥 줄여 그리면 줄눈이 자글거린다.
fn shrink(i: &Image, n: usize, tone: impl Fn(Vec3) -> Vec3) -> Image {
    let (w, h) = (i.width() / n, i.height() / n);
    let mut out = Image::gen_image_color(w as u16, h as u16, BLACK);
    for y in 0..h {
        for x in 0..w {
            let mut sum = Vec4::ZERO;
            for j in 0..n * n {
                let c = i.get_pixel((x * n + j % n) as u32, (y * n + j / n) as u32);
                sum += c.to_vec();
            }
            let c = tone(sum.truncate() / (n * n) as f32);
            out.set_pixel(x as u32, y as u32, Color::new(c.x, c.y, c.z, 1.));
        }
    }
    out
}
/// 하늘을 흐리고 어둡게. 밝은 달과 구름일수록 더 누른다.
fn dusk(i: &Image, n: usize, soft: usize) -> Image {
    let mut out = shrink(i, n, |c| c);
    let (w, h) = (out.width() as i32, out.height() as i32);
    for _ in 0..soft {
        for d in [(1, 0), (0, 1)] {
            let old = out.clone();
            for y in 0..h {
                for x in 0..w {
                    let get = |k: i32| {
                        let x = (x + d.0 * k).clamp(0, w - 1) as u32;
                        let y = (y + d.1 * k).clamp(0, h - 1) as u32;
                        old.get_pixel(x, y).to_vec()
                    };
                    let c = (-2..=2).map(get).sum::<Vec4>() / 5.;
                    out.set_pixel(x as u32, y as u32, Color::from_vec(c));
                }
            }
        }
    }
    shrink(&out, 1, |c| {
        let light = c.dot(vec3(0.3, 0.59, 0.11));
        c * vec3(0.5, 0.6, 0.7) / (1. + light * 1.3)
    })
}
/// 박공지붕의 집. 왼쪽, 오른쪽, 처마, 꼭대기, 바닥.
fn house(x0: f32, x1: f32, eave: f32, peak: f32, foot: f32) -> [Vec2; 7] {
    let over = 0.9;
    [
        vec2(x0, foot),
        vec2(x0, eave),
        vec2(x0 - over, eave),
        vec2((x0 + x1) * 0.5, peak),
        vec2(x1 + over, eave),
        vec2(x1, eave),
        vec2(x1, foot),
    ]
}
/// 위가 둥근 창.
fn window(pen: &mut Pen, l: &Lens, p: Vec2, tall: f32, a: f32, c: Color) {
    if !l.sees(&[p - tall, p + tall]) {
        return;
    }
    let r = tall * 0.42;
    let mut path = bow(p - vec2(0., tall * 0.4), vec2(r, r), PI, TAU);
    path.extend([p + vec2(r, tall), p + vec2(-r, tall)]);
    pen.shape(&l.all(&path), l.tone(c, a));
}
/// 원화의 돌 무늬를 입힌 면. 무늬는 실제보다 크게 써서 줄여도 벽돌로 읽힌다.
fn skinned(shape: &Shape, skin: &Texture2D, l: &Lens, kind: usize) {
    /// 무늬 한 장이 덮는 칸.
    const SPAN: f32 = 12.;
    let mut pen = Pen::with(Some(skin.clone()));
    let tint = [
        color_u8!(212, 224, 232, 255),
        color_u8!(255, 236, 226, 255),
        color_u8!(255, 244, 214, 255),
    ][kind];
    for f in shape.faces.iter().filter(|f| l.sees(&f[..])) {
        let (lo, hi) = (f[0].y, f[2].y);
        let left = f[0].x.min(f[3].x);
        let right = f[1].x.max(f[2].x);
        for row in (lo / SPAN) as i32..=(hi / SPAN) as i32 {
            for col in (left / SPAN) as i32..=(right / SPAN) as i32 {
                let base = vec2(col as f32, row as f32) * SPAN;
                let piece = trim(f, base, base + SPAN);
                if piece.len() < 3 {
                    continue;
                }
                let shade = |q: Vec2| {
                    let c = (q - base) / SPAN;
                    let uv = (c * 0.996 + 0.002).clamp(Vec2::ZERO, Vec2::ONE);
                    (uv, l.tone(tint, 1.))
                };
                let skins: Vec<(Vec2, Color)> = piece.iter().map(|&q| shade(q)).collect();
                let put = l.all(&piece);
                pen.face(&put, |q| {
                    skins[put.iter().position(|p| *p == q).unwrap_or(0)]
                });
            }
        }
    }
}
/// 네모 안에 드는 만큼만 남긴다.
fn trim(p: &[Vec2], lo: Vec2, hi: Vec2) -> Vec<Vec2> {
    let mut out = p.to_vec();
    let sides: [(Vec2, f32); 4] = [
        (Vec2::X, lo.x),
        (-Vec2::X, -hi.x),
        (Vec2::Y, lo.y),
        (-Vec2::Y, -hi.y),
    ];
    for (n, d) in sides {
        let old = std::mem::take(&mut out);
        for i in 0..old.len() {
            let (a, b) = (old[i], old[(i + 1) % old.len()]);
            let (u, v) = (a.dot(n) - d, b.dot(n) - d);
            if u >= 0. {
                out.push(a);
            }
            if (u > 0. && v < 0.) || (u < 0. && v > 0.) {
                out.push(a.lerp(b, u / (u - v)));
            }
        }
    }
    out
}
/// 종에 두르는 고리. 거점은 이어진 고리, 화살표가 가리키는 다음 종은 네 토막으로 끊긴 흰 고리다.
#[derive(Copy, Clone, PartialEq)]
enum Ring {
    None,
    Home,
    Next,
}
/// 종. 울렸으면 속이 찼고, 아직이면 비었다.
fn chime(pen: &mut Pen, p: Vec2, r: f32, on: bool, ring: Ring, k: f32) {
    let c = Color { a: k, ..BRASS };
    let night = Color { a: k, ..NIGHT };
    let bell = |g: f32| {
        // 어깨가 둥글고 입이 벌어진 종.
        let half = [
            (0., -1.02),
            (0.3, -0.98),
            (0.52, -0.78),
            (0.6, -0.45),
            (0.64, 0.05),
            (0.76, 0.38),
            (1., 0.62),
        ];
        let mut v: Vec<Vec2> = half.iter().map(|&(x, y)| vec2(x, y)).collect();
        v.extend(half.iter().skip(1).rev().map(|&(x, y)| vec2(-x, y)));
        v.into_iter().map(|q| p + q * (r + g)).collect::<Vec<_>>()
    };
    let fan = |pen: &mut Pen, v: &[Vec2], c: Color| {
        let mid = p + vec2(0., r * 0.1);
        for i in 0..v.len() {
            pen.fill(&[mid, v[i], v[(i + 1) % v.len()]], c);
        }
        pen.stroke(v, true, pen.hair, c);
    };
    fan(pen, &bell(2.6), night);
    pen.shape(
        &bow(p + vec2(0., r * 0.72), Vec2::splat(r * 0.42), 0., TAU),
        night,
    );
    let tongue = bow(p + vec2(0., r * 0.72), Vec2::splat(r * 0.24), 0., TAU);
    pen.shape(&tongue, c);
    if on {
        fan(pen, &bell(0.), c);
    } else {
        fan(pen, &bell(0.), night);
        pen.stroke(&bell(-0.7), true, 1.7, c);
    }
    match ring {
        Ring::None => {}
        Ring::Home => {
            pen.ring(p, r * 1.75, 4.4, night);
            pen.ring(p, r * 1.75, 2., c);
        }
        Ring::Next => {
            for (gap, wide, c) in [(0.2, 5.4, night), (0.28, 2.8, Color { a: k, ..WHITE })] {
                for i in 0..4 {
                    let from = PI * 0.5 * i as f32;
                    let arc = bow(p, Vec2::splat(r * 1.75), from + gap, from + PI * 0.5 - gap);
                    pen.stroke(&arc, false, wide, c);
                }
            }
        }
    }
}
/// 지금 자리. 숨 쉬는 고리로 눈에 먼저 들어온다.
/// 역의 발판과 열린 문은 그 시점의 충돌 지도를 읽는다. 안개 밖과 화면 밖은 그리지 않는다.
fn survey(w: &World, l: &Lens, span: Vec2) {
    use crate::hook::Tile;
    let map = &w.line.map;
    let end = l.from + span;
    let mut pen = Pen::new();
    let edge = l.tone(color_u8!(171, 209, 202, 255), 0.9);
    let stone = l.tone(color_u8!(53, 81, 95, 255), 0.97);
    let beam = l.tone(color_u8!(202, 166, 104, 255), 1.);
    for y in (l.from.y as i32).max(0)..(end.y.ceil() as i32).min(map.h) {
        for x in (l.from.x as i32).max(0)..(end.x.ceil() as i32).min(map.w) {
            let c = Cell(x, y);
            if !w.route.trail.been(c) {
                continue;
            }
            let tile = map.get(c);
            if tile == Tile::Air {
                continue;
            }
            let a = l.at(vec2(x as f32, y as f32));
            let b = a + vec2(l.s, 0.);
            let dy = vec2(0., l.s);
            if tile == Tile::Plank {
                pen.line(a, b, 2.4, beam);
            } else {
                pen.fill(&[a, b, b + dy, a + dy], stone);
                if !map.get(Cell(x, y - 1)).solid() {
                    pen.line(a, b, 2., edge);
                }
            }
        }
    }
}
fn flag(l: &Lens, entry: super::journal::Entry) {
    let mut pen = Pen::new();
    let p = l.at(entry.at());
    let ink = l.tone(
        if entry.done() {
            color_u8!(120, 240, 224, 255)
        } else {
            color_u8!(255, 201, 112, 255)
        },
        1.,
    );
    let edge = l.tone(NIGHT, 1.);
    let flag = [
        vec2(0., -52.),
        vec2(32., -52.),
        vec2(24., -42.),
        vec2(32., -32.),
        vec2(0., -32.),
    ]
    .map(|d| d + p);
    pen.line(p, p - vec2(0., 53.), 7., edge);
    pen.line(p, p - vec2(0., 53.), 3., ink);
    pen.fill(&flag, ink);
    pen.stroke(&flag, true, 3., edge);
    if entry.done() {
        pen.stroke(
            &[vec2(5., -42.), vec2(10., -37.), vec2(19., -47.)].map(|d| p + d),
            false,
            3.,
            edge,
        );
    }
}
fn here(pen: &mut Pen, p: Vec2, r: f32, k: f32) {
    let beat = (get_time() as f32 * 3.).sin() * 0.5 + 0.5;
    let rhomb = |r: f32| [vec2(0., -r), vec2(r, 0.), vec2(0., r), vec2(-r, 0.)].map(|q| p + q);
    pen.ring(
        p,
        r * (1.8 + 0.5 * beat),
        4.,
        Color {
            a: 0.7 * k,
            ..NIGHT
        },
    );
    pen.ring(
        p,
        r * (1.8 + 0.5 * beat),
        1.8,
        Color::new(1., 1., 1., (1. - 0.4 * beat) * k),
    );
    pen.shape(&rhomb(r + 3.), Color { a: k, ..NIGHT });
    pen.shape(&rhomb(r), Color { a: k, ..WHITE });
}
/// 회랑으로 가는 문. 게임에서 문 위에 뜨는 표와 같은 마름모와 꺾쇠라 종과 헷갈리지 않는다.
fn gate(pen: &mut Pen, p: Vec2, r: f32, k: f32) {
    let blue = Color {
        a: k,
        ..color_u8!(120, 190, 255, 255)
    };
    let rhomb = |r: f32| [vec2(0., -r), vec2(r, 0.), vec2(0., r), vec2(-r, 0.)].map(|q| p + q);
    pen.shape(&rhomb(r + 2.6), Color { a: k, ..NIGHT });
    pen.stroke(&rhomb(r), true, 1.9, blue);
    let up = [vec2(-0.36, 0.16), vec2(0., -0.2), vec2(0.36, 0.16)].map(|q| p + q * r);
    pen.stroke(&up, false, 2.2, blue);
}
/// 볼 것이 더 있는 쪽의 가장자리에 꺾쇠를 세운다.
fn more(f: Rect, before: Vec2, after: Vec2, k: f32) {
    let c = f.center();
    let mut pen = Pen::new();
    for (left, at, d) in [
        (before.x, vec2(f.x + 14., c.y), vec2(-1., 0.)),
        (after.x, vec2(f.right() - 14., c.y), vec2(1., 0.)),
        (before.y, vec2(c.x, f.y + 14.), vec2(0., -1.)),
        (after.y, vec2(c.x, f.bottom() - 14.), vec2(0., 1.)),
    ] {
        if left > 0.5 {
            let arm = [d.perp() * 13. - d * 4., d * 5., -d.perp() * 13. - d * 4.].map(|q| at + q);
            pen.stroke(
                &arm,
                false,
                6.,
                Color {
                    a: 0.8 * k,
                    ..NIGHT
                },
            );
            pen.stroke(&arm, false, 2.6, Color { a: k, ..LINE });
        }
    }
}
/// 방향이 밑의 칸을 고르는가. `more`는 아래로 더 볼 것이 남은 칸이다.
fn below(was: bool, up: bool, down: bool, more: f32) -> bool {
    !up && (was || down && more < 0.5)
}
/// 지도 밖이 보이지 않게 가운데를 안으로 당긴다.
fn within(at: Vec2, whole: Vec2, zoom: f32) -> Vec2 {
    let half = whole / zoom * 0.5;
    at.clamp(half, whole - half)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::Stage;
    /// 어디서 열어도 지금 자리는 크게 본 지도 안에 있고, 가까운 종은 함께 들어온다.
    #[test]
    fn a_close_look_holds_me_and_the_next_bell() {
        let whole = vec2(240., 80.);
        let sees = |zoom: f32, at: Vec2, p: Vec2| {
            let half = whole / zoom * 0.5;
            (p - within(at, whole, zoom)).abs().cmple(half).all()
        };
        let bells: Vec<Vec2> = Stage::city().bells.iter().map(|b| b.at / TILE).collect();
        for x in (4..240).step_by(8) {
            for y in (4..80).step_by(4) {
                let me = vec2(x as f32, y as f32);
                for bell in bells.iter().map(|b| Some(*b)).chain([None]) {
                    let (zoom, at) = aim(me, bell, whole);
                    assert!(sees(zoom, at, me), "{me} {bell:?}");
                    let d = bell.map_or(Vec2::ZERO, |b| (b - me).abs());
                    if d.x < 100. && d.y < 34. {
                        assert!(bell.is_none_or(|b| sees(zoom, at, b)), "{me} {bell:?}");
                    }
                }
            }
        }
    }
    /// 종 곁에 한 번 서기만 해도 그 동네의 이름이 지도에 나온다.
    #[test]
    fn standing_by_a_bell_names_its_quarter() {
        for b in Stage::city().bells {
            let mut trail = Trail::default();
            trail.walk(Cell::at(b.at));
            let names = known(&trail, vec2(240., 80.));
            assert!(names[quarter(b.at)], "{}", b.at / TILE);
        }
        assert_eq!(known(&Trail::default(), vec2(240., 80.)), [false; 6]);
        // 거리만 걸어서는 지하를 모른다.
        let mut trail = Trail::default();
        for x in 5..235 {
            trail.walk(Cell(x, 53));
        }
        // 첫 거리의 틈에 떨어져 바닥의 널빤지에 서도 아직 모른다.
        for x in 27..34 {
            trail.walk(Cell(x, 56));
        }
        let names = known(&trail, vec2(240., 80.));
        assert_eq!(names, [true, true, true, true, true, false]);
        trail.walk(Cell(10, 68));
        assert!(known(&trail, vec2(240., 80.))[5]);
    }
    /// 지도의 바닥에 닿기 전에는 아래가 지도를 옮기고, 바닥에서 한 번 더 누르면 밑의 칸으로 간다.
    #[test]
    fn down_from_the_foot_of_the_map_reaches_the_choices() {
        assert!(!below(false, false, true, 12.));
        assert!(!below(false, false, false, 0.));
        assert!(below(false, false, true, 0.));
        assert!(below(true, false, false, 0.));
        assert!(!below(true, true, false, 0.));
    }
    /// 화소가 촘촘한 화면일수록 윤곽을 옅게 그린다.
    #[test]
    fn a_coarse_screen_draws_the_outline_stronger() {
        assert_eq!((faint(0.48), faint(1.44)), (0.4, 0.56));
        assert!(faint(1.) > 0.4 && faint(1.) < 0.56);
    }
}
