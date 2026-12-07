use bevy::camera::ScalingMode;
use bevy::prelude::*;
use super::super::shared::constants::{WINDOW_WIDTH, WINDOW_HEIGHT, BACKGROUND_Z, BLACK_RESERVE_X, BOARD_PIXEL_SIZE, UI_CREAM, WHITE_RESERVE_X};
use super::super::shared::utils::board_center;

const BOARD_FRAME: f32 = 4.0;

const RESERVE_PANEL_SIZE: Vec2 = Vec2::new(120.0, 392.0);

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(ClearColor(UI_CREAM))
            .add_systems(Startup, setup_board);
    }
}
fn setup_board(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Camera
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: WINDOW_WIDTH as f32,
                height: WINDOW_HEIGHT as f32,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::default(),
        GlobalTransform::default(),
    ));

    let bg_handle = asset_server.as_ref().load("ui/menu_background.png");

    commands.spawn((
        Sprite {
            image: bg_handle,
            custom_size: Some(Vec2::new(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32)),
            ..default()
        },
        Transform::from_xyz(0., 0., BACKGROUND_Z),
        GlobalTransform::default(),
    ));

    // Board
    let board_handle = asset_server.as_ref().load("sprites/board_no_line.png");

    commands.spawn((
        Sprite {
            image: board_handle,
            custom_size: Some(Vec2::splat(BOARD_PIXEL_SIZE + 2.0 * BOARD_FRAME)),
            ..default()
        },
        Transform::from_translation(board_center().extend(0.0)),
        GlobalTransform::default(),
    ));

    let panel_handle = asset_server.as_ref().load("sprites/reserve_panel.png");
    for x in [WHITE_RESERVE_X, BLACK_RESERVE_X] {
        commands.spawn((
            Sprite {
                image: panel_handle.clone(),
                custom_size: Some(RESERVE_PANEL_SIZE),
                ..default()
            },
            Transform::from_translation(Vec3::new(x, board_center().y, 0.0)),
            GlobalTransform::default(),
        ));
    }
}