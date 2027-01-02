use super::*;

pub(super) struct Art {
    skyline: Texture2D,
    vista: Texture2D,
    stone: Texture2D,
    iron: Texture2D,
    homes: Texture2D,
    freight: Texture2D,
    desk: Texture2D,
    street: Texture2D,
    gait: Texture2D,
    bare: Texture2D,
}
fn tile(t: &Texture2D, source: Rect, d: Rect, color: Color) {
    draw_texture_ex(
        t,
        d.x,
        d.y,
        color,
        DrawTextureParams {
            source: Some(source),
            dest_size: Some(d.size()),
            ..Default::default()
        },
    );
}
fn cell(t: &Texture2D, index: usize, center: Vec2, size: f32, turn: f32, flip: bool) {
    let cols = t.width() as usize / 192;
    let src = Rect::new(
        (index % cols) as f32 * 192.,
        (index / cols) as f32 * 192.,
        192.,
        192.,
    );
    draw_texture_ex(
        t,
        center.x - size / 2.,
        center.y - size / 2.,
        WHITE,
        DrawTextureParams {
            source: Some(src),
            dest_size: Some(Vec2::splat(size)),
            flip_x: flip,
            rotation: turn,
            ..Default::default()
        },
    );
}
fn ease(x: f32) -> f32 {
    let k = x.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
const PIER: Rect = Rect::new(419., 215., 100., 203.);
const STONE: Rect = Rect::new(419., 3., 598., 90.);
const BEAM: Rect = Rect::new(419., 99., 528., 94.);
const LAMP: Rect = Rect::new(492., 4., 106., 286.);
const COLUMN: Rect = Rect::new(4., 4., 134., 355.);
const RAIL: Rect = Rect::new(608., 4., 349., 146.);
const SHADE: Color = color_u8!(166, 180, 194, 255);
fn camera(view: Rect) {
    let mut c = Camera2D::from_display_rect(view);
    c.zoom.y *= -1.;
    set_camera(&c);
}
impl Art {
    pub(super) fn load() -> Self {
        let png = |b: &[u8]| Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
        Self {
            skyline: png(include_bytes!(
                "../../../../tools/nano_banana/station-runtime.png"
            )),
            vista: png(include_bytes!("../../../../assets/painted/vista.png")),
            stone: png(include_bytes!("../../../../assets/painted/section.png")),
            iron: png(include_bytes!(
                "../../../../tools/nano_banana/opening_environment/station-props-atlas.png"
            )),
            freight: png(include_bytes!("../../../../assets/painted/transfer.png")),
            homes: png(include_bytes!("../../../../assets/painted/courts.png")),
            desk: png(include_bytes!("../../../../assets/painted/opening.png")),
            street: png(include_bytes!("../../../../assets/painted/concourse.png")),
            gait: png(include_bytes!("../../../../assets/hook/promenade.png")),
            bare: png(include_bytes!("../../../../assets/hook/empty-runtime.png")),
        }
    }
    fn distance(&self, eye: Vec2, time: f32, view: Rect) {
        let r = Rect::new;
        let dx = eye.x - 580.;
        let dy = eye.y - 346.;
        // The court is opaque. Avoid shading the sky and mills behind it,
        // keeping the same UV density and the second sky below its sill.
        let houses = 1535.;
        let court_y = 8. + (eye.y - 586.) * 0.19;
        let edge = if view.y >= court_y && view.bottom() <= court_y + 880. {
            houses + 1.
        } else {
            f32::INFINITY
        };
        let x = -365. + dx * 0.79;
        let visible = ((edge - x) / 2600.).clamp(0., 1.);
        let clouds = r(5., 5., 1006. * visible, 334.);
        tile(
            &self.skyline,
            clouds,
            r(x, -175. + dy * 0.68, 2600. * visible, 900.),
            WHITE,
        );
        // The underside of the viaduct opens on a second bank of cloud.
        draw_texture_ex(
            &self.skyline,
            -365. + dx * 0.79,
            724. + dy * 0.68,
            WHITE,
            DrawTextureParams {
                flip_y: true,
                source: Some(clouds),
                dest_size: Some(vec2(2600. * visible, 900.)),
                ..Default::default()
            },
        );
        // The mills and high viaduct move more slowly than the station.
        // Keep the entire drum and its supporting spans in the same projection.
        let mill = 282. + dx * 0.58;
        if mill < edge && mill + 626. > view.x {
            let fraction = ((edge - mill) / 626.).min(1.);
            tile(
                &self.vista,
                r(1., 1., 638. * fraction, 510.),
                r(mill, 112. + dy * 0.52, 626. * fraction, 500.),
                WHITE,
            );
        }
        if view.right() > houses {
            tile(
                &self.homes,
                r(3., 3., 1002., 522.),
                r(houses, court_y, 1670., 880.),
                color_u8!(213, 220, 229, 255),
            );
            // Broad moving shadow from the canopy falls only on the distant court.
            draw_rectangle(houses, court_y, 1670., 880., color_u8!(32, 53, 79, 43));
        }
        let t = (time * 0.4).sin();
        for i in 0..20 {
            let n = i as f32;
            let x = (n * 317. + time * (12. + n % 5.) + t * 18.) % 2530.;
            let y = (n * 117. + time * 21.) % 750.;
            if x < view.x - 5. || x > view.right() + 5. {
                continue;
            }
            draw_ellipse(
                x,
                y,
                3. + (time + n).cos(),
                1.6,
                35. * (n + time).sin(),
                color_u8!(222, 110, 29, 186),
            );
        }
    }
    fn deck(&self) {
        let r = Rect::new;
        // Two clear spans. The stone bearing points line up with the metal caps.
        tile(&self.stone, PIER, r(510., TOP, 96., 410.), WHITE);
        for x in [0., 560.] {
            for offset in [100., 305.] {
                tile(&self.stone, PIER, r(x + offset, TOP, 94., 408.), WHITE);
            }
            tile(&self.stone, STONE, r(x, TOP, 561., 86.), WHITE);
        }
        tile(&self.stone, PIER, r(HIGH - 92., TOP, 92., 440.), WHITE);
        for x in [FOOT, FOOT + 465.] {
            tile(&self.stone, PIER, r(x + 258., QUAY, 96., 254.), SHADE);
            tile(
                &self.stone,
                BEAM,
                r(x, QUAY, 466., 84.),
                color_u8!(222, 213, 201, 255),
            );
        }
        for (x, y) in [(HIGH, TOP), (SECOND, TOP + 120.)] {
            tile(&self.stone, PIER, r(x + 76., y + 76., 74., 348.), SHADE);
            tile(
                &self.stone,
                PIER,
                r(x + RUN * 9., y + RISE * 10., 78., 311.),
                SHADE,
            );
            for n in 0..10 {
                let x = x + n as f32 * RUN;
                let y = y + (n as f32 + 0.5) * RISE;
                tile(
                    &self.stone,
                    r(455. + (n % 3) as f32 * 25., 4., 24., 39.),
                    r(x, y, RUN + 0.4, 39.),
                    WHITE,
                );
            }
        }
        tile(
            &self.stone,
            r(495., 3., 140., 42.),
            r(MID, TOP + 120., SECOND - MID, 42.),
            WHITE,
        );
    }
    fn arcade(&self, w: &Walk, t: f32, view: Rect) {
        let r = Rect::new;
        if view.x < 1132. {
            tile(
                &self.skyline,
                r(4., 348., 600., 377.),
                r(-24., -85., 1156., 536.),
                WHITE,
            );
            tile(
                &self.stone,
                r(3., 3., 408., 453.),
                r(-44., -2., 408., 453.),
                WHITE,
            );
            for x in [854., 938.] {
                tile(&self.iron, RAIL, r(x, TOP - 38., 86., 40.), WHITE);
            }
        }
        if view.right() > 1440. {
            // A covered goods stop on the far side of the open stairs.
            for x in [1535., 2432.] {
                tile(
                    &self.stone,
                    r(523., 214., 102., 165.),
                    r(x - 95., -22., 218., 355.),
                    SHADE,
                );
                tile(
                    &self.iron,
                    COLUMN,
                    r(x - 62., 318., 125., Terrace::floor(x) - 316.),
                    WHITE,
                );
            }
            for x in [1710., 1840., 2310.] {
                tile(&self.iron, RAIL, r(x, QUAY - 53., 131., 55.), SHADE);
            }
            tile(
                &self.iron,
                r(140., 4., 346., 353.),
                r(1535., 162., 218., 222.),
                WHITE,
            );
            draw_line(1922., 172., 2480., 172., 9., color_u8!(52, 50, 48, 255));
            tile(&self.iron, LAMP, r(1690., 172., 40., 108.), WHITE);
        }
        self.deck();
        if view.x < DESK + 90. {
            if w.case != Case::Lost {
                cell(
                    &self.street,
                    12,
                    vec2(DESK - 56., TOP - 37.),
                    90.,
                    0.,
                    false,
                );
            }
            cell(&self.desk, 1, vec2(DESK, TOP - 57.), 117., 0., false);
            if w.case != Case::Returned {
                cell(&self.desk, 4, vec2(DESK - 14., TOP - 66.), 28., -0.35, true);
            } else {
                for k in [-1., 1.] {
                    cell(
                        &self.desk,
                        6,
                        vec2(DESK + 16. * k, TOP - 66.),
                        28.,
                        k * 0.22,
                        k < 0.,
                    );
                }
                cell(&self.desk, 2, vec2(DESK + 42., TOP - 72.), 30., 0., false);
            }
        }
        if view.right() < BAG - 60. {
            return;
        }
        // The hook and haul rope stay attached as the sling settles.
        let y = QUAY - 179. * (1. - ease(w.unloading as f32 / 72.));
        let ink = color_u8!(63, 50, 42, 255);
        draw_line(BAG, 172., BAG, y - 124., 3., ink);
        tile(
            &self.freight,
            r(514., 258., 54., 137.),
            r(BAG - 10., y - 149., 20., 51.),
            WHITE,
        );
        tile(
            &self.freight,
            r(258., 258., 104., 148.),
            r(BAG - 39., y - 108., 78., 111.),
            WHITE,
        );
        if w.case == Case::Lost {
            let flutter = 0.15 * (t * 2.).sin();
            cell(
                &self.desk,
                5,
                vec2(BAG - 33., y - 40.),
                32.,
                0.28 + flutter,
                false,
            );
        }
    }
    fn lift(&self, w: &Walk, view: Rect, alpha: f32) {
        if view.right() < ENTRY || view.x > SHAFT + 120. {
            return;
        }
        let r = Rect::new;
        let navy = color_u8!(37, 50, 60, 255);
        let brass = color_u8!(196, 143, 80, 255);
        let light = color_u8!(255, 226, 155, 255);
        let edge = SHAFT - HALF;
        // The steel walk is thin enough to see the stair descent behind it.
        let span = (edge - ENTRY) / 7.;
        for n in 0..7 {
            let x = ENTRY + n as f32 * span;
            tile(
                &self.iron,
                RAIL,
                r(x, BRIDGE - 42., span + 0.25, 42.),
                SHADE,
            );
        }
        for x in [ENTRY, ENTRY + 350.] {
            tile(&self.stone, BEAM, r(x, BRIDGE, 350., 24.), WHITE);
        }
        for x in [ENTRY, MID, edge - 40.] {
            tile(
                &self.freight,
                r(258., 514., 100., 100.),
                r(x, BRIDGE + 15., 50., 50.),
                WHITE,
            );
            tile(
                &self.iron,
                COLUMN,
                r(x - 16., BRIDGE + 16., 42., Terrace::floor(x) - BRIDGE - 15.),
                SHADE,
            );
        }
        if view.right() < edge - 100. {
            return;
        }
        let y = w.lift.at(alpha);
        // Two fixed guide channels, drum and the moving counterweight.
        for x in [edge, SHAFT + HALF] {
            draw_line(x, 103., x, QUAY, 11., navy);
            draw_line(x - 2., 103., x - 2., QUAY, 2., brass);
        }
        draw_line(edge - 7., 106., SHAFT + HALF + 7., 106., 14., navy);
        let weight = QUAY + BRIDGE - y - 118.;
        for x in [SHAFT - 4., SHAFT + 4.] {
            draw_line(x, 84., x, y - 155., 3., navy);
        }
        draw_line(SHAFT, 84., SHAFT + 96., 84., 3., navy);
        draw_line(SHAFT + 96., 84., SHAFT + 96., weight, 3., navy);
        tile(
            &self.freight,
            r(514., 258., 54., 137.),
            r(SHAFT + 85., weight, 22., 56.),
            WHITE,
        );
        tile(
            &self.freight,
            r(514., 2., 220., 199.),
            r(SHAFT - 49., 30., 98., 89.),
            WHITE,
        );
        let angle = (y - BRIDGE) / 23.;
        let arm = Vec2::from_angle(angle) * 19.;
        draw_line(
            SHAFT - arm.x,
            80. - arm.y,
            SHAFT + arm.x,
            80. + arm.y,
            4.,
            brass,
        );
        draw_circle(SHAFT, 80., 5., light);
        for stop in [BRIDGE, QUAY] {
            let docked = !w.lift.moving() && w.lift.to == stop;
            let x = edge - 36.;
            tile(
                &self.freight,
                r(514., 514., 50., 93.),
                r(x - 15., stop - 56., 30., 56.),
                WHITE,
            );
            draw_circle(x, stop - 36., 6., if docked { light } else { brass });
            if stop == BRIDGE && !docked {
                draw_line(edge - 3., stop - 40., edge - 3., stop, 6., brass);
            }
        }
        tile(
            &self.freight,
            r(258., 2., 216., 250.),
            r(edge, y - 167., 160., 185.),
            WHITE,
        );
        draw_line(edge, y, SHAFT + HALF, y, 3., light);
    }
    pub(super) fn draw(&self, w: &Walk, panel: &Panel, width: f32, alpha: f32) {
        let time = (w.tick as f32 + alpha) / 60.;
        let eye = w.lens.seen(alpha);
        let tall = width * screen_height() / screen_width();
        let view = Rect::new(eye.x - width / 2., eye.y - tall / 2., width, tall);
        clear_background(color_u8!(180, 208, 239, 255));
        camera(view);
        self.distance(eye, time, view);
        // Daylight reaches the pavement before the far tower emerges.
        if time < 3.8 {
            draw_rectangle(
                view.x,
                view.y,
                width,
                tall,
                Color::new(0.93, 0.955, 0.99, 1. - ease((time - 0.7) / 3.1)),
            );
        }
        self.arcade(w, time, view);
        self.lift(w, view, alpha);
        let foot = w.was.lerp(w.feet(), alpha);
        // Mist lifts from the ground up, independently of the lens.
        if time < 3.25 {
            let opacity = |y: f32| {
                Color::new(
                    0.88,
                    0.932,
                    0.97,
                    1. - ease((time - 0.20 - 1.4 * (1. - y)) / 1.65),
                )
            };
            let mut mesh = Mesh {
                vertices: Vec::with_capacity(18),
                indices: Vec::with_capacity(48),
                texture: None,
            };
            for strip in 0..=8 {
                let k = f32::from(strip) / 8.;
                for x in [view.x, view.right()] {
                    mesh.vertices
                        .push(Vertex::new(x, view.y + k * tall, 0., 0., 0., opacity(k)));
                }
                let j = strip * 2;
                if strip < 8 {
                    mesh.indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
                }
            }
            draw_mesh(&mesh);
        }
        if w.hero.grounded {
            draw_ellipse(foot.x, foot.y, 21., 3., 0., color_u8!(43, 23, 21, 122));
        }
        let distance = w.stride - (1. - alpha) * w.advance;
        let (gait, i) = w.pose(distance);
        // The slope belongs to the controller. The soles follow the tread
        // centres, reversing their order on the way up. Never on the bridge.
        let tread = [HIGH, SECOND].into_iter().find(|&start| {
            w.hero.grounded && foot.y > BRIDGE + 1. && (start..start + 10. * RUN).contains(&foot.x)
        });
        let (gait, i, dy) = if let Some(start) = tread {
            let down = w.hero.face > 0.;
            let step = (foot.x - start) / RUN;
            let sample = (if down { step } else { 10. - step }) * 6.;
            let index = sample.round() as usize % 12;
            let residual = (sample.round() - sample) * RISE / 6. * w.hero.face;
            (true, if down { 68 + index } else { 80 + index }, residual)
        } else {
            (gait, i, 0.)
        };
        // Counter the small residual motion inside a contact cell only.
        let plant = if gait && i < 56 {
            let (count, step, contact) = if i < 24 {
                (24., 2.5, true)
            } else {
                (32., 3.75, (i - 24) % 16 < 10)
            };
            let sample = distance * count;
            if contact {
                (sample.round() - sample) * step * SCALE * 0.55 * w.hero.face
            } else {
                0.
            }
        } else {
            0.
        };
        let flip = if w.pivot > 4 && tread.is_none() {
            w.hero.face > 0.
        } else {
            w.hero.face < 0.
        };
        cell(
            if gait { &self.gait } else { &self.bare },
            i,
            foot + vec2(plant, dy - 55. * SCALE),
            192. * SCALE,
            0.,
            flip,
        );
        let h = 540_f32.max(960. * screen_height() / screen_width());
        camera(Rect::new(0., (540. - h) / 2., panel.width, h));
        if screen_width() < screen_height() {
            panel.promenade_label("가로로 돌려 주세요", vec2(panel.width / 2., 270.), 32);
            set_default_camera();
            return;
        }
        if time > 0.85 {
            panel.promenade_controls();
        }
        let age = (w.tick - w.since) as f32;
        if w.slip {
            let mid = panel.width / 2.;
            draw_rectangle(mid - 225., 28., 450., 86., color_u8!(19, 35, 48, 235));
            cell(&self.desk, 5, vec2(mid - 162., 71.), 72., -0.15, true);
            panel.promenade_label(
                "분실물    ·    꽃무늬 파란 장갑 한 짝",
                vec2(mid + 38., 55.),
                22,
            );
            panel.promenade_label("오른쪽 계단 아래 하역장", vec2(mid + 38., 87.), 22);
        } else if w.case == Case::Found || w.case == Case::Returned && age < 240. {
            let mid = panel.width / 2.;
            let found = w.case == Case::Found;
            let text = if found {
                "파란 장갑 한 짝    ·    유실물 창구"
            } else {
                "같은 꽃무늬    ·    인도 완료"
            };
            draw_rectangle(mid - 225., 28., 450., 86., color_u8!(19, 35, 48, 235));
            for side in if found { &[1.][..] } else { &[-1., 1.][..] } {
                let open = age >= 20.;
                cell(
                    &self.desk,
                    if open {
                        6
                    } else if *side < 0. {
                        4
                    } else {
                        5
                    },
                    vec2(mid - 152. + (side - 1.) * 20., 71.),
                    72.,
                    *side * 0.15,
                    *side < 0.,
                );
            }
            panel.promenade_label(text, vec2(mid + 50., 71.), 23);
        }
        set_default_camera();
    }
}
