use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::UI_OUTLINE;
use crate::shared::game_overlay::{Confirm, GameOverlay};
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::{game_screen, spawn_overlay};
use crate::ui::ui_panel::{spawn_cartoon_panel_with, PANEL_COMPACT};
use crate::ui::ui_toasts::spawn_toast;

const BUTTON_SIZE: Vec2 = Vec2::new(256.0, 56.0);
const BUTTON_FONT_SIZE: f32 = 24.0;
const TITLE_FONT_SIZE: f32 = 36.0;
const CONFIRM_GAP: f32 = 16.0;
const CONFIRM_BUTTON_SIZE: Vec2 = Vec2::new((BUTTON_SIZE.x - CONFIRM_GAP) / 2.0, BUTTON_SIZE.y);

pub struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(GameOverlay::Menu), spawn_pause_menu)
            .add_systems(OnEnter(GameOverlay::Confirm(Confirm::Restart)), spawn_confirm)
            .add_systems(OnEnter(GameOverlay::Confirm(Confirm::MainMenu)), spawn_confirm)
            .add_systems(Update, pause_menu_buttons.run_if(game_screen));
    }
}

#[derive(Component)]
enum PauseMenuButton {
    Resume,
    Rules,
    Options,
    Restart,
    MainMenu,
}

#[derive(Component)]
enum ConfirmButton {
    Yes,
    No,
}

fn spawn_pause_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");

    spawn_overlay(&mut commands, |overlay| {
        spawn_cartoon_panel_with(overlay, BUTTON_SIZE.x, PANEL_COMPACT, |panel| {
            spawn_title(panel, font.clone(), "Menu");

            let buttons = [
                ("Resume", PauseMenuButton::Resume, CartoonButtonKind::Primary),
                ("How To Play", PauseMenuButton::Rules, CartoonButtonKind::Secondary),
                ("Options", PauseMenuButton::Options, CartoonButtonKind::Secondary),
                ("Restart", PauseMenuButton::Restart, CartoonButtonKind::Secondary),
                ("Main menu", PauseMenuButton::MainMenu, CartoonButtonKind::Secondary),
            ];
            for (label, button, kind) in buttons {
                spawn_cartoon_button(panel, font.clone(), label, button, kind, BUTTON_SIZE, BUTTON_FONT_SIZE);
            }
        });
    });
}

fn spawn_confirm(mut commands: Commands, asset_server: Res<AssetServer>, overlay: Res<State<GameOverlay>>) {
    let GameOverlay::Confirm(action) = *overlay.get() else {
        return;
    };
    let title = match action {
        Confirm::Restart => "Restart?",
        Confirm::MainMenu => "Main menu?",
    };
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");

    spawn_overlay(&mut commands, |overlay| {
        spawn_cartoon_panel_with(overlay, BUTTON_SIZE.x, PANEL_COMPACT, |panel| {
            spawn_title(panel, font.clone(), title);

            panel.spawn((
                Text::new("This game will be lost."),
                TextFont { font: font.clone(), font_size: 20.0, ..default() },
                TextColor(UI_OUTLINE),
            ));

            panel
                .spawn(Node {
                    column_gap: Val::Px(CONFIRM_GAP),
                    ..default()
                })
                .with_children(|row| {
                    spawn_cartoon_button(row, font.clone(), "No", ConfirmButton::No,
                        CartoonButtonKind::Secondary, CONFIRM_BUTTON_SIZE, BUTTON_FONT_SIZE);
                    spawn_cartoon_button(row, font.clone(), "Yes", ConfirmButton::Yes,
                        CartoonButtonKind::Primary, CONFIRM_BUTTON_SIZE, BUTTON_FONT_SIZE);
                });
        });
    });
}

fn spawn_title(panel: &mut ChildSpawnerCommands, font: Handle<Font>, title: &str) {
    panel.spawn((
        Text::new(title),
        TextFont { font, font_size: TITLE_FONT_SIZE, ..default() },
        TextColor(UI_OUTLINE),
    ));
}

fn pause_menu_buttons(mut clicks: MessageReader<ButtonClicked>, menu_buttons: Query<&PauseMenuButton>, confirm_buttons: Query<&ConfirmButton>,
    overlay: Res<State<GameOverlay>>, app_state: Res<State<AppState>>, mut next_overlay: ResMut<NextState<GameOverlay>>,
    mut next_state: ResMut<NextState<AppState>>, mut commands: Commands, asset_server: Res<AssetServer>) {
    let game_over = *app_state.get() == AppState::GameOver;

    for click in clicks.read() {
        if let Ok(button) = menu_buttons.get(click.0) {
            match button {
                PauseMenuButton::Resume => next_overlay.set(GameOverlay::None),
                PauseMenuButton::Rules => next_overlay.set(GameOverlay::Rules { from_menu: true }),
                PauseMenuButton::Options => {
                    spawn_toast(&mut commands, &asset_server, "Options not implemented yet", 1.5, 0.8);
                }
                PauseMenuButton::Restart if game_over => {
                    next_state.set(AppState::InGame);
                    next_overlay.set(GameOverlay::None);
                }
                PauseMenuButton::MainMenu if game_over => {
                    next_state.set(AppState::MainMenu);
                    next_overlay.set(GameOverlay::None);
                }
                PauseMenuButton::Restart => next_overlay.set(GameOverlay::Confirm(Confirm::Restart)),
                PauseMenuButton::MainMenu => next_overlay.set(GameOverlay::Confirm(Confirm::MainMenu)),
            }
        } else if let Ok(button) = confirm_buttons.get(click.0) {
            match (button, *overlay.get()) {
                (ConfirmButton::No, _) => next_overlay.set(GameOverlay::Menu),
                (ConfirmButton::Yes, GameOverlay::Confirm(Confirm::Restart)) => {
                    // Entering `InGame` again rebuilds the pieces, the HUD and the game state.
                    next_state.set(AppState::InGame);
                    next_overlay.set(GameOverlay::None);
                }
                (ConfirmButton::Yes, GameOverlay::Confirm(Confirm::MainMenu)) => {
                    next_state.set(AppState::MainMenu);
                    next_overlay.set(GameOverlay::None);
                }
                (ConfirmButton::Yes, _) => {}
            }
        }
    }
}