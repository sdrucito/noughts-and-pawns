use bevy::prelude::*;
use game_core::game::errors::MoveError;
use game_core::game::game_state::GameState;
use game_core::game::player::Player;
use crate::AppState;
use crate::shared::pointer::PointerPlugin;
use crate::gameplay::board::BoardPlugin;
use crate::gameplay::board_marks::BoardMarksPlugin;
use crate::gameplay::drag_and_drop::DragAndDropPlugin;
use crate::gameplay::hovering::{HighlightPlugin, ValidMovesPlugin};
use crate::gameplay::pieces::PiecesPlugin;
use crate::gameplay::turn_timer::TurnTimerPlugin;

#[derive(Resource)]
pub struct GameStateRes {
    pub state: GameState,
}
impl Default for GameStateRes {
    fn default() -> Self {
        Self {
            state: GameState::new(),
        }
    }
}


pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins((
                PointerPlugin,
                BoardPlugin,
                BoardMarksPlugin,
                PiecesPlugin,
                HighlightPlugin,
                DragAndDropPlugin,
                ValidMovesPlugin,
                TurnTimerPlugin,
            ))
            .init_resource::<GameStateRes>()
            .add_message::<GameOverEvent>()
            .add_message::<MoveRefused>()
            .add_systems(OnEnter(AppState::InGame), setup_game)
            .add_systems(OnExit(AppState::InGame), cleanup_game);
    }
}

fn setup_game(mut game_state: ResMut<GameStateRes>) {
    info!("Entering InGame state");
    game_state.state = GameState::new();
}

fn cleanup_game() {
    info!("Leaving InGame state");
}

#[derive(Message)]
pub struct GameOverEvent {
    pub winner: Player,
}

#[derive(Message)]
pub struct MoveRefused {
    pub reason: MoveError,
}