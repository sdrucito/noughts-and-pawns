use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::UI_CREAM;
use crate::ui::ui_toasts::{spawn_toast, update_toasts};
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::OverlayRoot;
use crate::ui::ui_rules::spawn_rules_overlay;

const TITLE_IMAGE: &str = "ui/title.png";
const TITLE_SIZE: Vec2 = Vec2::new(608.0, 100.0);

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::MainMenu), setup_menu)
            .add_systems(Update,(menu_buttons, update_toasts, close_how_to_play).run_if(in_state(AppState::MainMenu)))
            .add_systems(OnExit(AppState::MainMenu), cleanup_main_menu);
    }
}

#[derive(Component)]
struct MainMenu;
#[derive(Component)]
enum MainMenuButton {
    Play,
    HowToPlay,
    Options,
    Quit,
}

#[derive(Component)]
struct HowToPlayClose;

fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let simple_font = asset_server.load("fonts/Fredoka-Bold.ttf");
    let title = asset_server.load_with_settings(TITLE_IMAGE, |settings: &mut ImageLoaderSettings| {
        settings.sampler = ImageSampler::linear(); // The app default is nearest (right for pixel art). A 2x image shown at half size needs smoothing.
    });
    let background = asset_server.load("ui/menu_background.png");

    let button_size = Vec2::new(320.0, 68.0);

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(48.0),
            ..default()
        },
        BackgroundColor(UI_CREAM),
        ImageNode::new(background),
        MainMenu,
    ))
        .with_children(|parent| {
            parent.spawn((
                Node {
                    width: Val::Px(TITLE_SIZE.x),
                    height: Val::Px(TITLE_SIZE.y),
                    ..default()
                },
                ImageNode::new(title),
            ));

            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(22.0),
                    ..default()
                })
                .with_children(|nav| {
                    spawn_cartoon_button(nav, simple_font.clone(), "Play", MainMenuButton::Play, CartoonButtonKind::Primary, button_size, 30.0);
                    spawn_cartoon_button(nav, simple_font.clone(), "How To Play", MainMenuButton::HowToPlay, CartoonButtonKind::Secondary, button_size, 30.0);
                    spawn_cartoon_button(nav, simple_font.clone(), "Options", MainMenuButton::Options, CartoonButtonKind::Secondary, button_size, 30.0);
                    #[cfg(not(target_arch = "wasm32"))] //TODO: to test if quit doesn't appear in web
                    spawn_cartoon_button(nav, simple_font.clone(), "Quit", MainMenuButton::Quit, CartoonButtonKind::Secondary, button_size, 30.0);
                });
        });
}

fn menu_buttons(mut clicks: MessageReader<ButtonClicked>, buttons: Query<&MainMenuButton>, mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands, asset_server: Res<AssetServer>, mut app_exit: MessageWriter<AppExit>){
    for click in clicks.read() {
        let Ok(button_type) = buttons.get(click.0) else {continue};

        match button_type {
            MainMenuButton::Play => {next_state.set(AppState::PlayMenu); }
            MainMenuButton::HowToPlay => {
                let font = asset_server.load("fonts/Fredoka-Bold.ttf");
                spawn_rules_overlay(&mut commands, font, HowToPlayClose);
            }
            MainMenuButton::Options => { spawn_toast(&mut commands, &asset_server, "Options not implemented yet", 1.5, 0.8, ); }
            MainMenuButton::Quit => { app_exit.write(AppExit::Success); }
        }
    }
}

fn close_how_to_play(mut clicks: MessageReader<ButtonClicked>, keys: Res<ButtonInput<KeyCode>>, close_buttons: Query<(), With<HowToPlayClose>>, overlays: Query<Entity, With<OverlayRoot>>, mut commands: Commands) {
    let mut close = keys.just_pressed(KeyCode::Escape);
    for click in clicks.read() {
        close |= close_buttons.contains(click.0);
    }

    if close {
        for overlay in &overlays {
            commands.entity(overlay).despawn();
        }
    }
}

fn cleanup_main_menu(mut commands: Commands, query: Query<Entity, With<MainMenu>>, ) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
