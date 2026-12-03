use std::time::Duration;
use bevy::prelude::*;
use game_core::game::player::Player;
use crate::AppState;
use crate::gameplay::game_flow::GameStateRes;
use crate::shared::game_overlay::GameOverlay;
use crate::shared::game_settings::GameSettings;

pub struct TurnTimerPlugin;

impl Plugin for TurnTimerPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<TurnTimer>()
            .add_systems(OnEnter(AppState::InGame), start_timer)
            .add_systems(Update, tick_timer.run_if(in_state(AppState::InGame).and(in_state(GameOverlay::None))));
    }
}

#[derive(Resource, Default)]
pub struct TurnTimer {
    clock: Option<Timer>,
    turn: Option<Player>,
}

impl TurnTimer {
    fn start(&mut self, limit_seconds: Option<u32>) {
        self.clock = limit_seconds.map(|seconds| Timer::from_seconds(seconds as f32, TimerMode::Once));
        self.turn = None;
    }

    fn tick(&mut self, delta: Duration, turn: Player) -> bool {
        let Some(clock) = self.clock.as_mut() else {
            return false;
        };

        if self.turn != Some(turn) {
            self.turn = Some(turn);
            clock.reset();
            return false;
        }

        if clock.tick(delta).is_finished() {
            clock.reset();
            return true;
        }
        false
    }


    pub fn seconds_shown(&self, player: Player, to_move: Player) -> Option<u32> {
        let clock = self.clock.as_ref()?;
        let seconds = if player == to_move {
            clock.remaining_secs()
        } else {
            clock.duration().as_secs_f32()
        };
        Some(seconds.ceil() as u32)
    }
}

fn start_timer(mut timer: ResMut<TurnTimer>, settings: Res<GameSettings>) {
    timer.start(settings.timer_seconds());
}

fn tick_timer(time: Res<Time>, mut timer: ResMut<TurnTimer>, mut game: ResMut<GameStateRes>) {
    if game.state.is_over() {
        return;
    }

    if timer.tick(time.delta(), game.state.current_player) {
        // Only now is the game state touched: writing it every frame would make
        // `show_valid_moves` redo its work every frame.
        game.state.switch_turn();
    }
}