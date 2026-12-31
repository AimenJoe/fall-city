//! 도달 가능성은 움직임 시험에서, 길이 바뀌는 위치와 사건의 유무는 런타임 지형에서 검사한다.
use crate::{
    hook::{Cell, Tile, TILE},
    station::{chime, Chapter::*, Place},
    world::World,
};
use macroquad::math::vec2;
use std::{collections::BTreeMap, fmt::Write};

fn point(w: &World) -> Option<&'static str> {
    if w.at_guest() {
        return Some("창구");
    }
    if w.by_mechanic() {
        return Some("올");
    }
    if w.at_device() {
        return Some("집수장");
    }
    if w.press_lever() {
        return Some("손잡이");
    }
    Some(match w.place()? {
        Place::Press => "인쇄실",
        Place::Attic => "다락",
        Place::Ledger => "장부",
        Place::Fold => "지도",
        Place::Trap => "입구",
        Place::Bridge => "화물 다리",
        Place::Letters => "대조",
    })
}

#[test]
fn station_map() {
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 1650" width="1080" height="1650" font-family="sans-serif" font-size="20" fill="#f5f3e7">
<rect width="1080" height="1650" fill="#0c1925"/>
<text x="35" y="48" font-size="30">중앙역  /  첫 방문과 귀환</text>
<text x="35" y="85" fill="#88e0cb">민트선은 통과 발판 · 황색은 현장 반응 위치 · 같은 열은 같은 가로 좌표</text>"##,
    );
    for (i, (name, ch, ticket, chart, expected)) in [
        ("첫 도착", Search, false, false, &["창구"][..]),
        ("신고를 들은 뒤", Filed, false, false, &["올"]),
        (
            "시장 종",
            Dodge,
            false,
            false,
            &["다락", "입구", "인쇄실", "손잡이", "장부", "지도"],
        ),
        (
            "인쇄실 먼저",
            Dodge,
            true,
            false,
            &["다락", "인쇄실", "장부", "지도"],
        ),
        (
            "다락 먼저",
            Dodge,
            false,
            true,
            &["다락", "입구", "인쇄실", "손잡이", "장부", "지도"],
        ),
        (
            "두 단서를 대조",
            Echo,
            true,
            true,
            &["다락", "인쇄실", "대조", "장부", "지도"],
        ),
        (
            "문지기 뒤 귀환",
            Hook,
            true,
            true,
            &[
                "다락",
                "인쇄실",
                "대조",
                "장부",
                "지도",
                "화물 다리",
                "집수장",
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = World::arrival();
        w.route.chapter = ch;
        w.route.news = 0;
        w.route.slipped = ch >= Dodge;
        w.route.bell = (ch >= Dodge).then(chime);
        w.route.finds.ticket = ticket;
        w.route.finds.chart = chart;
        w.route.shortcut = ticket || chart;
        w.route.gate = ch >= Echo;
        w.route.lent = w.route.gate;
        w.route.boss = ch == Hook;
        if ch == Hook {
            w.enter(crate::route::Room::City, 0.);
        } else {
            w.station();
        }
        assert_eq!(w.route.permits(4), ch == Hook);
        assert!(!w.route.permits(3));
        w.player.grounded = true;
        let (lo, hi) = match ch {
            Search => (32, 56),
            Hook => (44, 73),
            _ => (45, 59),
        };
        let y0 = match i {
            0 => 140,
            6 => 1250,
            _ => 410 + 168 * (i - 1),
        };
        writeln!(
            svg,
            r##"<g transform="translate(35 {y0})"><text fill="#90d3fa">{:02}   {name}</text>"##,
            i + 1
        )
        .unwrap();
        let mut found = BTreeMap::new();
        for y in lo..hi {
            for x in 0..82 {
                let t = w.line.map.get(Cell(x, y));
                if t == Tile::Air {
                    continue;
                }
                let (left, top) = (12 * x, 18 + 9 * (y - lo));
                let (color, h) = if t == Tile::Plank {
                    ("#70dac0", 3)
                } else {
                    ("#345267", 9)
                };
                writeln!(
                    svg,
                    r#"<rect x="{left}" y="{top}" width="12" height="{h}" fill="{color}"/>"#
                )
                .unwrap();
                if (1..=2).any(|dy| w.line.map.get(Cell(x, y - dy)).blocks()) {
                    continue;
                }
                w.stand(vec2((x as f32 + 0.5) * TILE, y as f32 * TILE));
                if let Some(id) = point(&w) {
                    found.entry(id).or_insert((left + 6, top - 5));
                }
            }
        }
        assert_eq!(found.len(), expected.len(), "{name} {found:?}");
        for (k, id) in expected.iter().enumerate() {
            let (x, y) = found.remove(id).unwrap_or_else(|| panic!("{name} {id}"));
            let y2 = if k % 2 == 0 { y - 28 } else { y + 40 };
            let tx = x.max(40);
            writeln!(svg,r##"<path d="M{x} {y}L{tx} {y2}" stroke="#ffc373"/><circle cx="{x}" cy="{y}" r="5" fill="#ffc373"/><text x="{tx}" y="{}" text-anchor="middle" fill="#ffcf89" stroke="#0c1925" stroke-width="4" paint-order="stroke">{id}</text>"##,y2+6).unwrap();
        }
        svg.push_str("</g>\n");
    }
    svg.push_str("</svg>\n");
    if let Some(path) = std::env::var_os("STATION_SVG") {
        std::fs::write(path, svg).unwrap();
    }
}
