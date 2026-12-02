use bevy::prelude::*;

/// Who plays against whom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    TwoPlayers,
    VsAi,
}

/// Time limit presets of the Play menu, in seconds. `None` means no timer.
pub const TIMER_OPTIONS: [Option<u32>; 5] = [None, Some(15), Some(30), Some(60), Some(120)];

/// Choices made in the Play menu. The menu writes them, the game reads them
/// when it starts.
#[derive(Resource, Debug, Clone, Default)]
pub struct GameSettings {
    pub mode: GameMode,
    /// Only meaningful in `GameMode::VsAi`.
    pub human_plays_black: bool,
    /// Index into `TIMER_OPTIONS`.
    pub timer_index: usize,
}

impl GameSettings {
    pub fn timer_seconds(&self) -> Option<u32> {
        TIMER_OPTIONS[self.timer_index]
    }

    pub fn timer_label(&self) -> String {
        match self.timer_seconds() {
            None => "No Timer".to_string(),
            Some(seconds) => format!("{seconds} seconds"),
        }
    }
}