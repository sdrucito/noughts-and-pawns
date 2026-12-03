use bevy::prelude::*;
use crate::shared::constants::{UI_OUTLINE, UI_PANEL};

const PANEL_BORDER: f32 = 4.0;
const PANEL_RADIUS: f32 = 28.0;
const PANEL_SHADOW: f32 = 8.0;

#[derive(Clone, Copy)]
pub struct PanelLayout {
    pub padding_x: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub gap: f32,
}

pub const PANEL_ROOMY: PanelLayout = PanelLayout {
    padding_x: 36.0,
    padding_top: 28.0,
    padding_bottom: 32.0,
    gap: 22.0,
};

pub const PANEL_COMPACT: PanelLayout = PanelLayout {
    padding_x: 28.0,
    padding_top: 24.0,
    padding_bottom: 32.0,
    gap: 16.0,
};

/// The rules, which hold four cards side by side
pub const PANEL_WIDE: PanelLayout = PanelLayout {
    padding_x: 28.0,
    padding_top: 24.0,
    padding_bottom: 24.0,
    gap: 14.0,
};

/// `spawn_cartoon_panel_with` and the spacing of the Play menu.
pub fn spawn_cartoon_panel(parent: &mut ChildSpawnerCommands, content_width: f32, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    spawn_cartoon_panel_with(parent, content_width, PANEL_ROOMY, content);
}


pub fn spawn_cartoon_panel_with(parent: &mut ChildSpawnerCommands, content_width: f32, layout: PanelLayout, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    // Wrapper: as big as the panel. The lip sticks out below it.
    parent
        .spawn(Node {
            width: Val::Px(content_width + 2.0 * (layout.padding_x + PANEL_BORDER)),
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
                        row_gap: Val::Px(layout.gap),
                        padding: UiRect {
                            left: Val::Px(layout.padding_x),
                            right: Val::Px(layout.padding_x),
                            top: Val::Px(layout.padding_top),
                            bottom: Val::Px(layout.padding_bottom),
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