use bevy::prelude::*;
use crate::shared::constants::UI_OUTLINE;
use crate::shared::game_overlay::GameOverlay;
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::spawn_square_button;

const CORNER_MARGIN: f32 = 12.0;
const CORNER_TOP: f32 = 22.0;

#[derive(Component)]
pub(super) struct CornerSlot;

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
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(CORNER_MARGIN),
            top: Val::Px(CORNER_TOP),
            ..default()
        },
        CornerSlot,
    ))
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
    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(CORNER_MARGIN),
            top: Val::Px(CORNER_TOP),
            ..default()
        },
        CornerSlot,
    ))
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

pub(super) fn hud_buttons(mut clicks: MessageReader<ButtonClicked>, buttons: Query<&HudButton>, mut next_overlay: ResMut<NextState<GameOverlay>>) {
    for click in clicks.read() {
        let Ok(button) = buttons.get(click.0) else {
            continue;
        };

        match button {
            HudButton::Menu => next_overlay.set(GameOverlay::Menu),
            HudButton::Rules => next_overlay.set(GameOverlay::Rules { from_menu: false }),
        }
    }
}