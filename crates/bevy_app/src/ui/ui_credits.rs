use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::{UI_MUTED, UI_OUTLINE};
use crate::shared::display::spawn_layout_area;
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::{spawn_overlay, OverlayRoot};
use crate::ui::ui_panel::{spawn_cartoon_panel_with, PANEL_COMPACT};

const CREDITS: [(&str, &str); 3] = [
    ("DESIGN AND PROGRAMMING", "Sdrucito"),
    ("MADE WITH", "Bevy (Rust)"),
    ("PIECE ART", "Joszs"),
];

const PANEL_WIDTH: f32 = 320.0;
const TITLE_FONT_SIZE: f32 = 36.0;
const CAPTION_FONT_SIZE: f32 = 16.0;
const NAME_FONT_SIZE: f32 = 28.0;
const BUTTON_SIZE: Vec2 = Vec2::new(256.0, 56.0);
const BUTTON_FONT_SIZE: f32 = 24.0;

const CORNER_SIZE: Vec2 = Vec2::new(132.0, 48.0);
const CORNER_FONT_SIZE: f32 = 22.0;
const CORNER_RIGHT: f32 = 12.0;
const CORNER_BOTTOM: f32 = 18.0;

pub struct CreditsPlugin;

impl Plugin for CreditsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::MainMenu), spawn_corner_button)
            .add_systems(Update, credits_buttons.run_if(in_state(AppState::MainMenu)))
            .add_systems(OnExit(AppState::MainMenu), despawn_corner_button);
    }
}

#[derive(Component)]
struct CreditsCorner;

#[derive(Component)]
struct CreditsOpen;

#[derive(Component)]
struct CreditsBack;

fn spawn_corner_button(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");

    spawn_layout_area(&mut commands, CreditsCorner, |area| {
        area.spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(CORNER_RIGHT),
            bottom: Val::Px(CORNER_BOTTOM),
            ..default()
        })
            .with_children(|slot| {
                spawn_cartoon_button(slot, font, "Credits", CreditsOpen,
                                     CartoonButtonKind::Secondary, CORNER_SIZE, CORNER_FONT_SIZE);
            });
    });
}

fn despawn_corner_button(mut commands: Commands, corners: Query<Entity, With<CreditsCorner>>) {
    for corner in &corners {
        commands.entity(corner).despawn();
    }
}

fn credits_buttons(
    mut clicks: MessageReader<ButtonClicked>,
    open: Query<(), With<CreditsOpen>>,
    back: Query<(), With<CreditsBack>>,
    overlays: Query<Entity, With<OverlayRoot>>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    for click in clicks.read() {
        if open.contains(click.0) {
            if overlays.is_empty() {
                spawn_credits(&mut commands, &asset_server);
            }
        } else if back.contains(click.0) {
            for overlay in &overlays {
                commands.entity(overlay).despawn();
            }
        }
    }
}

fn spawn_credits(commands: &mut Commands, asset_server: &AssetServer) {
    let font: Handle<Font> = asset_server.load("fonts/Fredoka-Bold.ttf");

    spawn_overlay(commands, |overlay| {
        spawn_cartoon_panel_with(overlay, PANEL_WIDTH, PANEL_COMPACT, |panel| {
            panel.spawn((
                Text::new("Credits"),
                TextFont { font: font.clone(), font_size: TITLE_FONT_SIZE, ..default() },
                TextColor(UI_OUTLINE),
            ));

            for (caption, name) in CREDITS {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|line| {
                        line.spawn((
                            Text::new(caption),
                            TextFont { font: font.clone(), font_size: CAPTION_FONT_SIZE, ..default() },
                            TextColor(UI_MUTED),
                        ));
                        line.spawn((
                            Text::new(name),
                            TextFont { font: font.clone(), font_size: NAME_FONT_SIZE, ..default() },
                            TextColor(UI_OUTLINE),
                        ));
                    });
            }

            spawn_cartoon_button(panel, font, "Back", CreditsBack,
                                 CartoonButtonKind::Secondary, BUTTON_SIZE, BUTTON_FONT_SIZE);
        });
    });
}