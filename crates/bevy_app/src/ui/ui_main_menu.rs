use bevy::prelude::*;
use crate::AppState;
use crate::shared::constants::{UI_BROWN, UI_CREAM, UI_OUTLINE};
use crate::ui::ui_toasts::{spawn_toast, update_toasts};
use crate::ui::ui_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_title::spawn_cartoon_title;
pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::MainMenu), setup_menu)
            .add_systems(Update,(menu_buttons, update_toasts)
                .run_if(in_state(AppState::MainMenu)))
            .add_systems(OnExit(AppState::MainMenu), cleanup_main_menu);
    }
}
#[derive(Component)]
struct MainMenu;
#[derive(Component)]
enum MainMenuButton {
    Play,
    Options,
    Quit,
}
fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let simple_font = asset_server.load("fonts/Fredoka-Bold.ttf");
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
            spawn_cartoon_title(parent, simple_font.clone(), "Noughts&Pawns", 80.0);

            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(22.0),
                    ..default()
                })
                .with_children(|nav| {
                    spawn_cartoon_button(nav, simple_font.clone(), "Play", MainMenuButton::Play,
                        CartoonButtonKind::Primary, button_size, 30.0);
                    spawn_cartoon_button(nav, simple_font.clone(), "Options", MainMenuButton::Options,
                        CartoonButtonKind::Secondary, button_size, 30.0);
                    // No "Quit" on web: there is no program to close, the player just closes the tab.
                    #[cfg(not(target_arch = "wasm32"))]
                    spawn_cartoon_button(nav, simple_font.clone(), "Quit", MainMenuButton::Quit,
                        CartoonButtonKind::Secondary, button_size, 30.0);
                });
        });
}

fn menu_buttons(interaction_query: Query<(&Interaction, &MainMenuButton), (Changed<Interaction>, With<Button>)>,
    mut next_state: ResMut<NextState<AppState>>, mut commands: Commands, asset_server: Res<AssetServer>, mut app_exit: MessageWriter<AppExit>,
) {
    for (interaction, button_type) in &interaction_query {
        if *interaction != Interaction::Pressed {
            continue;
        }

        match button_type {
            MainMenuButton::Play => {
                next_state.set(AppState::PlayMenu);
            }
            MainMenuButton::Options => {
                spawn_toast(&mut commands, &asset_server, "Options not implemented yet", 1.5, 0.8, );
            }
            MainMenuButton::Quit => {
                app_exit.write(AppExit::Success);
            }
        }
    }
}

fn cleanup_main_menu(mut commands: Commands, query: Query<Entity, With<MainMenu>>, ) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
