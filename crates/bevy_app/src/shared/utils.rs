use bevy::prelude::*;
use crate::shared::pointer::Pointer;
use crate::shared::constants::{CELL_SIZE, GRID_NUMBER, HALF_BOARD_PIXEL_SIZE};


const BOARD_CENTER_Y: f32 = 16.0;

pub fn board_center() -> Vec2 {
    Vec2::new(0.0, BOARD_CENTER_Y)
}


pub fn pointer_to_world(pointer: &Pointer, camera_q: &Query<(&Camera, &GlobalTransform)>) -> Option<Vec2> {
    let position = pointer.position()?;

    let (camera, camera_transform) = camera_q.single().ok()?;

    let world = camera.viewport_to_world_2d(camera_transform, position).ok()?;
    Some(world + pointer.hold_offset())
}
pub fn world_to_cell(world: Vec2) -> Option<(i32, i32)> {
    let local = world - board_center();
    let x = ((local.x + HALF_BOARD_PIXEL_SIZE) / CELL_SIZE).floor() as i32;
    let y = ((local.y + HALF_BOARD_PIXEL_SIZE) / CELL_SIZE).floor() as i32;

    if x >= 0 && x < GRID_NUMBER as i32 && y >= 0 && y < GRID_NUMBER as i32 {
        Some((x, y))
    } else {
        None
    }
}
pub fn cell_to_world(x: i32, y: i32) -> Vec2 {
    let world_x = x as f32 * CELL_SIZE - HALF_BOARD_PIXEL_SIZE + CELL_SIZE / 2.0;
    let world_y = y as f32 * CELL_SIZE - HALF_BOARD_PIXEL_SIZE + CELL_SIZE / 2.0;

    board_center() + Vec2::new(world_x, world_y)
}