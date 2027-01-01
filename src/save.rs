//! 진행과 설정을 기기에 남긴다(docs/decisions/0007-persistent-save.md).
//!
//! 형식은 `키=값` 줄이다. 모르는 키와 모르는 방은 지우지 않고 그대로 다시 쓰고, 깨진 줄은 건너뛴다.
//! 웹은 localStorage(web/save.js), 앱은 앱 전용 폴더의 파일에 둔다. 진행은 이어지는 탐험 하나뿐이라 칸도 하나다.
use crate::{
    route::{
        Room::{self, *},
        Trail,
    },
    scene::Scene,
    world::World,
};
use std::collections::BTreeMap;

const ROOMS: [(char, Room); 7] = [
    ('a', A),
    ('b', B),
    ('c', C),
    ('d', D),
    ('e', E),
    ('f', F),
    ('g', City),
];
/// 지금 형식. 뒤에 키를 더하는 것으로는 올리지 않고, 있던 키의 뜻이 바뀔 때만 올린다.
const FORMAT: u32 = 3;

/// 지도에서 한 화면만큼의 네모.
const PAGE: u32 = 16;

#[derive(Clone, Copy, Debug)]
pub enum Cell {
    Progress,
    Settings,
}

#[derive(Clone, Default, Debug, PartialEq)]
struct Record(BTreeMap<String, String>);
impl Record {
    fn parse(text: &str) -> Self {
        Self(
            text.lines()
                .filter_map(|l| l.split_once('='))
                .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                .filter(|(k, _)| !k.is_empty())
                .collect(),
        )
    }
    fn text(&self) -> String {
        self.0.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
    }
    fn get(&self, k: &str) -> &str {
        self.0.get(k).map_or("", String::as_str)
    }
    fn on(&self, k: &str) -> bool {
        self.get(k) == "1"
    }
    fn set(&mut self, k: &str, v: impl ToString) {
        self.0.insert(k.into(), v.to_string());
    }
    /// 가 본 곳. 한 줄이 16진수 하나이고 쉼표로 나눈다. 없거나 깨진 줄은 안 가 본 곳이다.
    fn trail(&self) -> Trail {
        let mut t = Trail::default();
        for (row, text) in t.0.iter_mut().zip(self.get("been").split(',')) {
            *row = u64::from_str_radix(text, 16).unwrap_or(0) & Trail::ALL;
        }
        t
    }
    fn set_trail(&mut self, t: Trail) {
        self.set("been", t.0.map(|r| format!("{r:x}")).join(","));
    }
    /// 방 글자 묶음을 `Room` 비트로 읽는다.
    fn rooms(&self, k: &str) -> u16 {
        ROOMS
            .iter()
            .filter(|(c, _)| self.get(k).contains(*c))
            .fold(0, |bits, (_, r)| bits | 1 << *r as u16)
    }
    /// 이 판이 모르는 방 글자는 뒤에 남긴다.
    fn set_rooms(&mut self, k: &str, bits: u16) {
        let known = ROOMS
            .iter()
            .filter(|(_, r)| bits & (1 << *r as u16) != 0)
            .map(|(c, _)| *c);
        let newer = self
            .get(k)
            .chars()
            .filter(|c| ROOMS.iter().all(|(known, _)| known != c));
        let v: String = known.chain(newer).collect();
        self.set(k, v);
    }
}

