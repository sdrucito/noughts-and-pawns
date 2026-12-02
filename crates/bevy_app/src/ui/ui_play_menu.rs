use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::{UI_BROWN, UI_CREAM, UI_MUTED, UI_OUTLINE, UI_PANEL};
use crate::ui::ui_toasts::{spawn_toast, update_toasts};
use crate::ui::ui_button::{spawn_arrow_button, spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_panel::spawn_cartoon_panel;

pub struct PlayMenuPlugin;

impl Plugin for PlayMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::PlayMenu), setup_play_menu)
            .add_systems(Update,(play_menu_interactions, update_toasts, update_checkbox_visuals)
                .run_if(in_state(AppState::PlayMenu)))
            .add_systems(OnExit(AppState::PlayMenu), cleanup_play_menu);
    }
}

#[derive(Component)]
struct PlayMenu;

#[derive(Component)]
enum PlayMenuButton {
    VsPlayer,
    VsAI,
    Back,
}

#[derive(Component)]
struct PlayAsBlackCheckbox {
    enabled: bool,
}

#[derive(Component)]
struct CheckboxSquare;

#[derive(Component)]
struct TimerLabel {
    index: usize,
}

#[derive(Component)]
enum TimerArrow {
    Previous,
    Next,
}

const TIMER_VALUES: [&str; 5] = [
    "No Timer",
    "15 seconds",
    "30 seconds",
    "60 seconds",
    "120 seconds",
];
const BUTTON_SIZE: Vec2 = Vec2::new(320.0, 68.0);
const BUTTON_FONT_SIZE: f32 = 30.0;

fn setup_play_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");
    let background = asset_server.load("ui/menu_background.png");

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(22.0),
                ..default()
            },
            BackgroundColor(UI_CREAM), // shown only if the image is missing
            ImageNode::new(background),
            PlayMenu,
        ))
        .with_children(|parent| {
            spawn_cartoon_panel(parent, BUTTON_SIZE.x, |panel| {
                // Heading
                panel.spawn((
                    Text::new("Play"),
                    TextFont {
                        font: font.clone(),
                        font_size: 40.0,
                        ..default()
                    },
                    TextColor(UI_OUTLINE),
                ));

                // Timer
                panel
                    .spawn(Node {
                        width: Val::Px(BUTTON_SIZE.x),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|timer| {
                        timer.spawn((
                            Text::new("TIMER"),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(UI_MUTED),
                        ));

                        timer
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(64.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::horizontal(Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(4.0)),
                                    border_radius: BorderRadius::all(Val::Px(20.0)),
                                    ..default()
                                },
                                BackgroundColor(UI_CREAM),
                                BorderColor::all(UI_OUTLINE),
                            ))
                            .with_children(|selector| {
                                spawn_arrow_button(selector, font.clone(), "<", TimerArrow::Previous);

                                selector.spawn((
                                    Text::new(TIMER_VALUES[0]),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 28.0,
                                        ..default()
                                    },
                                    TextColor(UI_OUTLINE),
                                    TimerLabel { index: 0 },
                                ));

                                spawn_arrow_button(selector, font.clone(), ">", TimerArrow::Next);
                            });
                    });

                // Two Players
                spawn_cartoon_button(panel, font.clone(), "Two Players", PlayMenuButton::VsPlayer,
                    CartoonButtonKind::Primary, BUTTON_SIZE, BUTTON_FONT_SIZE);

                // Single Player
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|group| {
                        spawn_cartoon_button(group, font.clone(), "Single Player", PlayMenuButton::VsAI,
                            CartoonButtonKind::Primary, BUTTON_SIZE, BUTTON_FONT_SIZE);

                        // Play as Black option
                        group
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn((
                                    Button,
                                    Node {
                                        width: Val::Px(26.0),
                                        height: Val::Px(26.0),
                                        border: UiRect::all(Val::Px(3.0)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    },
                                    BackgroundColor(UI_PANEL),
                                    BorderColor::all(UI_OUTLINE),
                                    PlayAsBlackCheckbox { enabled: false },
                                    CheckboxSquare,
                                ));

                                row.spawn((
                                    Text::new("Play as Black"),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 22.0,
                                        ..default()
                                    },
                                    TextColor(UI_OUTLINE),
                                ));
                            });
                    });

                // Back
                spawn_cartoon_button(panel, font.clone(), "Back", PlayMenuButton::Back,
                    CartoonButtonKind::Secondary, BUTTON_SIZE, BUTTON_FONT_SIZE);
            });
        });
}

fn play_menu_interactions(
        mut button_query: Query<(&Interaction, Option<&PlayMenuButton>, Option<&mut PlayAsBlackCheckbox>, Option<&TimerArrow>,),
            (Changed<Interaction>, With<Button>)>,
        mut timer_label: Query<(&mut TimerLabel, &mut Text)>, mut next_state: ResMut<NextState<AppState>>,
        mut commands: Commands, asset_server: Res<AssetServer>) {

        for (interaction, play_button, checkbox, timer_arrow)
        in &mut button_query
        {
            if *interaction != Interaction::Pressed {
                continue;
            }

        if let Some(button_type) = play_button {
            match button_type {
                PlayMenuButton::VsPlayer => {
                    info!("Starting Player vs Player");
                    next_state.set(AppState::InGame);
                }
                PlayMenuButton::VsAI => {
                    info!("Vs AI (not implemented yet)");
                    spawn_toast(&mut commands, &asset_server,"AI not implemented yet",1.5,0.8);
                }
                PlayMenuButton::Back => {
                    next_state.set(AppState::MainMenu);
                }
            }
            continue;
        }

        if let Some(mut checkbox) = checkbox {
            checkbox.enabled = !checkbox.enabled;
            info!("Play as Black toggled: {}", checkbox.enabled);
            continue;
        }

        if let Some(arrow) = timer_arrow {
            let count = TIMER_VALUES.len();
            for (mut label, mut text) in &mut timer_label {
                label.index = match arrow {
                    TimerArrow::Next => (label.index + 1) % count,
                    TimerArrow::Previous => (label.index + count - 1) % count,
                };
                *text = Text::new(TIMER_VALUES[label.index]);
                info!("Timer set to: {}", TIMER_VALUES[label.index]);
            }
        }
    }
}
fn update_checkbox_visuals(
    mut query: Query<(&PlayAsBlackCheckbox, &mut BackgroundColor),
        With<CheckboxSquare>>) {
    for (checkbox, mut bg) in &mut query {
        *bg = if checkbox.enabled {
            BackgroundColor(UI_BROWN)
        } else {
            BackgroundColor(UI_PANEL)
        };
    }
}
fn cleanup_play_menu(mut commands: Commands, query: Query<Entity, With<PlayMenu>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}