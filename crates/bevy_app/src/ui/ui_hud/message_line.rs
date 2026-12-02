use bevy::prelude::*;
use crate::shared::constants::{UI_OUTLINE, UI_PANEL, WINDOW_WIDTH};

const MESSAGE_SIZE: Vec2 = Vec2::new(560.0, 56.0);
const MESSAGE_TOP: f32 = 518.0;

#[derive(Component)]
pub(super) struct HudMessage;

pub(super) fn spawn_message_line(hud: &mut ChildSpawnerCommands, font: Handle<Font>) {
    let left = (WINDOW_WIDTH as f32 - MESSAGE_SIZE.x) / 2.0;

    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(MESSAGE_TOP),
            width: Val::Px(MESSAGE_SIZE.x),
            height: Val::Px(MESSAGE_SIZE.y),
            border: UiRect::all(Val::Px(4.0)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(UI_PANEL),
        BorderColor::all(UI_OUTLINE),
    ))
        .with_children(|line| {
            line.spawn((
                Text::new("Place a piece, or move one of yours"),
                TextFont { font, font_size: 20.0, ..default() },
                TextColor(UI_OUTLINE),
                HudMessage,
            ));
        });
}