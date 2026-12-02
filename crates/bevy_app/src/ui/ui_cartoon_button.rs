use bevy::prelude::*;
use crate::shared::constants::{UI_BROWN, UI_CREAM, UI_OUTLINE, UI_PANEL};
use crate::ui::ui_button::ClickState;
const BUTTON_SHAPE: CartoonShape = CartoonShape { border: 4.0, radius: 20.0, shadow: 6.0 };
const ARROW_SHAPE: CartoonShape = CartoonShape { border: 3.0, radius: 14.0, shadow: 3.0 };
const ARROW_SIZE: f32 = 44.0;
const ARROW_FONT_SIZE: f32 = 28.0;
const SQUARE_SHAPE: CartoonShape = CartoonShape { border: 4.0, radius: 16.0, shadow: 4.0 };
const SQUARE_SIZE: f32 = 48.0;

pub struct CartoonButtonPlugin;
impl Plugin for CartoonButtonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_cartoon_buttons);
    }
}

#[derive(Clone, Copy)]
struct CartoonShape {
    border: f32,
    radius: f32,
    shadow: f32,
}

#[derive(Component)]
#[require(ClickState)]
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
    shape: CartoonShape,
}

#[derive(Component)]
struct ButtonFill {
    idle: Color,
    hover: Color,
    pressed: Color,
}

impl CartoonButtonKind {
    fn fill(self) -> ButtonFill {
        match self {
            CartoonButtonKind::Primary => ButtonFill {
                idle: UI_BROWN,
                hover: Color::srgb_u8(0x9A, 0x6A, 0x46),
                pressed: Color::srgb_u8(0x7A, 0x52, 0x36),
            },
            CartoonButtonKind::Secondary => ButtonFill {
                idle: UI_CREAM,
                hover: UI_PANEL,
                pressed: Color::srgb_u8(0xE2, 0xD3, 0xB0),
            },
        }
    }

    fn text_color(self) -> Color {
        match self {
            CartoonButtonKind::Primary => UI_PANEL,
            CartoonButtonKind::Secondary => UI_OUTLINE,
        }
    }
}

pub fn spawn_cartoon_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, label: &str, button_type: T, kind: CartoonButtonKind, size: Vec2, font_size: f32) {
    let look = CartoonLook { kind, size, shape: BUTTON_SHAPE };
    spawn_text_on_button(parent, font, label, font_size, button_type, look);
}

pub fn spawn_arrow_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, glyph: &str, button_type: T) {
    let look = CartoonLook {
        kind: CartoonButtonKind::Primary,
        size: Vec2::splat(ARROW_SIZE),
        shape: ARROW_SHAPE,
    };
    spawn_text_on_button(parent, font, glyph, ARROW_FONT_SIZE, button_type, look);
}

pub fn spawn_square_button<T: Component>(parent: &mut ChildSpawnerCommands, button_type: T, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    let look = CartoonLook {
        kind: CartoonButtonKind::Secondary,
        size: Vec2::splat(SQUARE_SIZE),
        shape: SQUARE_SHAPE,
    };
    spawn_button_frame(parent, button_type, look, content);
}

fn spawn_text_on_button<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, label: &str, font_size: f32, button_type: T, look: CartoonLook) {
    let text_color = look.kind.text_color();
    spawn_button_frame(parent, button_type, look, |button| {
        button.spawn((
            Text::new(label),
            TextFont { font, font_size, ..default() },
            TextColor(text_color),
        ));
    });
}

fn spawn_button_frame<T: Component>(parent: &mut ChildSpawnerCommands, button_type: T, look: CartoonLook, content: impl FnOnce(&mut ChildSpawnerCommands)) {
    let CartoonLook { kind, size, shape } = look;
    let fill = kind.fill();
    let inner_radius = (shape.radius - shape.border).max(0.0);

    parent
        .spawn(Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|slot| {
            // Lip
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(shape.shadow),
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    border_radius: BorderRadius::all(Val::Px(shape.radius)),
                    ..default()
                },
                BackgroundColor(UI_OUTLINE),
            ));

            // Face
            slot.spawn((
                Button,
                Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    flex_shrink: 0.0,
                    padding: UiRect::all(Val::Px(shape.border)),
                    border_radius: BorderRadius::all(Val::Px(shape.radius)),
                    ..default()
                },
                BackgroundColor(UI_OUTLINE),
                CartoonButton { shadow: shape.shadow },
                button_type,
            ))
                .with_children(|face| {
                    face.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(inner_radius)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(fill.idle),
                        fill,
                    ))
                        .with_children(content);
                });
        });
}

fn update_cartoon_buttons(mut buttons: Query<(&Interaction, &CartoonButton, &Children, &mut UiTransform), Changed<Interaction>>,
    mut fills: Query<(&ButtonFill, &mut BackgroundColor)>) {
    for (interaction, button, children, mut transform) in &mut buttons {
        let sink = match interaction {
            Interaction::Pressed => button.shadow,
            Interaction::Hovered => button.shadow / 3.0,
            Interaction::None => 0.0,
        };
        transform.translation = Val2::px(0.0, sink);

        if let Some(&fill_entity) = children.first() {
            if let Ok((fill, mut background)) = fills.get_mut(fill_entity) {
                background.0 = match interaction {
                    Interaction::Pressed => fill.pressed,
                    Interaction::Hovered => fill.hover,
                    Interaction::None => fill.idle,
                };
            }
        }
    }
}