use bevy::prelude::*;
use crate::shared::constants::UI_OUTLINE;
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::spawn_square_button;
use crate::ui::ui_toasts::spawn_toast;

const CORNER_MARGIN: f32 = 12.0;
const CORNER_TOP: f32 = 22.0;

#[derive(Component)]
pub(super) enum HudButton {
    Menu,
    Rules,
}

pub(super) fn spawn_corner_buttons(hud: &mut ChildSpawnerCommands, font: Handle<Font>) {
    spawn_menu_button(hud);
    spawn_rules_button(hud, font);
}

fn spawn_menu_button(hud: &mut ChildSpawnerCommands) {
    hud.spawn(Node {
        position_type: PositionType::Absolute,
        left: Val::Px(CORNER_MARGIN),
        top: Val::Px(CORNER_TOP),
        ..default()
    })
        .with_children(|slot| {
            spawn_square_button(slot, HudButton::Menu, |button| {
                // Three bars
                button
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|bars| {
                        for _ in 0..3 {
                            bars.spawn((
                                Node {
                                    width: Val::Px(22.0),
                                    height: Val::Px(4.0),
                                    border_radius: BorderRadius::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(UI_OUTLINE),
                            ));
                        }
                    });
            });
        });
}

fn spawn_rules_button(hud: &mut ChildSpawnerCommands, font: Handle<Font>) {
    hud.spawn(Node {
        position_type: PositionType::Absolute,
        right: Val::Px(CORNER_MARGIN),
        top: Val::Px(CORNER_TOP),
        ..default()
    })
        .with_children(|slot| {
            spawn_square_button(slot, HudButton::Rules, move |button| {
                button.spawn((
                    Text::new("?"),
                    TextFont { font, font_size: 28.0, ..default() },
                    TextColor(UI_OUTLINE),
                ));
            });
        });
}

pub(super) fn hud_buttons(mut clicks: MessageReader<ButtonClicked>, buttons: Query<&HudButton>, mut commands: Commands, asset_server: Res<AssetServer>) {
    for click in clicks.read() {
        let Ok(button) = buttons.get(click.0) else {
            continue;
        };

        let message = match button {
            HudButton::Menu => "Menu not implemented yet",
            HudButton::Rules => "Rules not implemented yet",
        };
        spawn_toast(&mut commands, &asset_server, message, 1.5, 0.8);
    }
}