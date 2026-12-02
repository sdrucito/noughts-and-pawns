
use bevy::prelude::*;
use crate::shared::constants::{UI_BROWN, UI_CREAM, UI_OUTLINE, UI_PANEL};

#[derive(Component)]
pub struct ButtonVisuals {
    pub idle: Handle<Image>,
    pub hover: Handle<Image>,
    pub pressed: Handle<Image>,
}

#[derive(Clone)]
pub struct ButtonTextStyle {
    pub font_size: f32,
    pub color: Color,
    pub text_shadow: Option<TextShadow>,
}

pub struct UIButtonPlugin;

impl Plugin for UIButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_button_visuals, update_cartoon_buttons));
    }
}

#[cfg(not(target_arch = "wasm32"))] //TODO: non dovrebbe comparire il quit nella build su web, da controllare
pub fn spawn_text_button<T: Component>(
    parent: &mut ChildSpawnerCommands, font: Handle<Font>, label: &str, button_type: T, node: Node,
    idle: &Handle<Image>, hover: &Handle<Image>, pressed: &Handle<Image>, text_style: ButtonTextStyle
) {
    let ButtonTextStyle { font_size, color, text_shadow} = text_style;

    parent
        .spawn((
            Button,
            node,
            ImageNode::new(idle.clone()),
            ButtonVisuals {
                idle: idle.clone(),
                hover: hover.clone(),
                pressed: pressed.clone(),
            },
            button_type,
        ))
        .with_children(move |parent| {
            let mut text_entity = parent.spawn((
                Text::new(label),
                TextFont {
                    font,
                    font_size,
                    ..default()
                },
                TextColor(color),
            ));

            if let Some(shadow) = text_shadow {
                text_entity.insert(shadow);
            }
        });
}
pub fn spawn_icon_button<T: Component>(
    parent: &mut ChildSpawnerCommands, button_type: T, node: Node,
    idle: &Handle<Image>, hover: &Handle<Image>, pressed: &Handle<Image>
) {
    parent.spawn((
        Button,
        node,
        ImageNode::new(idle.clone()),
        ButtonVisuals {
            idle: idle.clone(),
            hover: hover.clone(),
            pressed: pressed.clone(),
        },
        button_type,
    ));
}

fn update_button_visuals(mut button_query: Query<(&Interaction, &ButtonVisuals, &mut ImageNode), (Changed<Interaction>, With<Button>)>) {
    for (interaction, visuals, mut image_node) in &mut button_query {
        image_node.image = match *interaction {
            Interaction::Pressed => visuals.pressed.clone(),
            Interaction::Hovered => visuals.hover.clone(),
            Interaction::None => visuals.idle.clone(),
        };
    }
}


#[derive(Clone, Copy)]
struct CartoonShape {
    border: f32,
    radius: f32,
    shadow: f32,
}

const BUTTON_SHAPE: CartoonShape = CartoonShape { border: 4.0, radius: 20.0, shadow: 6.0 };
const ARROW_SHAPE: CartoonShape = CartoonShape { border: 3.0, radius: 14.0, shadow: 3.0 };
const ARROW_SIZE: f32 = 44.0;
const ARROW_FONT_SIZE: f32 = 28.0;

#[derive(Component)]
pub struct CartoonButton {
    shadow: f32,
}

#[derive(Clone, Copy)]
pub enum CartoonButtonKind {
    Primary,
    Secondary,
}

struct CartoonLook {
    kind: CartoonButtonKind,
    size: Vec2,
    font_size: f32,
    shape: CartoonShape,
}

pub fn spawn_cartoon_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>,
    label: &str, button_type: T, kind: CartoonButtonKind, size: Vec2, font_size: f32) {
    let look = CartoonLook { kind, size, font_size, shape: BUTTON_SHAPE };
    spawn_shaped_button(parent, font, label, button_type, look);
}

pub fn spawn_arrow_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, glyph: &str, button_type: T) {
    let look = CartoonLook {
        kind: CartoonButtonKind::Primary,
        size: Vec2::splat(ARROW_SIZE),
        font_size: ARROW_FONT_SIZE,
        shape: ARROW_SHAPE,
    };
    spawn_shaped_button(parent, font, glyph, button_type, look);
}

fn spawn_shaped_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, label: &str, button_type: T, look: CartoonLook) {
    let CartoonLook { kind, size, font_size, shape } = look;
    let (background, text_color) = match kind {
        CartoonButtonKind::Primary => (UI_BROWN, UI_PANEL),
        CartoonButtonKind::Secondary => (UI_CREAM, UI_OUTLINE),
    };

    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                border: UiRect::all(Val::Px(shape.border)),
                border_radius: BorderRadius::all(Val::Px(shape.radius)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(background),
            BorderColor::all(UI_OUTLINE),
            BoxShadow::new(UI_OUTLINE, Val::Px(0.0), Val::Px(shape.shadow), Val::Px(0.0), Val::Px(0.0)),
            CartoonButton { shadow: shape.shadow },
            button_type,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(label),
                TextFont { font, font_size, ..default() },
                TextColor(text_color),
            ));
        });
}

fn update_cartoon_buttons(
    mut buttons: Query<(&Interaction, &CartoonButton, &mut UiTransform, &mut BoxShadow), Changed<Interaction>>) {
    for (interaction, button, mut transform, mut shadow) in &mut buttons {
        let sink = match interaction {
            Interaction::Pressed => button.shadow,
            Interaction::Hovered => button.shadow / 3.0,
            Interaction::None => 0.0,
        };
        transform.translation = Val2::px(0.0, sink);
        if let Some(style) = shadow.0.first_mut() {
            style.y_offset = Val::Px(button.shadow - sink);
        }
    }
}