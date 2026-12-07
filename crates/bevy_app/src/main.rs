mod gameplay;
mod ui;
mod shared;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use crate::shared::display::{DisplayPlugin, LOGICAL_SIZE};
use crate::gameplay::game_flow::GamePlugin;
use crate::ui::ui_game_over::GameOverPlugin;
use crate::ui::ui_main_menu::MainMenuPlugin;
use crate::ui::ui_play_menu::PlayMenuPlugin;
use crate::ui::ui_button::UIButtonPlugin;
use crate::ui::ui_cartoon_button::CartoonButtonPlugin;
use crate::ui::ui_credits::CreditsPlugin;
use crate::ui::ui_hud::HudPlugin;
use crate::ui::ui_options::OptionsPlugin;
use crate::ui::ui_overlay::OverlayPlugin;
use crate::ui::ui_pause_menu::PauseMenuPlugin;
use crate::ui::ui_rules::RulesPlugin;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
enum AppState {
    #[default]
    MainMenu,
    PlayMenu,
    InGame,
    GameOver,
}

fn main() {
    App::new()
        .add_plugins(EmbeddedAssetPlugin{
            mode: PluginMode::ReplaceDefault
        })
        .add_plugins(DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Noughts and Pawns".to_string(),
                    resolution: WindowResolution::new(LOGICAL_SIZE.x as u32, LOGICAL_SIZE.y as u32),
                    resizable: false,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_linear())
        )

        .init_state::<AppState>()
        .add_plugins((DisplayPlugin, MainMenuPlugin, PlayMenuPlugin, UIButtonPlugin, CartoonButtonPlugin,
                      GamePlugin, GameOverPlugin, HudPlugin, OverlayPlugin, PauseMenuPlugin, RulesPlugin, OptionsPlugin, CreditsPlugin))
        .run();
}