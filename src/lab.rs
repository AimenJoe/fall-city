use crate::{input::Ui, tuning::Tuning};
pub struct Lab {
    pub enabled: bool,
    pub row: usize,
    pub tuning: Tuning,
    pub preset: char,
}
impl Lab {
    pub fn new() -> Self {
        Self {
            enabled: true,
            row: 0,
            tuning: Tuning::default(),
            preset: 'A',
        }
    }
    pub fn apply(&mut self, ui: &Ui) {
        if ui.toggle {
            self.preset = if self.preset == 'A' { 'B' } else { 'A' };
            self.tuning = if self.preset == 'A' {
                Tuning::a()
            } else {
                Tuning::b()
            };
        }
        if ui.row {
            self.row = (self.row + 1) % 10
        }
        let delta = ui.increase as i16 - ui.decrease as i16;
        if delta != 0 {
            let t = &mut self.tuning;
            let adjust = |v: u8, lo: i16, hi: i16| (v as i16 + delta).clamp(lo, hi) as u8;
            match self.row {
                0 => t.windup = adjust(t.windup, 2, 12),
                1 => t.active = adjust(t.active, 2, 8),
                2 => t.recovery = adjust(t.recovery, 3, 22),
                3 => t.hitstop = adjust(t.hitstop, 0, 8),
                4 => t.dash_invul = adjust(t.dash_invul, 0, 11),
                5 => t.dash_cooldown = adjust(t.dash_cooldown, 15, 60),
                7 => t.launch = (t.launch + delta as f32 * 0.5).clamp(15., 17.),
                8 => t.variable = delta > 0,
                9 => t.camera = (t.camera + delta as f32 * 2.).clamp(0., 16.),
                _ => t.reach = (t.reach + delta as f32 * 3.).clamp(28., 96.),
            };
        }
        if ui.export {
            println!("{}", self.tuning.export());
        }
    }
    pub fn rows(&self) -> [(&str, String); 10] {
        let t = self.tuning;
        [
            ("Windup", t.windup.to_string()),
            ("Active", t.active.to_string()),
            ("Recovery", t.recovery.to_string()),
            ("Hitstop", t.hitstop.to_string()),
            ("Dash i-frames", t.dash_invul.to_string()),
            ("Dash cooldown", t.dash_cooldown.to_string()),
            ("Reach", t.reach.to_string()),
            ("Lift floor", t.launch.to_string()),
            ("Speed bonus", t.variable.to_string()),
            ("Camera px", t.camera.to_string()),
        ]
    }
}
