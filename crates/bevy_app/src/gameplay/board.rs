use bevy::prelude::*;
use super::super::shared::constants::{BACKGROUND_Z, BLACK_RESERVE_X, UI_CREAM, WHITE_RESERVE_X};
use super::super::shared::display::{tier_sprite, CoverBackground, DisplayTier};
use super::super::shared::utils::board_center;
use crate::AppState;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(ClearColor(UI_CREAM))
            .add_systems(Startup, setup_board)
            .add_systems(Update, update_board_visibility.run_if(state_changed::<AppState>));
    }
}

/// The board and the reserve panels
#[derive(Component)]
struct BoardArt;

fn setup_board(mut commands: Commands, asset_server: Res<AssetServer>, tier: Res<DisplayTier>) {
    commands.spawn((tier_sprite(*tier, &asset_server, "ui/menu_background.png", Vec3::new(0.0, 0.0, BACKGROUND_Z)), CoverBackground));
    commands.spawn((
        tier_sprite(*tier, &asset_server, "ui/board.png", board_center().extend(0.0)),
        Visibility::Hidden,
        BoardArt,
    ));

    for x in [WHITE_RESERVE_X, BLACK_RESERVE_X] {
        commands.spawn((
            tier_sprite(*tier, &asset_server, "ui/reserve_panel.png", Vec3::new(x, board_center().y, 0.0)),
            Visibility::Hidden,
            BoardArt,
        ));
    }
}

fn update_board_visibility(state: Res<State<AppState>>, mut art: Query<&mut Visibility, With<BoardArt>>) {
    let wanted = match state.get() {
        AppState::InGame | AppState::GameOver => Visibility::Inherited,
        _ => Visibility::Hidden,
    };
    for mut visibility in &mut art {
        visibility.set_if_neq(wanted);
    }
}