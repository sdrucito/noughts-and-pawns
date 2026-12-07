use bevy::prelude::*;
use bevy::ui::{FocusPolicy, GlobalZIndex};
use crate::AppState;
use crate::shared::game_overlay::GameOverlay;
use crate::ui::ui_options::no_resolution_dialog;

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_state::<GameOverlay>()
            .add_systems(Update, escape_key.run_if(game_screen.and(no_resolution_dialog)));

        for overlay in GameOverlay::PANELS {
            app.add_systems(OnExit(overlay), despawn_overlay);
        }
    }
}

pub fn game_screen(state: Res<State<AppState>>) -> bool {
    matches!(state.get(), AppState::InGame | AppState::GameOver)
}

#[derive(Component)]
pub struct OverlayRoot;

pub fn spawn_overlay(commands: &mut Commands, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba_u8(0x2B, 0x1D, 0x12, 128)),
            FocusPolicy::Block,
            GlobalZIndex(10),
            OverlayRoot,
        ))
        .with_children(content);
}

fn despawn_overlay(mut commands: Commands, roots: Query<Entity, With<OverlayRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

fn escape_key(keys: Res<ButtonInput<KeyCode>>, overlay: Res<State<GameOverlay>>, mut next_overlay: ResMut<NextState<GameOverlay>>) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }

    next_overlay.set(match overlay.get() {
        GameOverlay::None => GameOverlay::Menu,
        other => other.back(),
    });
}