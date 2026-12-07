#[cfg(not(target_arch = "wasm32"))]
mod resolution;

use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::UI_OUTLINE;
use crate::shared::game_overlay::GameOverlay;
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::{game_screen, spawn_overlay, OverlayRoot};
use crate::ui::ui_panel::{spawn_cartoon_panel_with, PANEL_COMPACT};

#[cfg(not(target_arch = "wasm32"))]
pub use resolution::no_resolution_dialog;

#[cfg(target_arch = "wasm32")]
pub fn no_resolution_dialog() -> bool {
    true
}

const PANEL_WIDTH: f32 = 320.0;
const BUTTON_SIZE: Vec2 = Vec2::new(256.0, 56.0);
const BUTTON_FONT_SIZE: f32 = 24.0;
const TITLE_FONT_SIZE: f32 = 36.0;

#[cfg(not(target_arch = "wasm32"))]
const BODY_GAP: f32 = 16.0;

pub struct OptionsPlugin;

impl Plugin for OptionsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_message::<OpenOptions>()
            .add_systems(OnEnter(GameOverlay::Options), show_options_in_game)
            .add_systems(Update, show_options_in_menu.run_if(in_state(AppState::MainMenu)))
            .add_systems(Update, back_button.run_if(in_state(AppState::MainMenu).or(game_screen)));

        #[cfg(not(target_arch = "wasm32"))]
        resolution::build(app);
    }
}

#[derive(Message)]
pub struct OpenOptions;

#[derive(Component)]
struct OptionsBack;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
struct OptionsBody;

fn show_options_in_game(mut commands: Commands, asset_server: Res<AssetServer>) {
    spawn_options(&mut commands, &asset_server);
}

fn show_options_in_menu(mut requests: MessageReader<OpenOptions>, mut commands: Commands, asset_server: Res<AssetServer>) {
    if requests.read().count() > 0 {
        spawn_options(&mut commands, &asset_server);
    }
}

fn spawn_options(commands: &mut Commands, asset_server: &AssetServer) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");

    spawn_overlay(commands, |overlay| {
        spawn_cartoon_panel_with(overlay, PANEL_WIDTH, PANEL_COMPACT, |panel| {
            panel.spawn((
                Text::new("Options"),
                TextFont { font: font.clone(), font_size: TITLE_FONT_SIZE, ..default() },
                TextColor(UI_OUTLINE),
            ));

            #[cfg(not(target_arch = "wasm32"))]
            panel.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(BODY_GAP),
                    ..default()
                },
                OptionsBody,
            ));

            spawn_cartoon_button(panel, font, "Back", OptionsBack,
                CartoonButtonKind::Secondary, BUTTON_SIZE, BUTTON_FONT_SIZE);
        });
    });
}

fn back_button(mut clicks: MessageReader<ButtonClicked>, buttons: Query<(), With<OptionsBack>>, app_state: Res<State<AppState>>, overlays: Query<Entity,
    With<OverlayRoot>>, mut next_overlay: ResMut<NextState<GameOverlay>>, mut commands: Commands) {
    for click in clicks.read() {
        if !buttons.contains(click.0) {
            continue;
        }

        if *app_state.get() == AppState::MainMenu {
            for overlay in &overlays {
                commands.entity(overlay).despawn();
            }
        } else {
            next_overlay.set(GameOverlay::Menu);
        }
    }
}