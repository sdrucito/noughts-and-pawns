use bevy::prelude::*;
use game_core::game::errors::MoveError;
use game_core::game::game_state::Position;
use game_core::game::rules::Move;
use super::super::shared::constants::{DRAGGING_PIECE_Z, PIECE_Z};
use super::super::shared::utils::{cell_to_world, world_to_cell};
use crate::gameplay::pieces::{reserve_position, BoardPosition, PieceVisual, PIECE_HIT_RADIUS};
use crate::gameplay::game_flow::{GameOverEvent, GameStateRes, MoveRefused};
use crate::AppState;
use crate::shared::game_overlay::GameOverlay;
use crate::shared::pointer::Pointer;
use crate::shared::utils::pointer_to_world;

pub struct DragAndDropPlugin;
impl Plugin for DragAndDropPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<DragState>()
            .add_systems(Update, (
                select_piece,
                drag_piece,
                drop_piece
            ).chain().run_if(in_state(AppState::InGame).and(in_state(GameOverlay::None))))
            .add_systems(OnExit(GameOverlay::None), cancel_drag);
    }
}

#[derive(Resource, Default)]
struct DragState {
    selected: Option<Entity>,
    original_position: Option<Vec3>
}
impl DragState {
    pub fn rollback_position(&mut self, pieces: &mut Query<(Entity, &mut Transform, &PieceVisual, Option<&mut BoardPosition>)>) {
        if let Some(entity) = self.selected {
            if let Some(original) = self.original_position {
                if let Ok((_, mut transform, _, _)) =
                    pieces.get_mut(entity)
                {
                    transform.translation = original;
                }
            }
        }
        self.clear();
    }

    pub fn clear(&mut self) {
        self.selected = None;
        self.original_position = None;
    }
}

fn cancel_drag(mut drag_state: ResMut<DragState>, mut pieces: Query<(Entity, &mut Transform, &PieceVisual, Option<&mut BoardPosition>)>) {
    drag_state.rollback_position(&mut pieces);
}

fn select_piece(pointer: Res<Pointer>, camera_q: Query<(&Camera, &GlobalTransform)>,
    mut pieces: Query<(Entity, &mut Transform, &PieceVisual)>, mut drag_state: ResMut<DragState>,
    game_state: Res<GameStateRes>, mut refused: MessageWriter<MoveRefused>) {
    // Pointer position checks
    if !pointer.just_pressed() {
        return;
    }
    let Some(world) = pointer_to_world(&pointer, &camera_q) else {
        return;
    };

    // Selection
    for (entity, mut transform, visual) in &mut pieces {
        if world.distance(transform.translation.truncate()) < PIECE_HIT_RADIUS {
            if visual.owner != game_state.state.current_player {
                refused.write(MoveRefused { reason: MoveError::NotYourPiece });
                return;
            }

            drag_state.selected = Some(entity);
            drag_state.original_position = Some(transform.translation);
            transform.translation.z = DRAGGING_PIECE_Z;

            info!("{:?} selected a {:?}", visual.owner, visual.kind);

            break;
        }
    }
}

fn drag_piece(mut drag_state: ResMut<DragState>, pointer: Res<Pointer>, camera_q: Query<(&Camera, &GlobalTransform)>,
    mut pieces: Query<(Entity, &mut Transform, &PieceVisual, Option<&mut BoardPosition>)>, game_state: Res<GameStateRes>) {
    let Some(entity) = drag_state.selected else {
        return;
    };

    // The turn passed while the piece was in hand (the time ran out): it goes back.
    let still_its_turn = pieces
        .get_mut(entity)
        .is_ok_and(|(_, _, visual, _)| visual.owner == game_state.state.current_player);
    if !still_its_turn {
        drag_state.rollback_position(&mut pieces);
        return;
    }

    if let Some(world) = pointer_to_world(&pointer, &camera_q) {
        if let Ok((_, mut transform, _, _)) = pieces.get_mut(entity) {
            transform.translation.x = world.x;
            transform.translation.y = world.y;
        }
    }
}
fn drop_piece(pointer: Res<Pointer>, camera_q: Query<(&Camera, &GlobalTransform)>,
    mut commands: Commands, mut pieces: Query<(Entity, &mut Transform, &PieceVisual, Option<&mut BoardPosition>)>,
    mut drag_state: ResMut<DragState>, mut game_state: ResMut<GameStateRes>, mut game_over_writer: MessageWriter<GameOverEvent>,
    mut refused: MessageWriter<MoveRefused>) {
    if pointer.just_canceled() {
        drag_state.rollback_position(&mut pieces);
        return;
    }
    if !pointer.just_released() {
        return;
    }
    let Some(entity) = drag_state.selected else {
        return;
    };
    let Some(world) = pointer_to_world(&pointer, &camera_q) else {
        drag_state.rollback_position(&mut pieces);
        return;
    };
    let Some((x, y)) = world_to_cell(world) else {
        drag_state.rollback_position(&mut pieces);
        return;
    };
    let target_pos = Position { x: x as usize, y: y as usize };


    // Check if another piece already occupies the target cell (possible capture)
    let captured_entity = pieces
        .iter()
        .find(|(other_entity, _, _, other_board_pos)| {
            if *other_entity == entity {
                return false;
            }
            if let Some(pos) = other_board_pos {
                pos.x == x && pos.y == y
            } else {
                false
            }
        })
        .map(|(e, _, _, _)| e);

    let (visual_kind, visual_owner, old_board_pos, _original_translation) = {
        let Ok((_, transform, visual, board_pos)) = pieces.get_mut(entity)
        else {
            drag_state.clear();
            return;
        };
        (visual.kind, visual.owner, board_pos.map(|p| (p.x, p.y)), transform.translation)
    };

    // The turn passed while the piece was in hand (the time ran out)
    if visual_owner != game_state.state.current_player {
        drag_state.rollback_position(&mut pieces);
        return;
    }

    // Apply move
    let result = if let Some((old_x, old_y)) = old_board_pos {
        game_core::game::rules::apply_move(
            &mut game_state.state,
            Move::MovePiece {
                from: Position {x: old_x as usize, y: old_y as usize},
                to: target_pos
            }
        )
    } else {
        game_core::game::rules::apply_move(
            &mut game_state.state,
            Move::PlacePiece {
                kind: visual_kind,
                position: target_pos
            }
        )
    };

    match result {
        Ok(_) => {
            info!("Move successful to ({}, {})", x, y);
            // Handle captured piece
            if let Some(captured) = captured_entity {
                if let Ok((_, mut captured_transform, captured_visual, _)) = pieces.get_mut(captured){
                    captured_transform.translation = reserve_position(captured_visual.owner, captured_visual.kind);
                }
                commands.entity(captured).remove::<BoardPosition>();
            }

            // Handle moved piece
            if let Ok((_, mut transform, _, _)) = pieces.get_mut(entity) {
                transform.translation = cell_to_world(x, y).extend(PIECE_Z);
            }

            commands.entity(entity).insert(BoardPosition { x, y });

            if let Some(winner) = game_state.state.winner {
                info!("Game over! Winner: {:?}", winner);
                game_over_writer.write(GameOverEvent { winner });
            }
        }

        Err(err) => {
            refused.write(MoveRefused { reason: err });
            drag_state.rollback_position(&mut pieces);
        }
    }

    drag_state.clear();
}