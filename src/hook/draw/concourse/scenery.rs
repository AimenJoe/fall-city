use super::*;

pub(super) struct Art {
    motion: [Texture2D; 7],
    skyline: Texture2D,
    vista: Texture2D,
    stone: Texture2D,
    iron: Texture2D,
    homes: Texture2D,
    freight: Texture2D,
    hall: Texture2D,
    train: Texture2D,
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
// Right-facing common CELs. Hand offsets are authored relative to the
// boot pivot, not the centre of the 192px cell. A stopped pull holds phase.
fn haul(w: &Walk) -> (usize, f32, Vec2) {
    let force = w.strain as f32 / 8.;
    let stroke = (w.pull * 3.).fract();
    let (i, x, y) = if force < 0.25 || stroke < 0.2 {
        (94, 36., -47.)
    } else if stroke < 0.48 {
        (97, 24., -40.)
    } else if stroke < 0.78 {
        (88, 20., -40.)
    } else {
        (76, 10., -46.)
    };
    (i, -force * (0.09 + 0.16 * stroke), vec2(x, y))
}
impl Art {
    pub(super) fn load() -> Self {
        let png = |b: &[u8]| Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
        Self {
            motion: [
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/page0.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/page1.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/stop.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/run.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/jump-forward-gemini.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/motion_gif_review/selected/breathing.png"
                )),
                png(include_bytes!(
                    "../../../../tools/nano_banana/stride_v1/landing.png"
                )),
            ],
            skyline: png(include_bytes!(
                "../../../../tools/nano_banana/station-runtime.png"
            )),
            vista: png(include_bytes!("../../../../assets/painted/vista.png")),
            stone: png(include_bytes!("../../../../assets/painted/section.png")),
            iron: png(include_bytes!(
                "../../../../tools/nano_banana/opening_environment/station-props-atlas.png"
            )),
            freight: png(include_bytes!("../../../../assets/painted/transfer.png")),
            hall: png(include_bytes!("../../../../assets/painted/market-hall.png")),
            train: png(include_bytes!("../../../../assets/express.png")),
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
        let court_y = (30. + (eye.y - 586.) * 0.46).max(view.bottom() - 880.);
        let edge = if view.y >= court_y && view.bottom() <= court_y + 880. {
            houses + 1.
        } else {
            f32::INFINITY
        };
        if view.x < houses {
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
        }
        if view.right() > 3205. {
            tile(
                &self.hall,
                r(3., 3., 1002., 474.),
                r(3205., 218_f32.min(view.y), 2240., 1060.),
                SHADE,
            );
        }
        if view.right() > houses && view.x < 3205. {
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
    fn deck(&self, view: Rect) {
        let r = Rect::new;
        // The stone bearing points line up with the metal caps.

        for (left, right, y, stone) in [
            (0., HIGH, TOP, true),
            (FOOT, THIRD, QUAY, false),
            (FOURTH + FLIGHT, CHUTE, LOWER, false),
            (CHUTE + FLIGHT, EAST, SIDING, false),
        ] {
            if right < view.x || left > view.right() {
                continue;
            }
            let n = ((right - left) / 530.).round();
            let width = (right - left) / n;
            for i in 0..n as usize {
                let x = left + i as f32 * width;
                tile(&self.stone, PIER, r(x + 48., y, 95., 410.), SHADE);
                tile(
                    &self.stone,
                    if stone { STONE } else { BEAM },
                    r(x, y, width + 1., 79.),
                    if stone { WHITE } else { SHADE },
                );
            }
        }
        for (left, right, y) in LANDINGS {
            if right < view.x || left > view.right() {
                continue;
            }
            tile(&self.stone, BEAM, r(left, y, right - left, 17.), WHITE);
            for x in [left + 18., right - 44.] {
                tile(
                    &self.iron,
                    COLUMN,
                    r(x, y + 15., 29., Terrace::floor(x) - y - 15.),
                    SHADE,
                );
            }
        }
        for x in FLIGHTS {
            if x + FLIGHT + 80. < view.x || x > view.right() {
                continue;
            }
            let y = Terrace::floor(x);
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
        for (x, end) in [(HIGH + FLIGHT, SECOND), (THIRD + FLIGHT, FOURTH)] {
            if end < view.x || x > view.right() {
                continue;
            }
            tile(
                &self.stone,
                r(495., 3., 140., 42.),
                r(x, Terrace::floor(x), end - x, 42.),
                WHITE,
            );
        }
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
        for x in [1535., 3205.] {
            if view.x < x + 200. && view.right() > x - 90. {
                let y = Terrace::floor(x);
                tile(&self.iron, COLUMN, r(x - 60., y - 485., 138., 488.), WHITE);
                tile(
                    &self.iron,
                    r(140., 4., 346., 353.),
                    r(x, y - 476., 210., 214.),
                    WHITE,
                );
                tile(&self.iron, LAMP, r(x + 55., y - 381., 40., 108.), WHITE);
            }
        }
        if view.x < DESK + 310. && view.right() > DESK - 210. {
            cell(
                &self.street,
                14,
                vec2(DESK - 114., TOP - 84.),
                202.,
                0.,
                false,
            );
            cell(&self.desk, 0, vec2(DESK + 48., TOP - 85.), 174., 0., false);
            cell(&self.desk, 1, vec2(DESK, TOP - 62.), 143., 0., false);
            if w.case == Case::Laundry && w.age() < 54 {
                let rise = ((w.age() as f32 - 13.).abs() / 13.).min(1.);
                crate::view::stamp(vec2(DESK - 40., TOP - 98. - rise * 36.));
            }
            if w.case == Case::Counter || (w.case == Case::Laundry && w.age() < 72) {
                let k = if w.case == Case::Counter {
                    0.
                } else {
                    ease((w.age() as f32 - 16.) / 56.)
                };
                let at = vec2(DESK + 109. - 223. * k, TOP - 39. - 16. * k);
                cell(&self.street, 12, at, 92. * (1. - k * k), 0., true);
                for side in [-1., 1.] {
                    let p = if w.case == Case::Counter && side < 0. {
                        vec2(DESK - 20., TOP - 82.)
                    } else {
                        at + vec2(side * 14., -5.)
                    };
                    cell(
                        &self.desk,
                        if side < 0. { 5 } else { 4 },
                        p,
                        28. * (1. - k),
                        0.,
                        false,
                    );
                }
            }
        }
        if view.right() > ROPE - 250. && view.x < ROPE + 370. {
            self.court(w, t, view);
        }
        if view.right() > TRAIN - 260. {
            self.station(w, t);
        }
        self.deck(view);
        if view.x < ROPE + 390. && view.right() > ROPE + 190. {
            let shift = crate::view::threshold::brake_shift(w.pull, 0.);
            let x = ROPE + 290. - shift;
            tile(&self.stone, BEAM, r(x - 86., QUAY, 172., 35.), WHITE);
            for off in [-36., -12., 12., 36.] {
                draw_circle(x + off, QUAY + 15., 6., DARKBROWN);
                draw_circle(x + off, QUAY + 14., 3., BEIGE);
            }
        }
    }
    fn court(&self, w: &Walk, t: f32, mut view: Rect) {
        use crate::opening::{CUT, DOWN, DRAG, SCARF};
        use crate::view::threshold::*;
        let dx = ROPE - SCARF;
        view.x -= dx;
        camera(view);
        let age = match w.case {
            Case::Collapse => w.age() as f32,
            Case::Missing | Case::Filed => 200.,
            _ => 0.,
        };
        let fall = ((age - CUT as f32) / (DOWN - CUT) as f32).clamp(0., 1.);
        let center = vec2(SCARF + 125. - DRAG * w.pull, QUAY - 105.) + descent(fall);
        let window = center - vec2(52., 34.);
        let post = vec2(SCARF - 192., QUAY - 133.);
        let edge = color_u8!(49, 37, 38, 255);
        draw_line(post.x, post.y, post.x, QUAY, 7., edge);
        delay(post + vec2(18., -24.), if age < 60. { 1 } else { 2 });
        if fall > 0. {
            unsafe { get_internal_gl() }.quad_gl.scissor(Some((
                0,
                0,
                screen_width() as i32,
                ((QUAY - view.y) / view.h * screen_height()).ceil() as i32,
            )));
        }
        if center.y - 162. < QUAY {
            // A second bay and a shared gallery move with the laundry, not
            // with the distant court or the station retaining post.
            let r = Rect::new;
            tile(
                &self.homes,
                r(155., 235., 142., 152.),
                r(center.x - 211., center.y - 108., 145., 156.),
                WHITE,
            );
            tile(
                &self.stone,
                BEAM,
                r(center.x - 213., center.y + 43., 296., 44.),
                WHITE,
            );
            tile(
                &self.iron,
                RAIL,
                r(center.x - 202., center.y - 2., 124., 49.),
                WHITE,
            );
            tile(
                &self.skyline,
                r(612., 766., 84., 87.),
                r(center.x - 166., center.y + 70., 47., 48.),
                SHADE,
            );
            tile(
                &self.skyline,
                r(612., 766., 84., 87.),
                r(center.x + 25., center.y + 70., 47., 48.),
                SHADE,
            );
            draw_line(
                center.x + 58.,
                center.y - 44.,
                center.x + 82.,
                center.y - 44.,
                12.,
                edge,
            );
            keeper(
                center + vec2(-4., 14.),
                t * 60.,
                w.pull,
                fall,
                w.case != Case::Counter,
            );
        }
        let released = ease((w.catch as f32 - 16.) / 20.);
        load_line(
            QUAY,
            w.pull,
            age,
            fall,
            (released, matches!(w.catch,5..=9|14..=18|25..=36)),
        );
        if fall > 0. {
            unsafe { get_internal_gl() }.quad_gl.scissor(None);
        }
        let snag = post + vec2(90., 112.);
        let loose = ease((age - CUT as f32) / 24.);
        let hand = match w.case {
            Case::Pull | Case::Collapse => {
                let (_, turn, grip) = haul(w);
                let hand = w
                    .was
                    .lerp(w.feet(), (t * 60. - w.tick as f32).clamp(0., 1.))
                    - vec2(dx, 0.)
                    + Vec2::from_angle(turn).rotate(grip) * SCALE;
                if w.case == Case::Pull {
                    hand
                } else {
                    hand.lerp(snag, ease(age / 16.))
                }
            }
            Case::Laundry => window.lerp(
                vec2(SCARF, QUAY - 95.),
                ease((w.feet().x - ROPE + 400.) / 255.).max(ease(w.age() as f32 / 65. - 12.)),
            ),
            _ => post.lerp(window, 0.55) + vec2(0., 17.),
        }
        .lerp(snag, loose);
        for (a, b) in [(post, hand), (hand, window)] {
            if b.y <= QUAY {
                draw_line(a.x, a.y, b.x, b.y, 2., BEIGE);
            }
        }
        if matches!(w.case, Case::Laundry | Case::Pull | Case::Collapse) {
            scarf(
                if w.case == Case::Collapse {
                    let boot = w.feet() - vec2(dx, 0.);
                    (boot + vec2(36., -47.) * SCALE).lerp(boot + w.collar(), ease(age / 16.))
                } else {
                    hand
                },
                3. * t.sin(),
            );
        }
        washing((window + vec2(0., 65.)).lerp(snag, loose), t * 60.);
        view.x += dx;
        camera(view);
    }
    fn station(&self, w: &Walk, t: f32) {
        let r = Rect::new;
        let age = w.train as f32 * (136. / ARRIVAL as f32);
        if age > 0. && age < 160. {
            for i in 0..3 {
                let y = LOWER + 30. - age * 10. + i as f32 * 265.;
                draw_texture_ex(
                    &self.train,
                    TRAIN - 50.,
                    y,
                    WHITE,
                    DrawTextureParams {
                        source: Some(r(if i == 0 { 0. } else { 280. }, 0., 280., 128.)),
                        dest_size: Some(vec2(265., 121.)),
                        rotation: -std::f32::consts::FRAC_PI_2,
                        pivot: Some(vec2(TRAIN - 50., y)),
                        ..Default::default()
                    },
                );
            }
        }
        for x in [TRAIN - 60., TRAIN + 76.] {
            tile(&self.iron, COLUMN, r(x, LOWER - 454., 40., 455.), SHADE);
        }
        // The end of the line rises with the rear axle. At the rim the pin
        // comes free; the ticket and cuff settle together outside the actor.
        if age >= 74. {
            let k = ease((age - 99.) / 37.);
            let axle = (LOWER + 30. - age.min(99.) * 10. + 510.).min(LOWER - 32.);
            // Both ends catch on the guide posts above helmet height.
            // Leave the two white stitches clear of the paper on the same cord.
            let left = vec2(TRAIN - 40., LOWER - 149.);
            let right = vec2(TRAIN + 96., LOWER - 156.);
            let loop_at = vec2(
                TRAIN + 28. + (1. - k) * 13. * (t * 6.).sin(),
                axle + (LOWER - 122. - axle) * k,
            );
            for pin in [left, right] {
                draw_line(pin.x, pin.y, loop_at.x, loop_at.y, 2.5, BEIGE);
            }
            crate::view::threshold::washing(left.lerp(loop_at, 0.23), t * 60.);
            let p = loop_at.lerp(right, 0.41) + vec2(0., 10.);
            cell(
                &self.street,
                17,
                p,
                66.,
                0.3 * (t * 6.).sin() * (1. - k),
                false,
            );
        }
        for (x, y) in [(MOUTH, LOWER), (ARCH, SIDING - 112.)] {
            cell(&self.street, 14, vec2(x, y - 76.), 182., 0., false);
            tile(&self.iron, LAMP, r(x - 63., y - 151., 21., 58.), WHITE);
        }
        // Laundry above the goods line: the same two stitches and the account
        // book can be read without collecting the slip at the station.
        let stall = vec2(WAYBILL, MARKET);
        for x in [WAYBILL - 108., WAYBILL + 104.] {
            draw_line(x, MARKET - 162., x, MARKET, 6., DARKBROWN);
        }
        cell(&self.street, 5, stall - vec2(0., 144.), 230., 0., false);
        // Visible half-widths (62, 109, 40) leave 16–17 units. The feet of the rack end at row 172.
        cell(&self.street, 0, stall - vec2(187., 107.), 131., 0., false);
        cell(&self.street, 2, stall + vec2(166., -44.), 111., 0., false);
        cell(&self.street, 11, stall + vec2(56., -43.), 101., 0., true);
        cell(&self.street, 6, stall - vec2(46., 38.), 116., 0., false);
        cell(&self.street, 17, stall - vec2(45., 78.), 54., -0.1, false);
        crate::view::threshold::washing(stall - vec2(100., 66.), t * 60.);
        // Empty car on the return side of the sheave. The station end
        // remains anchored; the opposite end lies in the mechanic's hand.
        let steel = color_u8!(31, 40, 50, 255);
        let run = |a: Vec2, b: Vec2| {
            for (width, ink) in [(10., steel), (6., BROWN), (2., BEIGE)] {
                draw_line(a.x, a.y, b.x, b.y, width, ink);
            }
        };
        let block = vec2(4510., MARKET + 95.);
        let hand = vec2(SPLICER + 51., SIDING - 58.);
        let shoe = vec2(SPLICER - 47., SIDING - 82.);
        let cut = w.case >= Case::Missing;
        run(block, shoe);
        run(hand, vec2(4830., SIDING - 133.));
        if !cut {
            run(shoe, hand);
        } else {
            for d in [-5., 0., 5.] {
                draw_line(shoe.x, shoe.y, shoe.x + 13., shoe.y + d, 2., BEIGE);
                draw_line(hand.x, hand.y, hand.x - 12., hand.y + d, 2., BEIGE);
            }
        }
        tile(
            &self.freight,
            r(514., 258., 54., 137.),
            r(4496., MARKET + 27., 28., 76.),
            WHITE,
        );
        cell(&self.street, 13, vec2(4370., SIDING - 24.), 148., 0., false);
        cell(
            &self.street,
            10,
            vec2(SPLICER + 65., SIDING - 47.),
            102.,
            0.,
            false,
        );
        let rack = vec2(4310. + (t * 0.67).sin() * 128., MARKET + 36.);
        draw_line(4160., rack.y, 4460., rack.y, 6., steel);
        draw_line(rack.x, rack.y, rack.x, rack.y + 52., 4., BROWN);
        tile(
            &self.freight,
            r(258., 258., 104., 148.),
            r(rack.x - 34., rack.y + 44., 68., 98.),
            WHITE,
        );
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
        if w.case == Case::Missing || w.case >= Case::Filed && view.x < DESK + 150. {
            let x = if w.case == Case::Missing {
                w.naru()
            } else {
                DESK + 88.
            };
            let jog = if x > DESK + 88. {
                (time * 17.).sin().abs() * 6.
            } else {
                0.
            };
            draw_texture_ex(
                &panel.courier,
                x - 48.,
                Terrace::floor(x) - 82. - jog,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(96., 96.)),
                    flip_x: true,
                    ..Default::default()
                },
            );
        }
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
        // The slope belongs to the controller. The soles follow the tread
        // centres, reversing their order on the way up. Never on the bridge.
        let tread = FLIGHTS.into_iter().find(|&start| {
            w.hero.grounded
                && (start..start + FLIGHT).contains(&foot.x)
                && (Terrace::floor(foot.x) - foot.y).abs() < 1.
        });
        let stairs = tread.map(|start| {
            let down = w.hero.face > 0.;
            let step = (foot.x - start) / RUN;
            let sample = (if down { step } else { 10. - step }) * 6.;
            let index = sample.round() as usize % 12;
            let residual = (sample.round() - sample) * RISE / 6. * w.hero.face;
            (if down { 68 + index } else { 80 + index }, residual)
        });
        if w.case >= Case::Missing && !(w.case == Case::Missing && w.age() == 0) {
            w.scarf.draw(foot, foot + w.collar(), alpha, WHITE);
        }
        if w.case == Case::Pull || (w.case == Case::Collapse && w.age() < 16) {
            let (index, angle, _) = haul(w);
            cell(
                &self.bare,
                index,
                foot + Vec2::from_angle(angle).rotate(vec2(0., -55. * SCALE)),
                192. * SCALE,
                angle,
                false,
            );
        } else if let Some((i, dy)) = stairs {
            cell(
                &self.gait,
                i,
                foot + vec2(0., dy - 55. * SCALE),
                192. * SCALE,
                0.,
                w.hero.face < 0.,
            );
        } else {
            w.stride.draw(&self.motion, foot, w);
        }
        if w.portal > 0 {
            draw_rectangle(
                view.x,
                view.y,
                view.w,
                view.h,
                Color::new(0.04, 0.09, 0.14, 1. - w.portal.abs_diff(10) as f32 / 10.),
            );
        }
        let h = 540_f32.max(960. * screen_height() / screen_width());
        camera(Rect::new(0., (540. - h) / 2., panel.width, h));
        if screen_width() < screen_height() {
            panel.promenade_label("가로로 돌려 주세요", vec2(panel.width / 2., 270.), 32);
            set_default_camera();
            return;
        }
        if panel.report.open {
            panel.draw_report();
        } else if time > 0.85 {
            panel.promenade_controls();
        }
        if !panel.report.open {
            let text = match w.case {
                Case::Counter if foot.x > DESK + 140. => "왼쪽 계단 위 · 유실물 창구",
                Case::Laundry if foot.x > ROPE + 95. => "왼쪽 수거대 · 내 목도리",
                Case::Laundry if foot.x < ROPE - 360. && w.age() > 70 => {
                    "아래층 수거대 · 내 목도리"
                }
                Case::Pull if w.hero.vx == 0. => {
                    if panel.touch {
                        "왼쪽 원을 왼쪽으로 밀어 당기기"
                    } else {
                        "A 또는 왼쪽 방향키로 당기기"
                    }
                }
                Case::Missing if w.naru() <= DESK + 94. && foot.x > DESK + 120. => {
                    "나루가 창구에서 기다린다."
                }
                Case::Filed if foot.x < ROPE && w.age() < 240 => "나루가 알아본 노란 소매",
                Case::Filed
                    if w.read.is_some_and(|read| w.tick - read < 270)
                        && (foot.x - TRAIN).abs() <= 114. =>
                {
                    "월면 정비구행 · 도보 환승"
                }
                _ => "",
            };
            if !text.is_empty() {
                let mid = panel.width / 2.;
                draw_rectangle(mid - 193., 25., 386., 48., color_u8!(14, 31, 48, 211));
                panel.promenade_label(text, vec2(mid, 49.), 22);
            }
        }
        set_default_camera();
    }
}