/// 탐험을 다시 세우는 데 필요한 것만. 체력·위치·적은 되살아날 때와 같은 규칙으로 다시 정해진다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    claim: crate::opening::Claim,
    handing: bool,
    report: bool,
    continuous: bool,
    slipped: bool,
    finds: crate::station::Finds,
    lent: bool,
    chapter: crate::station::Chapter,
    pub checkpoint: Room,
    bell: Option<u8>,
    rang: u32,
    trail: Trail,
    ability: bool,
    shortcut: bool,
    reward: bool,
    gate: bool,
    wins: u16,
    visited: u16,
    deaths: u32,
    moves: u32,
}
impl Progress {
    fn of(w: &World) -> Self {
        let r = &w.route;
        Self {
            claim: if r.chapter == crate::station::Chapter::Search {
                r.opening.claim
            } else {
                Default::default()
            },
            handing: r.chapter == crate::station::Chapter::Search
                && r.opening.beat == crate::opening::Beat::Match
                && r.opening.claim == crate::opening::Claim::Paired,
            report: r.continuous && w.telling(),
            continuous: r.continuous,
            slipped: r.slipped && r.continuous,
            finds: r.finds,
            lent: r.lent && r.continuous,
            chapter: r.chapter,
            checkpoint: r.checkpoint,
            bell: r.bell,
            rang: r.rang,
            trail: r.trail,
            ability: r.ability,
            shortcut: r.shortcut,
            reward: r.reward,
            gate: r.gate,
            wins: r.wins,
            visited: w.visited,
            deaths: r.deaths,
            moves: w.fight.seen,
        }
    }
    /// 아직 이어 할 것이 없는 진행. 도시의 첫 거리와, 방에서 시작하던 때의 첫 방.
    fn blank() -> [Self; 2] {
        [World::fresh(), World::new(Scene::Explore)].map(|w| Self::of(&w))
    }
    fn read(r: &Record) -> Option<Self> {
        let at = ROOMS
            .iter()
            .find(|(c, _)| r.get("at") == c.to_string())
            .map(|(_, r)| *r);
        let read = crate::station::Chapter::read(r.get("chapter"));
        let (chapter, rooms) = match r.get("v").parse::<u32>() {
            Ok(FORMAT) => (read?, false),
            Ok(2) => (read?, true),
            // 접수가 없던 때의 탐험은 기술을 모두 가졌다. 하던 사람에게서 빼앗지 않는다.
            Ok(1) => (Default::default(), true),
            // 형식 번호 줄만 깨졌으면 나머지를 살린다. 더 새로운 형식은 뜻을 모르니 읽지 않는다.
            Err(_) if at.is_some() => (read.unwrap_or_default(), !r.on("line")),
            _ => return None,
        };
        // 없어진 방이면 처음 방에서 다시 선다. 얻은 것은 그대로다.
        let checkpoint = at.unwrap_or(A);
        let bell: Option<u8> = r.get("bell").parse().ok();
        let kept = Self {
            claim: {
                use crate::opening::Claim::*;
                match r.get("glove") {
                    "1" => Asked,
                    "2" => Found,
                    "3" => Paired,
                    "4" => Returned,
                    _ => None,
                }
            },
            handing: r.on("handing"),
            report: r.on("report"),
            continuous: r.on("line"),
            slipped: r.on("slip"),
            finds: crate::station::Finds {
                ledger: r.on("ledger"),
                transfer: r.on("transfer"),
                fold: r.on("fold"),
                ticket: r.on("ticket"),
                chart: r.on("chart"),
                drained: r.on("drained"),
                east: crate::station::east::East::read(r.get("east")),
            },
            lent: r.on("lent"),
            chapter,
            checkpoint,
            bell,
            // 이 키가 없던 저장에서는 마지막 종 하나만 안다.
            rang: r.get("bells").parse().unwrap_or(0) | bell.map_or(0, |b| 1 << (b % 32)),
            trail: r.trail(),
            ability: r.on("ability"),
            shortcut: r.on("shortcut"),
            reward: r.on("beacon"),
            gate: r.on("gate"),
            wins: r.rooms("won"),
            visited: r.rooms("seen")
                | 1 << checkpoint as u16
                | u16::from(checkpoint != City) << A as u16,
            deaths: r.get("deaths").parse().unwrap_or(0),
            moves: r.get("moves").parse().unwrap_or(0),
        };
        Some(if rooms { kept.join_street() } else { kept })
    }
    /// 방을 오가며 배우던 때(형식 2까지)의 진행을 이어진 거리에 옮긴다. 배운 것은 그대로 두고, 그 다음을 배울
    /// 자리에서 다시 선다. 갈고리까지 얻은 사람은 하던 방과 도시에서 그대로 잇는다.
    fn join_street(self) -> Self {
        use crate::station::{chime, Chapter::*};
        let learned = self.chapter == Echo;
        if self.chapter == Hook {
            return self;
        }
        Self {
            continuous: true,
            checkpoint: City,
            ability: learned,
            slipped: learned,
            shortcut: learned,
            bell: learned.then(chime),
            rang: if learned { 1 << chime() } else { 0 },
            gate: false,
            reward: false,
            wins: 0,
            visited: 1 << City as u16,
            ..self
        }
    }
    fn write(&self, r: &mut Record) {
        let at = ROOMS.iter().find(|(_, room)| *room == self.checkpoint);
        r.set("v", FORMAT);
        r.set("chapter", self.chapter as u8);
        if self.continuous {
            r.set("line", 1);
            if self.claim != crate::opening::Claim::None {
                r.set("glove", self.claim as u8);
            }
            if self.handing || r.on("handing") {
                r.set("handing", self.handing as u8);
            }
            r.set("report", self.report as u8);
            r.set("slip", self.slipped as u8);
            r.set("ledger", self.finds.ledger as u8);
            r.set("fold", self.finds.fold as u8);
            r.set("transfer", self.finds.transfer as u8);
            r.set("ticket", self.finds.ticket as u8);
            r.set("chart", self.finds.chart as u8);
            r.set("drained", self.finds.drained as u8);
            r.set("east", self.finds.east.code());
            r.set("lent", self.lent as u8);
        }
        r.set("at", at.map_or('a', |(c, _)| *c));
        r.set("ability", self.ability as u8);
        r.set("shortcut", self.shortcut as u8);
        r.set("beacon", self.reward as u8);
        r.set("gate", self.gate as u8);
        r.set_rooms("won", self.wins);
        r.set_rooms("seen", self.visited);
        r.set("deaths", self.deaths);
        if let Some(bell) = self.bell {
            r.set("bell", bell);
            r.set("bells", self.rang);
        }
        if self.trail != Trail::default() {
            r.set_trail(self.trail);
        }
        if self.moves != 0 {
            r.set("moves", self.moves);
        }
    }
    fn world(&self) -> World {
        let mut w = World::new(Scene::Explore);
        w.visited = self.visited;
        w.fight.seen = self.moves;
        let r = &mut w.route;
        r.continuous = self.continuous;
        r.slipped = self.slipped;
        r.finds = self.finds;
        r.lent = self.lent;
        r.chapter = self.chapter;
        r.ability = self.ability;
        r.shortcut = self.shortcut;
        r.reward = self.reward;
        r.gate = self.gate;
        r.wins = self.wins;
        r.boss = self.wins & (1 << D as u16) != 0;
        r.deaths = self.deaths;
        r.checkpoint = self.checkpoint;
        r.bell = self.bell;
        r.rang = self.rang;
        r.trail = self.trail;
        w.wake();
        if self.continuous && self.chapter == crate::station::Chapter::Search {
            use crate::opening::{Beat, Claim, INSIDE};
            w.route.opening.claim = self.claim;
            if self.claim != Claim::None {
                w.route.opening.signal_age = u16::MAX;
            }
            w.route.opening.beat = if self.claim == Claim::Returned {
                Beat::Scarf
            } else if self.claim == Claim::Paired && self.handing {
                Beat::Match
            } else {
                Beat::Walk
            };
            w.stand(macroquad::math::vec2(INSIDE, w.line.map.start.y));
            w.line.start(&w.player);
        }
        if self.report && self.continuous && self.chapter == crate::station::Chapter::Filed {
            w.route.news = crate::station::HEARD + 1;
            w.station();
        }
        w
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Settings {
    pub swapped: bool,
    pub large: bool,
    pub quiet: bool,
    pub hide_tips: bool,
    /// 해 본 조작의 비트(`guide.rs`). 처음부터 다시 해도 배운 것은 다시 묻지 않는다.
    pub learned: u8,
    pub weapon: crate::combat::Weapon,
}
impl Settings {
    fn read(r: &Record) -> Self {
        Self {
            swapped: r.on("swap"),
            large: r.on("large"),
            quiet: r.on("quiet"),
            hide_tips: r.on("hide_tips"),
            learned: r.get("learned").parse().unwrap_or(0),
            weapon: crate::combat::Weapon::ALL
                .get(r.get("weapon").parse::<usize>().unwrap_or(0))
                .copied()
                .unwrap_or_default(),
        }
    }
    /// 사람이 바꾼 칸만 적는다. 나중에 기본값을 바꿔도 고른 것과 기본을 가를 수 있다.
    fn write(&self, old: &Self, r: &mut Record) {
        if old.weapon != self.weapon {
            r.set("weapon", self.weapon as u8);
        }
        if old.learned != self.learned {
            r.set("learned", self.learned);
        }
        for (k, new, old) in [
            ("swap", self.swapped, old.swapped),
            ("large", self.large, old.large),
            ("quiet", self.quiet, old.quiet),
            ("hide_tips", self.hide_tips, old.hide_tips),
        ] {
            if new != old {
                r.set(k, new as u8);
            }
        }
    }
}

pub trait Disk {
    /// 없거나 못 읽으면 빈 글.
    fn read(&self, cell: Cell) -> String;
    /// 빈 글이면 지운다. 남기지 못했으면 거짓.
    fn write(&mut self, cell: Cell, text: &str) -> bool;
}

pub struct Saves<T: Disk = Device> {
    disk: T,
    progress: Record,
    settings: Record,
    /// 저장소에 있다고 아는 것. 같으면 쓰지 않으니 아무 때나 불러도 된다.
    known: Option<Progress>,
    blank: [Progress; 2],
    chosen: Settings,
    dirty: [bool; 2],
    failing: bool,
}
impl<T: Disk> Saves<T> {
    pub fn load(disk: T) -> Self {
        let text = disk.read(Cell::Progress);
        let progress = Record::parse(&text);
        let settings = Record::parse(&disk.read(Cell::Settings));
        Self {
            known: Progress::read(&progress),
            blank: Progress::blank(),
            chosen: Settings::read(&settings),
            progress,
            settings,
            disk,
            dirty: [false; 2],
            failing: false,
        }
    }
    pub fn settings(&self) -> Settings {
        self.chosen
    }
    /// 이어 할 탐험이 다시 서는 방.
    pub fn resume_room(&self) -> Option<Room> {
        self.known.map(|p| p.checkpoint)
    }
    pub fn resume(&self) -> Option<World> {
        self.known.map(|p| p.world())
    }
    /// 새 탐험을 시작한다. 옛 진행을 그 자리에서 지워야 곧바로 꺼도 되살아나지 않는다.
    pub fn restart(&mut self) -> bool {
        self.known = None;
        if self.progress != Record::default() {
            self.progress = Record::default();
            self.dirty[0] = true;
        }
        self.flush()
    }
    /// 달라진 것이 있을 때만 쓴다. 저장에 실패하기 시작한 순간에만 거짓을 돌려준다.
    pub fn keep(&mut self, w: &World) -> bool {
        if w.route.chapter == crate::station::Chapter::Search
            && w.route.opening.claim == crate::opening::Claim::None
        {
            return true;
        }
        let mut now = Progress::of(w);
        // 날아다니는 동안 지도만 넓어진 것은 한 화면만큼 모였을 때 쓴다. 다른 것이 달라지면 함께 쓴다.
        if let Some(old) = self
            .known
            .filter(|k| now.trail.count() < k.trail.count() + PAGE)
        {
            let trail = std::mem::replace(&mut now.trail, old.trail);
            if now != old {
                now.trail = trail;
            }
        }
        // 첫 거리만 본 새 탐험은 이어 할 것이 없다. 지도만 넓어진 것은 치지 않는다.
        let bare = Progress {
            trail: Trail::default(),
            ..now
        };
        if self.known != Some(now) && (self.known.is_some() || !self.blank.contains(&bare)) {
            now.write(&mut self.progress);
            self.known = Some(now);
            self.dirty[0] = true;
            return self.flush();
        }
        true
    }
    pub fn choose(&mut self, s: Settings) -> bool {
        if s == self.chosen {
            return true;
        }
        s.write(&self.chosen, &mut self.settings);
        self.settings.set("v", 1);
        self.chosen = s;
        self.dirty[1] = true;
        self.flush()
    }
    /// 못 쓴 칸은 남겨 두었다가 다음에 무엇이든 쓸 때 다시 쓴다.
    fn flush(&mut self) -> bool {
        for (i, cell, record) in [
            (0, Cell::Progress, &self.progress),
            (1, Cell::Settings, &self.settings),
        ] {
            if self.dirty[i] {
                self.dirty[i] = !self.disk.write(cell, &record.text());
            }
        }
        let failed = self.dirty.contains(&true);
        let news = failed && !self.failing;
        self.failing = failed;
        !news
    }
}

/// 이 기기의 저장소. 개발판은 운영판과 다른 칸을 쓴다.
pub struct Device;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{Cell, Device, Disk};
    extern "C" {
        fn fall_city_save_len(cell: u32) -> u32;
        fn fall_city_save_read(cell: u32, ptr: *mut u8, len: u32);
        fn fall_city_save_write(cell: u32, ptr: *const u8, len: u32) -> u32;
    }
    #[no_mangle]
    pub extern "C" fn fall_city_save_crate_version() -> u32 {
        1
    }
    fn slot(cell: Cell) -> u32 {
        cell as u32 + 2 * cfg!(feature = "dev") as u32
    }
    impl Disk for Device {
        fn read(&self, cell: Cell) -> String {
            // SAFETY: JS는 방금 알려 준 길이까지만 이 버퍼에 쓴다.
            let bytes = unsafe {
                let mut b = vec![0; fall_city_save_len(slot(cell)) as usize];
                fall_city_save_read(slot(cell), b.as_mut_ptr(), b.len() as u32);
                b
            };
            String::from_utf8_lossy(&bytes).into_owned()
        }
        fn write(&mut self, cell: Cell, text: &str) -> bool {
            // SAFETY: JS는 이 범위를 읽기만 한다.
            unsafe { fall_city_save_write(slot(cell), text.as_ptr(), text.len() as u32) == 1 }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::{Cell, Device, Disk};
    use std::{
        env::var_os,
        fs, io,
        path::{Path, PathBuf},
    };
    /// 앱 전용 폴더. 두 게임(Naïl, Knellroot)과 같은 자리 고르기다.
    fn folder() -> Option<PathBuf> {
        if let Some(d) = var_os("FALL_CITY_SAVE_DIR") {
            return Some(d.into());
        }
        if cfg!(target_os = "android") {
            let line = fs::read_to_string("/proc/self/cmdline").ok()?;
            let package = line.split(['\0', ':']).next()?.trim();
            return (!package.is_empty()).then(|| format!("/data/data/{package}/files").into());
        }
        let base: PathBuf = if cfg!(target_os = "windows") {
            var_os("APPDATA")?.into()
        } else if cfg!(any(target_os = "macos", target_os = "ios")) {
            PathBuf::from(var_os("HOME")?).join("Library/Application Support")
        } else if let Some(d) = var_os("XDG_DATA_HOME") {
            d.into()
        } else {
            PathBuf::from(var_os("HOME")?).join(".local/share")
        };
        Some(base.join("fall-city"))
    }
    fn path(cell: Cell) -> Option<PathBuf> {
        let name = match (cell, cfg!(feature = "dev")) {
            (Cell::Progress, false) => "save.txt",
            (Cell::Settings, false) => "settings.txt",
            (Cell::Progress, true) => "dev-save.txt",
            (Cell::Settings, true) => "dev-settings.txt",
        };
        Some(folder()?.join(name))
    }
    pub fn read(p: &Path) -> String {
        fs::read(p).map_or(String::new(), |b| String::from_utf8_lossy(&b).into_owned())
    }
    /// 임시 파일에 쓰고 이름을 바꾼다. 쓰다 꺼져도 옛 저장이 남는다.
    pub fn write(p: &Path, text: &str) -> io::Result<()> {
        if text.is_empty() {
            return match fs::remove_file(p) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        let part = p.with_extension("part");
        fs::write(&part, text)?;
        fs::rename(&part, p)
    }
    impl Disk for Device {
        fn read(&self, cell: Cell) -> String {
            path(cell).map_or(String::new(), |p| read(&p))
        }
        fn write(&mut self, cell: Cell, text: &str) -> bool {
            path(cell).is_some_and(|p| write(&p, text).is_ok())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hook::TILE, input::Actions, tuning::Tuning};
    use macroquad::math::vec2;
    use std::{cell::RefCell, rc::Rc};
    #[derive(Default)]
    struct Memory {
        text: [String; 2],
        writes: usize,
        broken: bool,
    }
    #[derive(Clone, Default)]
    struct Shared(Rc<RefCell<Memory>>);
    impl Disk for Shared {
        fn read(&self, cell: Cell) -> String {
            self.0.borrow().text[cell as usize].clone()
        }
        fn write(&mut self, cell: Cell, text: &str) -> bool {
            let mut m = self.0.borrow_mut();
            m.writes += 1;
            if !m.broken {
                m.text[cell as usize] = text.into();
            }
            !m.broken
        }
    }
    impl Shared {
        fn with(progress: &str) -> Self {
            let s = Self::default();
            s.0.borrow_mut().text[0] = progress.into();
            s
        }
        fn progress(&self) -> String {
            self.0.borrow().text[0].clone()
        }
        fn writes(&self) -> usize {
            self.0.borrow().writes
        }
        fn open(&self) -> Saves<Shared> {
            Saves::load(self.clone())
        }
    }
    fn walk(w: &mut World, s: &mut Saves<Shared>, axis: f32, until: impl Fn(&World) -> bool) {
        for _ in 0..900 {
            w.step(
                Actions {
                    axis,
                    ..Default::default()
                },
                Tuning::default(),
            );
            assert!(s.keep(w));
            if until(w) {
                return;
            }
        }
        panic!("stalled {:?}", w.route);
    }
    /// 저장에는 시간이 없다. 느려진 채 오래 겨눠도 적히는 것은 그대로다.
    #[test]
    fn the_sketch_survives_an_immediate_reload_without_drain_or_witnesses() {
        let disk = Shared::with("v=3\nline=1\nat=g\nchapter=2\nreport=1\n");
        let mut save = disk.open();
        let mut w = save.resume().unwrap();
        assert!(w.awaiting_report() && !w.report_filed());
        w.finish_report();
        assert!(save.keep(&w));
        let back = disk.open().resume().unwrap();
        assert!(back.report_filed());
        assert!(!back.route.finds.drained && !back.route.finds.ledger && !back.route.finds.fold);
        assert_eq!(back.route.chapter, crate::station::Chapter::Filed);
    }
    #[test]
    fn aiming_in_slow_time_writes_the_same_save() {
        let played = |aim: bool| {
            let disk = Shared::default();
            let mut s = disk.open();
            let mut w = World::new(crate::scene::Scene::Explore);
            walk(&mut w, &mut s, 1., |w| w.route.room == B);
            for i in 0..90 {
                let a = Actions {
                    hook: aim && i == 0,
                    hook_held: aim,
                    lean: macroquad::math::Vec2::X,
                    ..Default::default()
                };
                let went = w.heed(&a, 1. / 60., false) * 60.;
                assert!(went <= 1.001 && (aim || went > 0.999));
                w.step(a, Tuning::default());
                assert!(s.keep(&w));
            }
            (disk.progress(), disk.writes())
        };
        assert_eq!(played(true), played(false));
    }
    #[test]
    fn station_shell_survives_filing_hook_respawn_and_return() {
        use crate::hook::{Cell, Tile};
        let arrival = World::arrival();
        let check = |w: &World| {
            for x in 1..=26 {
                for y in 27..50 {
                    if (x <= 20 && y < 46) || (x > 20 && (36..=42).contains(&y)) || x == 4 {
                        let c = Cell(x, y);
                        assert_eq!(w.line.map.get(c), arrival.line.map.get(c), "{x},{y}");
                    }
                }
            }
            for (x, y) in [(10, 30), (20, 42), (22, 41), (24, 40)] {
                assert_eq!(w.line.map.get(Cell(x, y)), Tile::Stone);
                assert_eq!(w.line.map.get(Cell(x, y - 1)), Tile::Air);
            }
        };
        for (record, expected) in [
            ("chapter=2\nreport=1", crate::station::Chapter::Filed),
            ("chapter=2", crate::station::Chapter::Filed),
            (
                "chapter=5\ngate=1\nshortcut=1\nlent=1\nwon=d",
                crate::station::Chapter::Hook,
            ),
        ] {
            let mut w = Shared::with(&format!("v=3\nline=1\nat=g\n{record}\n"))
                .open()
                .resume()
                .unwrap();
            assert_eq!(w.route.chapter, expected);
            check(&w);
            w.respawn();
            assert_eq!(w.route.chapter, expected);
            check(&w);
            w.enter(crate::route::Room::City, 0.);
            assert_eq!(w.route.chapter, expected);
            check(&w);
        }
    }
    #[test]
    fn walking_saves_at_milestones_and_resumes_like_a_revival() {
        let disk = Shared::default();
        let mut s = disk.open();
        assert!(s.resume().is_none() && s.restart());
        let mut w = World::new(Scene::Explore);
        walk(&mut w, &mut s, 1., |w| w.player.body.x > 700.);
        assert_eq!(disk.writes(), 0);
        assert!(disk.open().resume().is_none());
        walk(&mut w, &mut s, 1., |w| w.route.room == B);
        assert_eq!(disk.writes(), 1);
        assert_eq!(disk.open().resume_room(), Some(B));
        walk(&mut w, &mut s, 1., |w| w.route.room == F);
        crate::route::cross(&mut w, |w| assert!(s.keep(w)));
        // C 방문, 장치 작동, F 방문, 문 열림, D 도착.
        assert_eq!(disk.writes(), 6);
        w.player.hp = 2;
        for _ in 0..30 {
            s.keep(&w);
        }
        assert_eq!(disk.writes(), 6);
        let mut back = disk.open().resume().unwrap();
        assert_eq!(back.route.room, D);
        assert_eq!((back.player.hp, back.player.body.x), (6, 140.));
        assert_eq!((back.visited, back.route.wins), (w.visited, w.route.wins));
        assert!(back.route.ability && !back.route.shortcut && !back.cleared);
        assert_eq!(back.route.deaths, 0);
        assert_eq!(back.enemies.len(), 1);
        // 이어서 한 판을 그대로 다시 적으면 바뀐 것이 없다.
        back.step(Actions::default(), Tuning::default());
        let mut again = disk.open();
        assert!(again.keep(&back));
        assert_eq!(disk.writes(), 6);
    }
    #[test]
    fn the_freight_car_is_already_docked_when_resuming_an_open_gate() {
        let disk = Shared::with(
            "v=3\nline=1\nat=g\nchapter=4\nslip=1\nbell=11\nshortcut=1\nticket=1\ngate=1\nlent=1\n",
        );
        let w = disk.open().resume().unwrap();
        assert_eq!(w.route.freight_rise(0.), 1.);
        assert!(!w.route.finds.ledger && !w.route.finds.fold);
    }
    /// 연습 장면에서 문지기를 이기면 수직로의 문이 열린다.
    #[test]
    fn a_defeated_keeper_leaves_the_gate_open() {
        for (text, axis) in [
            ("v=3\nchapter=5\nat=d\nability=1\nseen=abcd\nwon=bcd\n", -1.),
            ("v=2\nchapter=5\nat=d\nability=1\nseen=abcd\nwon=bcd\n", -1.),
            ("v=1\nat=d\nability=1\nseen=abcd\nwon=bcd\n", -1.),
            (
                "v=3\nchapter=5\nat=a\nability=1\nshortcut=1\nseen=abcde\nwon=bcd\n",
                -1.,
            ),
        ] {
            let disk = Shared::with(text);
            let mut s = disk.open();
            let mut w = s.resume().unwrap();
            // 회랑에서 왔다면 수직로에 내린 뒤 한 번 떼야 종탑으로 이어진다.
            walk(&mut w, &mut s, axis, |w| w.route.room == D);
            w.step(Actions::default(), Tuning::default());
            walk(&mut w, &mut s, axis, |w| w.route.room == C);
            assert!(w.route.gate);
        }
        let mut w = Shared::with("v=3\nchapter=5\nat=c\nability=1\nseen=abc\n")
            .open()
            .resume()
            .unwrap();
        assert!(!w.route.gate);
        w.step(Actions::default(), Tuning::default());
        assert_eq!(w.route.room, C);
    }
    #[test]
    fn glove_orders_resume_once_and_require_return() {
        use crate::opening::{Beat, Claim, Target};
        let visit = |w: &mut World, x, target| {
            w.stand(macroquad::math::vec2(
                x,
                if target == Target::Basket {
                    crate::opening::DOCK
                } else {
                    2160.
                },
            ));
            w.player.grounded = true;
            assert_eq!(w.nearby(), Some(target));
            w.step(
                Actions {
                    use_near: Some(target),
                    ..Default::default()
                },
                Tuning::default(),
            );
        };
        for first in [true, false] {
            let disk = Shared::with("");
            let mut save = disk.open();
            let mut w = World::arrival();
            for basket in [first, !first] {
                if basket {
                    visit(&mut w, crate::opening::BASKET, Target::Basket);
                    assert!(w.nearby().is_none());
                } else {
                    visit(&mut w, 228., Target::Guest);
                    if first {
                        // 명시적 확인 완료 후에도 같은 손이 곧바로 인도하지 않는다.
                        for _ in 0..crate::opening::RESPONSE {
                            assert_eq!(w.nearby(), None);
                            w.step(
                                Actions {
                                    use_near: Some(Target::Return),
                                    vertical: -1,
                                    ..Default::default()
                                },
                                Tuning::default(),
                            );
                        }
                        for _ in 0..30 {
                            w.step(
                                Actions {
                                    vertical: -1,
                                    ..Default::default()
                                },
                                Tuning::default(),
                            );
                        }
                        assert_eq!(w.route.opening.beat, Beat::Walk);
                        assert_eq!(w.nearby(), Some(Target::Return));
                    }
                }
                let claim = w.route.opening.claim;
                assert!(save.keep(&w));
                w = disk.open().resume().unwrap();
                assert_eq!(w.route.opening.claim, claim);
                for _ in 0..320 {
                    w.step(Actions::default(), Tuning::default());
                }
                assert_eq!(w.route.opening.beat, Beat::Walk);
            }
            assert_eq!(w.route.opening.claim, Claim::Paired);
            visit(&mut w, 228., Target::Return);
            assert_eq!(w.route.opening.beat, Beat::Match);
            assert!(save.keep(&w));
            w = disk.open().resume().unwrap();
            assert_eq!(w.route.opening.beat, Beat::Match);
            for _ in 0..340 {
                w.step(Actions::default(), Tuning::default());
            }
            assert_eq!(w.route.opening.claim, Claim::Returned);
            assert!(save.keep(&w));
            w = disk.open().resume().unwrap();
            assert_eq!(w.route.opening.beat, Beat::Scarf);
            assert_eq!(w.nearby(), Some(Target::Lift));
        }
    }
    #[test]
    fn every_field_round_trips() {
        for (_, checkpoint) in ROOMS {
            let p = Progress {
                claim: Default::default(),
                handing: false,
                report: false,
                continuous: false,
                slipped: false,
                finds: Default::default(),
                lent: false,
                chapter: Default::default(),
                checkpoint,
                bell: Some(3),
                rang: 0b1000_0000_0000_1011,
                trail: Trail(std::array::from_fn(|i| Trail::ALL >> (i * 3))),
                ability: true,
                shortcut: true,
                reward: true,
                gate: true,
                wins: 1 << B as u16 | 1 << C as u16 | 1 << D as u16 | 1 << City as u16,
                visited: ROOMS.iter().fold(0, |v, (_, r)| v | 1 << *r as u16),
                deaths: u32::MAX,
                moves: 726,
            };
            let mut r = Record::default();
            p.write(&mut r);
            assert_eq!(Progress::read(&Record::parse(&r.text())), Some(p));
            let w = p.world();
            assert_eq!(Progress::of(&w), p);
            assert!(w.route.boss && w.enemies.is_empty());
            assert_eq!(w.route.room, checkpoint);
        }
    }
    /// 새 탐험은 첫 거리에서 열리고, 첫 종을 울리면 그 자리가 남는다. 돌이 울린 종도 남는다.
    #[test]
    fn a_new_run_in_the_city_is_kept_from_its_first_bell() {
        let disk = Shared::default();
        let mut s = disk.open();
        let mut w = World::fresh();
        for _ in 0..90 {
            w.step(
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
                Tuning::default(),
            );
            assert!(s.keep(&w));
        }
        assert!(w.route.trail.count() > 0 && disk.writes() == 0);
        // 떨어진 돌이 먼 종 하나를 울렸다.
        w.line.bells[9].rung = true;
        let bell = w.line.bells.iter().position(|b| w.line.map.nursery(b.at));
        let at = w.line.bells[bell.unwrap()].at;
        (w.player.body.x, w.player.body.y) = (at.x - 14., at.y - 28.);
        w.step(Actions::default(), Tuning::default());
        assert!(s.keep(&w));
        let back = disk.open().resume().unwrap();
        assert_eq!(back.route.room, City);
        assert_eq!(back.route.bell, bell.map(|i| i as u8));
        assert_eq!(back.route.rang, 1 << bell.unwrap() | 1 << 9);
        assert!((back.player.body.mid() - at.x).abs() < 1.);
    }
    /// 방에서 하던 저장은 그 방에서 이어지고, 배운 것은 기기에 남아 새 탐험에서도 다시 묻지 않는다.
    #[test]
    fn runs_open_where_they_were_and_lessons_are_kept_apart() {
        for (text, room) in [("a", A), ("b", B), ("d", D), ("g", City)] {
            for head in ["v=3\nchapter=5", "v=2\nchapter=5", "v=1", "v=?\nchapter=5"] {
                let text = format!("{head}\nat={text}\n");
                assert_eq!(Shared::with(&text).open().resume_room(), Some(room));
            }
        }
        let disk = Shared::with("v=3\nchapter=5\nat=b\n");
        let mut s = disk.open();
        let mut chosen = s.settings();
        assert_eq!(chosen.learned, 0);
        chosen.learned = 5;
        assert!(s.choose(chosen) && s.restart());
        assert_eq!(disk.open().settings().learned, 5);
    }
    /// 0.2에서 배우던 중의 저장은 이어진 거리에서, 다음에 배울 자리로 이어진다.
    #[test]
    fn a_run_from_the_rooms_goes_on_along_the_street() {
        use crate::station::{Chapter::*, CHIME};
        for (chapter, at, more) in [
            (Filed, 'g', ""),
            (Filed, 'a', ""),
            (Dodge, 'b', "seen=abg\n"),
            (Dodge, 'c', "seen=abcg\nwon=b\n"),
            (Echo, 'c', "ability=1\nseen=abcg\nwon=b\n"),
            (Echo, 'd', "ability=1\ngate=1\nseen=abcdg\nwon=bc\n"),
        ] {
            let text = format!("v=2\nchapter={}\nat={at}\ndeaths=4\n{more}", chapter as u8);
            let disk = Shared::with(&text);
            let mut s = disk.open();
            let w = s.resume().unwrap();
            let r = &w.route;
            assert!(
                r.continuous && r.room == City && r.chapter == chapter,
                "{text}"
            );
            assert_eq!(
                (r.deaths, r.ability, r.slipped),
                (4, chapter == Echo, chapter == Echo)
            );
            assert!(!r.gate && !r.boss && !w.telling() && !r.lent);
            let home = if chapter == Echo {
                CHIME
            } else {
                w.line.map.start.x
            };
            assert!((w.player.body.mid() - home).abs() < 60., "{text}");
            // 다시 적으면 새 형식이고, 껐다 켜도 같은 자리다.
            assert!(s.restart() && s.keep(&w));
            let again = disk.open().resume().unwrap();
            assert!(disk.progress().contains("v=3\n") && again.route.continuous);
            assert_eq!(again.player.body.x, w.player.body.x);
        }
    }
    /// 장갑을 들고 있던 저장은 첫 장면부터 다시 본다. 쓰러진 횟수는 남는다.
    #[test]
    fn a_run_that_held_the_glove_starts_at_the_counter() {
        for v in [2, 3] {
            let text = format!("v={v}\nline=1\nchapter=1\nat=g\ndeaths=4\nseen=g\n");
            let w = Shared::with(&text).open().resume().unwrap();
            assert!(w.opening().is_some(), "{text}");
            assert_eq!(w.route.deaths, 4);
        }
    }
    /// 도시로 나가라는 안내는 문지기를 이기고 아직 첫 거리 밖을 못 본 사람에게 나온다. 어느 판에서 시작했든 같다.
    #[test]
    fn whoever_has_not_seen_the_city_is_sent_out() {
        let waits = |text: &str| {
            let w = Shared::with(text).open().resume().unwrap();
            w.city_waits()
        };
        // 방에서 시작하던 때의 진행. 도시가 없었으니 문지기를 이겼으면 나오고, 아직이면 하던 대로 둔다.
        assert!(waits(
            "v=3\nchapter=5\nat=a\nability=1\nseen=abcd\nwon=bcd\n"
        ));
        assert!(waits(
            "v=3\nchapter=5\nat=e\nability=1\nshortcut=1\nseen=abcde\nwon=bcd\n"
        ));
        assert!(!waits(
            "v=3\nchapter=5\nat=d\nability=1\nseen=abcd\nwon=bc\n"
        ));
        // 도시에서 종을 울렸거나 첫 거리 밖을 다닌 진행.
        assert!(!waits(
            "v=3\nchapter=5\nat=g\nbell=5\nseen=abcdg\nwon=bcd\n"
        ));
        let mut far = crate::route::Trail::default();
        far.walk(crate::hook::Cell(60, 40));
        let far = far.0.map(|r| format!("{r:x}")).join(",");
        assert!(!waits(&format!(
            "v=3\nchapter=5\nat=a\nseen=abcdg\nwon=bcd\nbeen={far}\n"
        )));
        let mut w = World::fresh();
        for x in [2., 12., 22.] {
            w.stand(vec2(x, 54.) * TILE);
            w.step(Actions::default(), Tuning::default());
        }
        w.route.chapter = crate::station::Chapter::Echo;
        w.route.ability = true;
        w.enter(D, 100.);
        assert!(!w.city_waits());
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        w.step(Actions::default(), Tuning::default());
        assert!(w.city_waits());
        let disk = Shared::default();
        let mut s = disk.open();
        let mut again = |w: &World| {
            s.keep(w);
            disk.open().resume().unwrap().city_waits()
        };
        assert!(again(&w));
        // 문을 나선 것만으로는 아직이다. 첫 거리를 벗어나면 껐다 켜도 다시 나오지 않는다.
        w.enter(City, 0.);
        w.step(Actions::default(), Tuning::default());
        assert!(again(&w));
        w.stand(vec2(26., 54.) * TILE);
        w.step(Actions::default(), Tuning::default());
        assert!(!w.city_waits());
        // 지도만 넓어진 것은 한 화면만큼 모였을 때 적는다.
        w.stand(vec2(46., 54.) * TILE);
        w.step(Actions::default(), Tuning::default());
        assert!(!again(&w));
    }
    #[test]
    fn market_questions_survive_both_orders_without_opening_a_shortcut() {
        use crate::{
            input::Actions,
            open_tests::{run, STILL},
            opening::Target::{Fold, Ledger},
        };
        for reverse in [false, true] {
            let disk = Shared::with("v=3\nline=1\nchapter=3\nat=g\nslip=1\nbell=11\n");
            let mut markets = [(Ledger, 2000., 2000.), (Fold, 2180., 2160.)];
            if reverse {
                markets.reverse();
            }
            let mut save = disk.open();
            let mut w = save.resume().unwrap();
            for (i, (target, x, y)) in markets.into_iter().enumerate() {
                w.stand(macroquad::math::vec2(x, y));
                w.player.grounded = true;
                run(&mut w, STILL, 3);
                assert_eq!(w.nearby(), Some(target));
                let before = w.route.finds;
                run(
                    &mut w,
                    Actions {
                        use_near: Some(if target == Ledger { Fold } else { Ledger }),
                        ..STILL
                    },
                    1,
                );
                assert_eq!(w.route.finds, before);
                run(
                    &mut w,
                    Actions {
                        use_near: Some(target),
                        ..STILL
                    },
                    3,
                );
                assert!(w.nearby().is_none());
                let f = w.route.finds;
                assert_eq!((f.ledger, f.fold), (!reverse || i == 1, reverse || i == 1));
                assert!(!f.ticket && !f.chart && !w.route.shortcut);
                assert!(save.keep(&w));
                save = disk.open();
                w = save.resume().unwrap();
                assert_eq!(w.route.finds, f);
                assert!(!w.route.returning);
            }
        }
    }
    #[test]
    fn arch_stub_is_separate_from_the_evacuation_ticket() {
        for (ticket, transfer) in [(true, false), (false, true), (true, true)] {
            let disk = Shared::with("v=3\nline=1\nchapter=3\nat=g\nslip=1\nbell=11\n");
            let mut save = disk.open();
            let mut w = save.resume().unwrap();
            w.route.shortcut = true;
            w.route.finds.ticket = ticket;
            w.route.finds.transfer = transfer;
            assert!(save.keep(&w));
            let back = disk.open().resume().unwrap();
            assert_eq!(back.route.finds, w.route.finds);
            use crate::hook::{Cell, Tile};
            assert_eq!(back.line.map.get(Cell(35, 51)) == Tile::Plank, transfer);
            assert_ne!(back.line.map.get(Cell(39, 52)), Tile::Plank);
        }
    }
    #[test]
    fn signal_post_shortcuts_survive_a_return_to_market() {
        for (ticket, chart) in [(true, false), (false, true), (true, true)] {
            let disk = Shared::with("v=3\nline=1\nchapter=3\nat=g\nslip=1\nbell=11\n");
            let mut save = disk.open();
            let mut w = save.resume().unwrap();
            w.route.finds = crate::station::Finds {
                ticket,
                chart,
                ..Default::default()
            };
            w.route.shortcut = true;
            assert!(save.keep(&w));
            let back = disk.open().resume().unwrap();
            assert_eq!(back.route.finds, w.route.finds);
            use crate::hook::{Cell, Tile};
            for x in crate::station::OUTLET {
                assert_eq!(back.line.map.get(Cell(x, 54)) == Tile::Plank, ticket);
            }
            assert_eq!(back.line.map.get(Cell(26, 54)), Tile::Stone);
            assert_eq!(back.line.map.get(Cell(32, 52)) == Tile::Plank, chart);
            assert!(!back.route.ability && !back.route.permits(4));
        }
    }
    #[test]
    fn the_pump_device_is_separate_from_the_gatekeeper() {
        let disk = Shared::with(
            "v=3\nline=1\nchapter=5\nat=g\ngate=1\nshortcut=1\nlent=1\nslip=1\nbell=11\nwon=d\n",
        );
        let mut save = disk.open();
        let mut w = save.resume().unwrap();
        assert!(w.route.permits(4) && !w.route.permits(3));
        w.stand(vec2(340., 2840.));
        w.player.grounded = true;
        assert!(!w.at_device());
        w.route.finds.drained = true;
        assert!(save.keep(&w));
        let mut w = disk.open().resume().unwrap();
        assert!(w.route.finds.drained && !w.route.ability);
        w.stand(vec2(340., 2840.));
        w.player.grounded = true;
        w.milestone();
        assert!(!w.route.permits(3));
        w.step(Actions::default(), Tuning::default());
        for _ in 0..18 {
            w.step(
                Actions {
                    vertical: -1,
                    ..Default::default()
                },
                Tuning::default(),
            );
        }
        assert!(w.route.permits(3));
        save.keep(&w);
        assert!(disk.open().resume().unwrap().route.permits(3));
    }
    #[test]
    fn east_checkpoint_preserves_only_completed_work() {
        use crate::station::east::East;
        for e in [East::Down, East::Lit, East::Bag, East::Sent] {
            let disk=Shared::with("v=3\nline=1\nchapter=5\nat=g\ngate=1\nshortcut=1\nslip=1\nbell=11\nwon=d\ndrained=1\nability=1\n");
            let mut save = disk.open();
            let mut w = save.resume().unwrap();
            w.route.finds.east = e;
            w.route.service.latch = 35;
            save.keep(&w);
            let restored = disk.open().resume().unwrap();
            assert_eq!(restored.route.finds.east, e);
            assert!(restored.route.ability && restored.route.finds.drained);
            assert_eq!(restored.route.service.latch, 0);
        }
    }
    /// 울린 종을 적지 않던 저장도 마지막 종은 안다.
    #[test]
    fn an_old_save_remembers_its_last_bell() {
        let w = Shared::with("v=3\nchapter=5\nat=g\nbell=5\n")
            .open()
            .resume()
            .unwrap();
        assert_eq!((w.route.bell, w.route.rang), (Some(5), 1 << 5));
        assert!(w.line.bells[5].rung);
    }
    /// 가 본 곳을 적지 않던 저장은 빈 지도로 열리고, 깨진 줄은 그 줄만 잃는다.
    #[test]
    fn an_old_or_torn_map_still_opens() {
        let trail = |text: &str| {
            let w = Shared::with(text).open().resume().unwrap();
            (w.route.room, w.route.rang, w.route.trail)
        };
        let old = trail("v=3\nchapter=5\nat=g\nbell=5\nbells=33\n");
        assert_eq!(old, (City, 33, Trail::default()));
        let mut torn = Trail::default();
        (torn.0[0], torn.0[2]) = (0xf0, Trail::ALL);
        let text = "v=3\nchapter=5\nat=g\nbell=5\nbells=33\nbeen=f0,??,ffffffffffffffff\n";
        assert_eq!(trail(text), (City, 33, torn));
    }
    /// 날아다니며 지도만 넓어지는 동안에는 드문드문 쓰고, 종이 울리면 그때까지의 지도를 함께 쓴다.
    #[test]
    fn the_map_is_written_a_screen_at_a_time() {
        let disk = Shared::with("v=3\nchapter=5\nat=g\nbell=5\nbells=32\n");
        let mut s = disk.open();
        let mut w = s.resume().unwrap();
        let mut left = 0;
        for x in 0..240 {
            w.route.trail.walk(crate::hook::Cell(x, 30));
            assert!(s.keep(&w));
            let saved = disk.open().resume().unwrap().route.trail.count();
            left = left.max(w.route.trail.count() - saved);
        }
        assert!(
            left < PAGE && disk.writes() < 16,
            "{left} {}",
            disk.writes()
        );
        w.route.trail.walk(crate::hook::Cell(10, 60));
        w.route.rang |= 1;
        assert!(s.keep(&w));
        assert_eq!(disk.open().resume().unwrap().route.trail, w.route.trail);
    }
    #[test]
    fn restart_forgets_the_old_run_at_once() {
        let disk = Shared::with("v=3\nchapter=5\nat=d\nability=1\nseen=abcd\nfuture=1\n");
        let mut s = disk.open();
        assert_eq!(s.resume_room(), Some(D));
        assert!(s.restart());
        assert_eq!(disk.progress(), "");
        assert!(s.keep(&World::new(Scene::Explore)));
        assert!(disk.open().resume().is_none());
        let mut w = World::new(Scene::Explore);
        walk(&mut w, &mut s, 1., |w| w.route.room == B);
        assert!(!disk.progress().contains("future"));
        assert!(!disk.open().resume().unwrap().route.ability);
    }
    #[test]
    fn finishing_keeps_the_run_open() {
        let disk =
            Shared::with("v=3\nchapter=5\nat=e\nability=1\nshortcut=1\nseen=abcde\nwon=bcd\n");
        let mut s = disk.open();
        let mut w = s.resume().unwrap();
        walk(&mut w, &mut s, 1., |w| w.cleared);
        let w = disk.open().resume().unwrap();
        assert!(!w.cleared && !w.route.reward);
        assert_eq!(w.route.room, E);
    }
    #[test]
    fn damaged_text_never_panics_and_keeps_what_it_can() {
        for text in [
            "",
            "\0\u{fffd}",
            "====\n=1\n",
            "v=2\nat=g\nchapter=99",
            "v=3\nat=g\nchapter=99",
            "v=9\nat=d\nability=1",
            "v=\nseen=abc",
            "at",
            "at=dd\n",
        ] {
            let s = Shared::with(text).open();
            assert!(s.resume().is_none(), "{text:?}");
        }
        let s =
            Shared::with("v=3\nchapter=5\nat=c\nability=yes\ndeaths=-3\nwon=zz\nseen=\n").open();
        let w = s.resume().unwrap();
        assert_eq!((w.route.room, w.route.deaths, w.route.wins), (C, 0, 0));
        assert!(!w.route.ability);
        // C에서 이어도 처음 방과 지금 방은 지도에 있다.
        assert_eq!(w.visited, 1 << A as u16 | 1 << C as u16);
    }
    #[test]
    fn a_newer_save_keeps_what_this_build_does_not_know() {
        let disk = Shared::with("v=3\nchapter=5\nat=q\nability=1\nseen=abcq\nwon=bq\nrelic=moon\n");
        let mut s = disk.open();
        let mut w = s.resume().unwrap();
        assert_eq!(w.route.room, A);
        assert!(w.route.ability);
        walk(&mut w, &mut s, 1., |w| w.route.room == B);
        let text = disk.progress();
        for line in ["at=b\n", "seen=abcq\n", "won=bq\n", "relic=moon\n"] {
            assert!(text.contains(line), "{text}");
        }
    }
    #[test]
    fn failure_is_told_once_and_retried() {
        let disk = Shared::default();
        let mut s = disk.open();
        disk.0.borrow_mut().broken = true;
        let mut w = World::new(Scene::Explore);
        w.route.deaths = 1;
        assert!(!s.keep(&w));
        w.route.deaths = 2;
        assert!(s.keep(&w));
        let quiet = Settings {
            quiet: true,
            ..Default::default()
        };
        assert!(s.choose(quiet));
        disk.0.borrow_mut().broken = false;
        // 설정만 바뀌어도 밀린 진행까지 쓴다.
        assert!(s.choose(Settings::default()));
        assert!(disk.progress().contains("deaths=2\n"));
        disk.0.borrow_mut().broken = true;
        w.route.deaths = 3;
        assert!(!s.keep(&w));
    }
    #[test]
    fn settings_write_only_what_was_chosen() {
        let disk = Shared::default();
        let mut s = disk.open();
        assert!(s.choose(Settings::default()));
        assert_eq!(disk.writes(), 0);
        let large = Settings {
            large: true,
            ..Default::default()
        };
        assert!(s.choose(large));
        assert_eq!(disk.0.borrow().text[1], "large=1\nv=1\n");
        assert_eq!(disk.open().settings(), large);
        assert!(s.restart());
        assert_eq!(disk.open().settings(), large);
        assert!(s.choose(Settings::default()));
        assert_eq!(disk.0.borrow().text[1], "large=0\nv=1\n");
    }
    #[test]
    fn files_replace_and_remove_and_report_errors() {
        let dir = std::env::temp_dir().join(format!("fall-city-{}", std::process::id()));
        let p = dir.join("deep/save.txt");
        assert_eq!(native::read(&p), "");
        native::write(&p, "").unwrap();
        native::write(&p, "v=1\n").unwrap();
        native::write(&p, "v=3\nchapter=5\nat=b\n").unwrap();
        assert_eq!(native::read(&p), "v=3\nchapter=5\nat=b\n");
        assert!(!p.with_extension("part").exists());
        std::fs::write(&p, b"at=c\n\xff\xfe\n").unwrap();
        assert!(native::read(&p).starts_with("at=c\n"));
        // 파일이 있어야 할 폴더 자리에 파일이 있으면 실패로 알린다.
        assert!(native::write(&p.join("save.txt"), "v=1\n").is_err());
        native::write(&p, "").unwrap();
        assert!(!p.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
