use bevy::prelude::*;
use game_core::game::rules::winning_line;
use crate::AppState;
use crate::gameplay::game_flow::GameStateRes;
use crate::shared::constants::{CELL_SIZE, HIGHLIGHT_Z, UI_OUTLINE};
use crate::shared::utils::cell_to_world;

const WIN_CELL: Color = Color::srgb_u8(0xF2, 0xB6, 0x32);
const WIN_OUTLINE: f32 = 4.0;
const WIN_CELL_Z: f32 = HIGHLIGHT_Z - 1.0;

pub struct BoardMarksPlugin;

impl Plugin for BoardMarksPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::GameOver), mark_winning_line)
            .add_systems(OnExit(AppState::GameOver), clear_winning_line);
    }
}

#[derive(Component)]
struct WinningCell;

fn mark_winning_line(mut commands: Commands, game: Res<GameStateRes>) {
    let Some(winner) = game.state.winner else {
        return;
    };
    let Some(line) = winning_line(&game.state, winner) else {
        return;
    };

    for cell in line {
        let center = cell_to_world(cell.x as i32, cell.y as i32);
        commands
            .spawn((
                Sprite::from_color(UI_OUTLINE, Vec2::splat(CELL_SIZE)),
                Transform::from_translation(center.extend(WIN_CELL_Z)),
                WinningCell,
            ))
            .with_children(|outline| {
                outline.spawn((
                    Sprite::from_color(WIN_CELL, Vec2::splat(CELL_SIZE - 2.0 * WIN_OUTLINE)),
                    Transform::from_xyz(0.0, 0.0, 0.1),
                ));
            });
    }
}

fn clear_winning_line(mut commands: Commands, cells: Query<Entity, With<WinningCell>>) {
    for entity in &cells {
        commands.entity(entity).despawn();
    }
}