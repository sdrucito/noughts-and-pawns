use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameOverlay {
    #[default]
    None,
    Menu,
    Rules { from_menu: bool },
    Options,
    Confirm(Confirm),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Confirm {
    Restart,
    MainMenu,
}

impl GameOverlay {
    pub const PANELS: [GameOverlay; 6] = [
        GameOverlay::Menu,
        GameOverlay::Options,
        GameOverlay::Rules { from_menu: false },
        GameOverlay::Rules { from_menu: true },
        GameOverlay::Confirm(Confirm::Restart),
        GameOverlay::Confirm(Confirm::MainMenu),
    ];

    /// One step back: where Esc (and "Got it", "No") lead.
    pub fn back(self) -> GameOverlay {
        match self {
            GameOverlay::None | GameOverlay::Menu | GameOverlay::Rules { from_menu: false } => GameOverlay::None,
            GameOverlay::Rules { from_menu: true } | GameOverlay::Options | GameOverlay::Confirm(_) => GameOverlay::Menu,
        }
    }
}