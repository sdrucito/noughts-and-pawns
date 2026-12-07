mod corner_buttons;
mod message_line;
mod player_card;

use bevy::prelude::*;
use game_core::game::player::Player;
use crate::AppState;
use crate::shared::game_settings::GameSettings;
use crate::ui::ui_overlay::game_screen;
use crate::ui::ui_toasts::update_toasts;
use corner_buttons::{hud_buttons, spawn_corner_buttons};
use message_line::{reset_message, show_refusals, spawn_message_line, MessageLineBox};
use player_card::{spawn_player_card, update_cards, update_clocks};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::InGame), (cleanup_hud, setup_hud).chain())
            .add_systems(OnEnter(AppState::MainMenu), cleanup_hud)
            .add_systems(OnEnter(AppState::GameOver), hide_message_line)
            .add_systems(Update, (update_cards, update_clocks)
                .run_if(in_state(AppState::InGame).or(in_state(AppState::GameOver))))
            .add_systems(Update, (hud_buttons, update_toasts).run_if(game_screen))
            .add_systems(Update, (show_refusals, reset_message).run_if(in_state(AppState::InGame)));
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

fn hide_message_line(mut lines: Query<&mut Node, With<MessageLineBox>>) {
    for mut node in &mut lines {
        node.display = Display::None;
    }
}

fn cleanup_hud(mut commands: Commands, query: Query<Entity, With<Hud>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}