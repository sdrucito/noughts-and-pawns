use bevy::prelude::*;
use game_core::game::player::Player;
use crate::AppState;
use crate::gameplay::game_flow::{GameOverEvent, GameStateRes};
use crate::shared::constants::{UI_MUTED, UI_OUTLINE, UI_PANEL};
use crate::shared::display::{spawn_layout_area, LOGICAL_SIZE};
use crate::shared::game_settings::{GameMode, GameSettings};
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};

const BANNER_SIZE: Vec2 = Vec2::new(720.0, 72.0);
const BANNER_TOP: f32 = 516.0;
const BANNER_RADIUS: f32 = 22.0;
const BANNER_SHADOW: f32 = 6.0;
const REMATCH_SIZE: Vec2 = Vec2::new(150.0, 48.0);
const MAIN_MENU_SIZE: Vec2 = Vec2::new(170.0, 48.0);
const BUTTON_FONT_SIZE: f32 = 24.0;

pub struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Update, handle_game_over.run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(AppState::GameOver), spawn_banner)
            .add_systems(Update, banner_buttons.run_if(in_state(AppState::GameOver)))
            .add_systems(OnExit(AppState::GameOver), cleanup_banner);
    }
}

#[derive(Component)]
struct GameOverBanner;

#[derive(Component)]
enum BannerButton {
    Rematch,
    MainMenu,
}

fn handle_game_over(mut events: MessageReader<GameOverEvent>, mut next_state: ResMut<NextState<AppState>>) {
    if let Some(event) = events.read().last() {
        info!("Showing the end of the game, {:?} won", event.winner);
        next_state.set(AppState::GameOver);
    }
}

// The big line and the small one under it
fn banner_texts(settings: &GameSettings, winner: Player) -> (String, String) {
    match settings.mode {
        GameMode::TwoPlayers => {
            let name = format!("{winner:?}");
            (format!("{name} wins!"), format!("{name}'s pieces completed a line."))
        }
        GameMode::VsAi => {
            let human = if settings.human_plays_black { Player::Black } else { Player::White };
            if winner == human {
                ("You win!".to_string(), "Your pieces completed a line.".to_string())
            } else {
                ("You lost".to_string(), "The computer completed a line.".to_string())
            }
        }
    }
}

fn spawn_banner(mut commands: Commands, asset_server: Res<AssetServer>, game: Res<GameStateRes>, settings: Res<GameSettings>) {
    let Some(winner) = game.state.winner else {
        return;
    };
    let (title, subtitle) = banner_texts(&settings, winner);
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");
    let left = (LOGICAL_SIZE.x - BANNER_SIZE.x) / 2.0;


    spawn_layout_area(&mut commands, GameOverBanner, |area| {
        area.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(BANNER_TOP),
            width: Val::Px(BANNER_SIZE.x),
            height: Val::Px(BANNER_SIZE.y),
            ..default()
        })
        .with_children(|slot| {
            // Lip
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(BANNER_SHADOW),
                    width: Val::Px(BANNER_SIZE.x),
                    height: Val::Px(BANNER_SIZE.y),
                    border_radius: BorderRadius::all(Val::Px(BANNER_RADIUS)),
                    ..default()
                },
                BackgroundColor(UI_OUTLINE),
            ));

            slot.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    padding: UiRect { left: Val::Px(24.0), right: Val::Px(16.0), ..default() },
                    border: UiRect::all(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(BANNER_RADIUS)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(UI_PANEL),
                BorderColor::all(UI_OUTLINE),
            ))
            .with_children(|banner| {
                banner
                    .spawn(Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|texts| {
                        texts.spawn((
                            Text::new(title),
                            TextFont { font: font.clone(), font_size: 32.0, ..default() },
                            TextColor(UI_OUTLINE),
                        ));
                        texts.spawn((
                            Text::new(subtitle),
                            TextFont { font: font.clone(), font_size: 16.0, ..default() },
                            TextColor(UI_MUTED),
                        ));
                    });

                spawn_cartoon_button(banner, font.clone(), "Rematch", BannerButton::Rematch,
                    CartoonButtonKind::Primary, REMATCH_SIZE, BUTTON_FONT_SIZE);
                spawn_cartoon_button(banner, font, "Main menu", BannerButton::MainMenu,
                    CartoonButtonKind::Secondary, MAIN_MENU_SIZE, BUTTON_FONT_SIZE);
            });
        });
    });
}

fn banner_buttons(mut clicks: MessageReader<ButtonClicked>, buttons: Query<&BannerButton>, mut next_state: ResMut<NextState<AppState>>) {
    for click in clicks.read() {
        let Ok(button) = buttons.get(click.0) else {
            continue;
        };

        // Entering `InGame` again rebuilds the pieces, the HUD and the game state, and
        // reads the settings again: same mode, same colors, same timer.
        next_state.set(match button {
            BannerButton::Rematch => AppState::InGame,
            BannerButton::MainMenu => AppState::MainMenu,
        });
    }
}

fn cleanup_banner(mut commands: Commands, banner: Query<Entity, With<GameOverBanner>>) {
    for entity in &banner {
        commands.entity(entity).despawn();
    }
}