use super::*;
pub fn skyline(room: u8) {
    let n = u32::from(room);
    let tint = [
        (37, 66, 86),
        (75, 53, 78),
        (37, 80, 85),
        (75, 56, 49),
        (44, 51, 85),
    ][n.saturating_sub(2) as usize % 5];
    for j in 0..32 {
        let f = 0.45 + j as f32 / 46.;
        draw_rectangle(
            0.,
            j as f32 * 16.,
            960.,
            17.,
            Color::from_rgba(
                (tint.0 as f32 * f) as u8,
                (tint.1 as f32 * f) as u8,
                (tint.2 as f32 * f) as u8,
                255,
            ),
        );
    }
    let moon = 180. + (n * 137 % 600) as f32;
    draw_circle(moon, 182., 57., Color::from_rgba(248, 215, 159, 195));
    draw_circle_lines(moon, 182., 66., 1.5, Color::from_rgba(255, 216, 182, 115));
    for layer in 0..3u32 {
        let shade = Color::from_rgba(
            15 + layer as u8 * 2,
            22 + layer as u8 * 2,
            34 + layer as u8 * 3,
            145 + layer as u8 * 50,
        );
        for i in 0..19u32 {
            let seed = (i * 73 + n * 129 + layer * 47) * (i + 5 + n);
            let x = i as f32 * 56. - (seed % 36) as f32;
            let y = 151. + (seed % 164) as f32 + layer as f32 * 74.;
            draw_rectangle(x, y, 47., 480. - y, shade);
            draw_rectangle(x + 9., y - 12., 29., 12., shade);
            draw_line(x + 23., y - 44., x + 23., y, 2., shade);
            for k in 0..12 {
                if (seed + k * 17) % 7 < 2 {
                    draw_rectangle(
                        x + 7. + (k % 3) as f32 * 13.,
                        y + 8. + (k / 3) as f32 * 16.,
                        4.,
                        7.,
                        Color::from_rgba(242, 181, 101, 115),
                    );
                }
            }
        }
    }
    for x in [50., 839.] {
        let c = Color::from_rgba(10, 18, 31, 210);
        draw_rectangle(x, 0., 16., 480., c);
        draw_line(x, 185., x + 100., 85., 7., c);
        for j in 0..16 {
            draw_rectangle(x - 4., j as f32 * 33., 24., 4., c);
        }
    }
}
pub fn map(w: &World) {
    draw_rectangle(0., 0., 960., 540., Color::from_rgba(8, 14, 25, 241));
    text("FALL CITY    /    DISTRICT 01", 110., 96., 32., WHITE);
    text("PAUSED      P / L3", 650., 96., 20., SKYBLUE);
    if matches!(
        w.route.room,
        route::Room::A | route::Room::B | route::Room::C | route::Room::D | route::Room::E
    ) {
        let pos = [
            (172., 292.),
            (376., 292.),
            (580., 292.),
            (784., 292.),
            (172., 168.),
        ];
        for i in 0..3 {
            if w.visited & (1 << (i + 2)) != 0 {
                draw_line(pos[i].0, 292., pos[i + 1].0, 292., 3., GRAY);
            }
        }
        if w.route.shortcut {
            draw_line(172., 168., 172., 372., 3., GOLD);
            draw_line(172., 372., 784., 372., 3., GOLD);
            draw_line(784., 372., 784., 292., 3., GOLD);
        }
        for (i, (x, y)) in pos.into_iter().enumerate() {
            if i == 4 && !w.route.shortcut {
                continue;
            }
            let seen = w.visited & (1 << (i + 2)) != 0;
            let active = w.route.room as usize == i + 2;
            draw_rectangle(
                x - 75.,
                y - 28.,
                150.,
                56.,
                Color::from_rgba(26, 47, 61, 255),
            );
            draw_rectangle_lines(
                x - 75.,
                y - 28.,
                150.,
                56.,
                if active { 5. } else { 2. },
                if active { GOLD } else { SKYBLUE },
            );
            text(
                if seen {
                    [
                        "A  Landing",
                        "B  Arcade",
                        "C  Relay",
                        "D  Shaft",
                        "E  Balcony",
                    ][i]
                } else {
                    "   ?"
                },
                x - 55.,
                y + 7.,
                21.,
                WHITE,
            );
        }
        text(w.route.hint(), 110., 424., 22., GOLD);
    }
    text(
        "L / RT    Recall 1.5s and replay your strikes.     P / L3    Resume",
        110.,
        474.,
        21.,
        WHITE,
    );
}
