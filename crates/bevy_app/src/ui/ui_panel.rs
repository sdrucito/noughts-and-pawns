use bevy::prelude::*;
use crate::shared::constants::{UI_OUTLINE, UI_PANEL};

const PANEL_BORDER: f32 = 4.0;
const PANEL_RADIUS: f32 = 28.0;
const PANEL_SHADOW: f32 = 8.0;
const PANEL_PADDING_X: f32 = 36.0;
const PANEL_PADDING_TOP: f32 = 28.0;
const PANEL_PADDING_BOTTOM: f32 = 32.0;
const PANEL_GAP: f32 = 22.0;


pub fn spawn_cartoon_panel(parent: &mut ChildSpawnerCommands, content_width: f32, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn(Node {
            width: Val::Px(content_width + 2.0 * (PANEL_PADDING_X + PANEL_BORDER)),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|wrapper| {
            // Lip
            wrapper.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(PANEL_SHADOW),
                    bottom: Val::Px(-PANEL_SHADOW),
                    border_radius: BorderRadius::all(Val::Px(PANEL_RADIUS)),
                    ..default()
                },
                BackgroundColor(UI_OUTLINE),
            ));

            wrapper
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(PANEL_GAP),
                        padding: UiRect {
                            left: Val::Px(PANEL_PADDING_X),
                            right: Val::Px(PANEL_PADDING_X),
                            top: Val::Px(PANEL_PADDING_TOP),
                            bottom: Val::Px(PANEL_PADDING_BOTTOM),
                        },
                        border: UiRect::all(Val::Px(PANEL_BORDER)),
                        border_radius: BorderRadius::all(Val::Px(PANEL_RADIUS)),
                        ..default()
                    },
                    BackgroundColor(UI_PANEL),
                    BorderColor::all(UI_OUTLINE),
                ))
                .with_children(content);
        });
}