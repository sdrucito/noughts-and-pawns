use bevy::prelude::*;
use crate::shared::constants::UI_OUTLINE;

pub const DISC_WHITE: Color = Color::srgb_u8(0xF4, 0xE9, 0xC8);
pub const DISC_BLACK: Color = Color::srgb_u8(0x7A, 0x3E, 0x16);


pub fn spawn_disc(parent: &mut ChildSpawnerCommands, size: f32, outline: f32, color: Color) {
    parent
        .spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_shrink: 0.0,
                padding: UiRect::all(Val::Px(outline)),
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(UI_OUTLINE),
        ))
        .with_children(|ring| {
            ring.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}