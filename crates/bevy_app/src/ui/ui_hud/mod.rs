mod corner_buttons;
mod message_line;
mod player_card;

use bevy::prelude::*;
use game_core::game::player::Player;
use crate::AppState;
use crate::shared::game_settings::GameSettings;
use crate::ui::ui_toasts::update_toasts;
use corner_buttons::{hud_buttons, spawn_corner_buttons, CornerSlot};
use message_line::{reset_message, show_refusals, spawn_message_line, MessageLineBox};
use player_card::{spawn_player_card, update_cards, update_clocks};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::InGame), (cleanup_hud, setup_hud).chain())
            .add_systems(OnEnter(AppState::MainMenu), cleanup_hud)
            .add_systems(OnEnter(AppState::GameOver), hide_controls)
            .add_systems(Update, (update_cards, update_clocks)
                .run_if(in_state(AppState::InGame).or(in_state(AppState::GameOver))))
            .add_systems(Update, (hud_buttons, update_toasts, show_refusals, reset_message)
                .run_if(in_state(AppState::InGame)));
    }
}

#[derive(Component)]
struct Hud;

fn setup_hud(mut commands: Commands, asset_server: Res<AssetServer>, settings: Res<GameSettings>) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Hud,
        ))
        .with_children(|hud| {
            spawn_player_card(hud, font.clone(), &settings, Player::White);
            spawn_player_card(hud, font.clone(), &settings, Player::Black);
            spawn_corner_buttons(hud, font.clone());
            spawn_message_line(hud, font);
        });
}

type HiddenAtTheEnd = Or<(With<MessageLineBox>, With<CornerSlot>)>;

fn hide_controls(mut nodes: Query<&mut Node, HiddenAtTheEnd>) {
    for mut node in &mut nodes {
        node.display = Display::None;
    }
}

fn cleanup_hud(mut commands: Commands, query: Query<Entity, With<Hud>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}