//! 수첩은 지도에 찍힌 사건을 한 건씩 읽는다. 진행도와 페이지 순서를 저장하지 않는다.
use crate::{
    hook::TILE,
    opening::{Claim, BASKET, DESK, SCARF},
    station::{Chapter, SENSOR},
    world::World,
};
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entry {
    Glove,
    Home,
    Ticket,
    Chart,
    Gate,
    Drain,
    Spring,
    Mirror,
    Tag,
    Parcel,
    Transfer,
    Pickup,
    Missing,
    Blue,
    Pair,
}

impl Entry {
    pub fn index(self) -> usize {
        match self {
            Self::Missing | Self::Blue | Self::Pair => Self::Glove as usize,
            _ => self as usize,
        }
    }
    pub fn at(self) -> Vec2 {
        let foot = match self {
            Self::Glove | Self::Pair | Self::Blue => vec2(DESK, 2160.),
            Self::Missing => vec2(BASKET - 50., crate::opening::DOCK),
            Self::Home | Self::Pickup => vec2(SCARF, crate::opening::GALLERY),
            Self::Transfer => vec2(crate::station::KNOT.mid(), 2080.),
            Self::Ticket => crate::station::PRESS,
            Self::Chart => vec2(1300., 1960.),
            Self::Drain => crate::station::pump::WEIGHT.mid(),
            Self::Mirror | Self::Tag => vec2(crate::station::east::WINCH, 2800.),
            Self::Parcel => vec2(crate::station::east::BOX_X, 2840.),
            Self::Spring => crate::station::pump::DEVICE,
            Self::Gate => vec2(SENSOR.mid(), 2160.),
        };
        foot / TILE
    }
    pub fn done(self) -> bool {
        !matches!(
            self,
            Self::Home | Self::Pickup | Self::Missing | Self::Blue | Self::Pair
        )
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Book {
    // 지도 화면의 읽기 전용 스냅샷. 미발견 사건은 페이지 자체가 없다.
    entries: [Option<Entry>; 11],
    pub page: Option<usize>,
    evidence: [bool; 2],
    signal_deck: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Record {
    Report,
    Ledger,
    Fold,
}

impl Book {
    pub fn records(self) -> impl Iterator<Item = Record> {
        use Record::*;
        let [ledger, fold] = self.evidence;
        [Some(Report), ledger.then_some(Ledger), fold.then_some(Fold)]
            .into_iter()
            .flatten()
            .filter(move |_| self.current() == Some(Entry::Home))
    }

    pub fn of(w: &World) -> Self {
        use crate::station::east::East;
        use Entry::*;
        let r = &w.route;
        if !r.continuous || !r.room.open() {
            return Self::default();
        }
        let glove = if r.chapter > Chapter::Search {
            Some(Glove)
        } else {
            match r.opening.claim {
                Claim::None => None,
                Claim::Asked => Some(Missing),
                Claim::Found => Some(Blue),
                Claim::Paired => Some(Pair),
                Claim::Returned => Some(Glove),
            }
        };
        let report = w.report_filed();
        Self {
            entries: [
                glove,
                if report {
                    Some(Home)
                } else if r.chapter == Chapter::Search
                    && r.opening.beat == crate::opening::Beat::Scarf
                {
                    Some(Pickup)
                } else {
                    None
                },
                r.finds.transfer.then_some(Transfer),
                r.finds.ticket.then_some(Ticket),
                r.finds.chart.then_some(Chart),
                r.gate.then_some(Gate),
                r.finds.drained.then_some(Drain),
                (r.finds.drained && r.ability).then_some(Spring),
                (r.finds.east >= East::Lit).then_some(Mirror),
                (r.finds.east >= East::Bag).then_some(Tag),
                (r.finds.east == East::Sent).then_some(Parcel),
            ],
            // 종으로 실제 내려온 발판만 기록한다. 모루의 장부를 본 것으로 치지 않는다.
            signal_deck: report
                && r.chapter == Chapter::Dodge
                && r.bell.is_some()
                && !r.shortcut
                && !r.finds.transfer,
            evidence: [report && r.finds.ledger, report && r.finds.fold],
            page: None,
        }
    }
    pub fn caption(self, entry: Entry, t: &crate::words::Words) -> std::borrow::Cow<'static, str> {
        let note = self.note(entry, t);
        if entry == Entry::Home && self.signal_deck {
            format!("{note} {}", t.signal_deck).into()
        } else {
            note.into()
        }
    }
    pub fn note(self, entry: Entry, t: &crate::words::Words) -> &'static str {
        match (entry, self.evidence) {
            (Entry::Pickup, _) => t.opening[7],
            (Entry::Home, [true, false]) => t.evidence[0],
            (Entry::Home, [false, true]) => t.evidence[1],
            (Entry::Home, [true, true]) => t.evidence[2],
            (Entry::Missing, _) => t.glove[9],
            (Entry::Blue, _) => t.glove[6],
            (Entry::Pair, _) => t.glove[10],
            _ => t.notes[entry.index()],
        }
    }
    pub fn clues(self) -> impl Iterator<Item = Vec2> {
        self.evidence
            .into_iter()
            .zip([crate::station::FABRIC, crate::station::MAP_STALL])
            .filter_map(|(seen, p)| seen.then_some(p / TILE))
    }
    pub fn len(self) -> usize {
        self.entries.iter().flatten().count()
    }
    pub fn current(self) -> Option<Entry> {
        self.entries.into_iter().flatten().nth(self.page?)
    }
    pub fn latest(self) -> Option<Entry> {
        self.entries.into_iter().rev().flatten().next()
    }
    pub fn pending(self) -> Option<Entry> {
        self.entries.into_iter().flatten().find(|e| !e.done())
    }
    pub fn turn(&mut self, by: i32) {
        if by == 0 {
            self.page = if self.page.is_some() {
                None
            } else {
                self.entries
                    .iter()
                    .flatten()
                    .position(|e| !e.done())
                    .or_else(|| (self.len() > 0).then_some(0))
            };
        } else if let Some(i) = self.page {
            self.page = Some((i as i32 + by).rem_euclid(self.len() as i32) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Entry::*;
    #[test]
    fn only_the_home_page_changes_as_witnesses_are_found() {
        let mut w = World::story();
        w.route.chapter = Chapter::Dodge;
        let t = &crate::words::KO;
        for (ledger, fold, note) in [
            (false, false, t.notes[1]),
            (true, false, t.evidence[0]),
            (false, true, t.evidence[1]),
            (true, true, t.evidence[2]),
        ] {
            w.route.finds.ledger = ledger;
            w.route.finds.fold = fold;
            let mut b = Book::of(&w);
            assert_eq!(b.records().count(), 0);
            b.turn(0);
            assert_eq!(b.records().count(), 1 + b.clues().count());
            assert_eq!(b.records().any(|r| r == Record::Ledger), ledger);
            assert_eq!(b.records().any(|r| r == Record::Fold), fold);
            b.turn(1);
            assert_eq!(b.records().count(), 0);
            assert_eq!(b.len(), 2);
            assert_eq!(b.pending(), Some(Home));
            assert_eq!(b.note(Home, t), note);
            assert_eq!(b.note(Glove, t), t.notes[0]);
            assert_eq!(b.clues().count(), usize::from(ledger) + usize::from(fold));
        }
    }
    #[test]
    fn only_the_lowered_deck_extends_the_open_case() {
        let mut w = World::story();
        let t = &crate::words::KO;
        w.route.chapter = Chapter::Dodge;
        assert_eq!(Book::of(&w).caption(Home, t), t.notes[1]);
        w.route.bell = Some(11);
        let mut b = Book::of(&w);
        b.turn(0);
        assert!(b.caption(Home, t).ends_with(t.signal_deck));
        assert_eq!(b.records().collect::<Vec<_>>(), [Record::Report]);
        w.route.finds.ledger = true;
        assert!(Book::of(&w).caption(Home, t).starts_with(t.evidence[0]));
        w.route.finds.transfer = true;
        assert_eq!(Book::of(&w).caption(Home, t), t.evidence[0]);
        w.route.finds.transfer = false;
        w.route.shortcut = true;
        assert_eq!(Book::of(&w).caption(Home, t), t.evidence[0]);
    }

    #[test]
    fn a_stamp_is_not_a_report() {
        assert_eq!(Blue.at(), Pair.at());
        assert_eq!(Pair.at(), Glove.at());
        assert_ne!(Missing.at(), Blue.at());
        let mut w = World::arrival();
        assert_eq!(Book::of(&w).len(), 0);
        for (claim, entry) in [
            (Claim::Asked, Missing),
            (Claim::Found, Blue),
            (Claim::Paired, Pair),
        ] {
            w.route.opening.claim = claim;
            assert_eq!(Book::of(&w).pending(), Some(entry));
        }
        w.route.opening.claim = Claim::Returned;
        assert_eq!(Book::of(&w).entries[0], Some(Glove));
        w.route.opening.beat = crate::opening::Beat::Scarf;
        let b = Book::of(&w);
        assert_eq!(b.pending(), Some(Pickup));
        assert_eq!(
            b.note(Pickup, &crate::words::KO),
            crate::words::KO.opening[7]
        );
        assert_eq!(Pickup.at(), Home.at());
        assert_eq!(b.records().count(), 0);
        w.route.opening.beat = crate::opening::Beat::Pull;
        assert_eq!(Book::of(&w).pending(), None);
        w.route.chapter = Chapter::Filed;
        w.route.news = crate::station::FILED;
        assert!(w.telling());
        assert_eq!(Book::of(&w).pending(), None);
        assert!(!w.report_filed());
        w.route.news = crate::station::HEARD + 1;
        assert!(w.awaiting_report() && !w.report_filed());
        assert_eq!(Book::of(&w).pending(), None);
        w.finish_report();
        assert!(w.report_filed());
        assert_eq!(Book::of(&w).pending(), Some(Home));
    }
    #[test]
    fn neither_the_knot_nor_the_area_reveals_the_other_clue() {
        for first in [Ticket, Chart] {
            let mut w = World::story();
            w.route.chapter = Chapter::Echo;
            w.route.shortcut = true;
            w.route.trail.walk(crate::hook::Cell(29, 53));
            assert_eq!(Book::of(&w).len(), 2);
            w.route.finds.ticket = first == Ticket;
            w.route.finds.chart = first == Chart;
            let mut b = Book::of(&w);
            assert_eq!(b.len(), 3);
            b.turn(0);
            assert_eq!(b.current(), Some(Home));
            b.turn(1);
            assert_eq!(b.current(), Some(first));
            for _ in 0..100 {
                b.turn(1);
                b.turn(-1);
            }
            assert_eq!(b.current(), Some(first));
            w.route.finds.ticket = true;
            w.route.finds.chart = true;
            let both = Book::of(&w);
            assert_eq!(both.len(), 4);
            w.respawn();
            assert_eq!(Book::of(&w), both);
        }
    }
}
