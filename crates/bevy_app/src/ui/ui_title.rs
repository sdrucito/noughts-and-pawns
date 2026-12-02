use bevy::prelude::*;
use crate::shared::constants::{UI_CREAM, UI_OUTLINE};

const TITLE_OUTLINE: f32 = 6.0;
const TITLE_DROP: f32 = 8.0;
const OUTLINE_COPIES: usize = 8;


fn dark_offsets() -> Vec<Vec2> {
    let ring = (0..OUTLINE_COPIES).map(|i| {
        let angle = i as f32 / OUTLINE_COPIES as f32 * std::f32::consts::TAU;
        Vec2::from_angle(angle) * TITLE_OUTLINE
    });
    let shadow = ring.clone().map(|offset| offset + Vec2::new(0.0, TITLE_DROP));

    ring.chain(shadow).collect()
}

pub fn spawn_cartoon_title(parent: &mut ChildSpawnerCommands, font: Handle<Font>, title: &str, font_size: f32) {
    let text_font = TextFont {
        font,
        font_size,
        ..default()
    };

    parent
        .spawn(Node::default())
        .with_children(|layers| {
            // Dark layer, below
            for offset in dark_offsets() {
                layers.spawn((
                    Text::new(title),
                    text_font.clone(),
                    TextLayout::new_with_no_wrap(),
                    TextColor(UI_OUTLINE),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(offset.x),
                        top: Val::Px(offset.y),
                        ..default()
                    },
                ));
            }

            // Light layer, above
            layers.spawn((
                Text::new(title),
                text_font,
                TextLayout::new_with_no_wrap(),
                TextColor(UI_CREAM),
            ));
        });
}