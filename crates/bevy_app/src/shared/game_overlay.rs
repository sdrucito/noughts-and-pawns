use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameOverlay {
    #[default]
    None,
    Menu,
    Confirm(Confirm),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Confirm {
    Restart,
    MainMenu,
}