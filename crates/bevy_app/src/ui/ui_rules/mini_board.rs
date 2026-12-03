use bevy::prelude::*;
use crate::shared::constants::{UI_CREAM, UI_OUTLINE};
use crate::ui::ui_disc::{spawn_disc, DISC_BLACK, DISC_WHITE};

const BOARD_DARK: Color = Color::srgb_u8(0xA4, 0x78, 0x57);
const WIN_CELL: Color = Color::srgb_u8(0xF2, 0xB6, 0x32);
const CAPTURE_RING: Color = Color::srgb_u8(0xB5, 0x38, 0x2B);

const SIZE: usize = 4;
const CELL: f32 = 30.0;
const GRID: f32 = SIZE as f32 * CELL;
const FRAME: f32 = 3.0;
const FRAME_RADIUS: f32 = 8.0;

// Whole pixels only: half a pixel makes the outline thicker on one side.
const PIECE_SIZE: f32 = 22.0;
const PIECE_OUTLINE: f32 = 3.0;
const CAPTURE_RING_WIDTH: f32 = 2.0;
const DOT_SIZE: f32 = 8.0;

/// What a diagram shows, one character per cell, top row first:
/// `.` empty, `o` a cell the piece can go to, `W` a white piece, `B` a black piece,
/// `X` a black piece about to be captured, `*` a white piece on a winning (yellow) cell,
/// `^` and `v` an arrow up and down.
pub type Diagram = [&'static str; SIZE];

/// A small 4x4 board drawn with nodes: 16 cells, and discs and arrows on them.
pub fn spawn_mini_board(parent: &mut ChildSpawnerCommands, diagram: Diagram) {
    parent
        .spawn((
            Node {
                width: Val::Px(GRID + 2.0 * FRAME),
                height: Val::Px(GRID + 2.0 * FRAME),
                flex_shrink: 0.0,
                padding: UiRect::all(Val::Px(FRAME)),
                border_radius: BorderRadius::all(Val::Px(FRAME_RADIUS)),
                ..default()
            },
            BackgroundColor(UI_OUTLINE),
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    width: Val::Px(GRID),
                    height: Val::Px(GRID),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|grid| {
                    for (y, row) in diagram.iter().enumerate() {
                        for (x, symbol) in row.chars().enumerate() {
                            spawn_cell(grid, x, y, symbol);
                        }
                    }
                });
        });
}

fn spawn_cell(grid: &mut ChildSpawnerCommands, x: usize, y: usize, symbol: char) {
    let background = match symbol {
        '*' => WIN_CELL,
        _ if (x + y).is_multiple_of(2) => UI_CREAM,
        _ => BOARD_DARK,
    };

    grid.spawn((
        Node {
            width: Val::Px(CELL),
            height: Val::Px(CELL),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: cell_radius(x, y),
            ..default()
        },
        BackgroundColor(background),
    ))
    .with_children(|cell| match symbol {
        '.' => {}
        'o' => spawn_dot(cell),
        'W' | '*' => spawn_disc(cell, PIECE_SIZE, PIECE_OUTLINE, DISC_WHITE),
        'B' => spawn_disc(cell, PIECE_SIZE, PIECE_OUTLINE, DISC_BLACK),
        'X' => spawn_captured(cell),
        '^' => spawn_arrow(cell, true),
        'v' => spawn_arrow(cell, false),
        other => warn!("Unknown symbol '{other}' in a mini board"),
    });
}

fn cell_radius(x: usize, y: usize) -> BorderRadius {
    let last = SIZE - 1;
    let inner = Val::Px(FRAME_RADIUS - FRAME);
    let corner = |is_corner: bool| if is_corner { inner } else { Val::ZERO };

    BorderRadius {
        top_left: corner(x == 0 && y == 0),
        top_right: corner(x == last && y == 0),
        bottom_left: corner(x == 0 && y == last),
        bottom_right: corner(x == last && y == last),
    }
}

fn spawn_dot(cell: &mut ChildSpawnerCommands) {
    cell.spawn((
        Node {
            width: Val::Px(DOT_SIZE),
            height: Val::Px(DOT_SIZE),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            ..default()
        },
        BackgroundColor(Color::srgba_u8(0x2B, 0x1D, 0x12, 140)),
    ));
}

// A black piece with a red ring around it
fn spawn_captured(cell: &mut ChildSpawnerCommands) {
    cell.spawn((
        Node {
            padding: UiRect::all(Val::Px(CAPTURE_RING_WIDTH)),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            ..default()
        },
        BackgroundColor(CAPTURE_RING),
    ))
    .with_children(|ring| {
        spawn_disc(ring, PIECE_SIZE, PIECE_OUTLINE, DISC_BLACK);
    });
}

// A chevron made of two short bars turned 45 degrees (positive angles turn clockwise in the UI).
// Text is not an option: the font has no arrow glyphs.
const ARROW_BOX: f32 = 18.0;
const ARM_LENGTH: f32 = 9.4;
const ARM_THICKNESS: f32 = 3.0;
const ARM_SHIFT: f32 = 2.25;

fn spawn_arrow(cell: &mut ChildSpawnerCommands, up: bool) {
    // Pointing down, the left arm goes down to the right and the right arm up to the right.
    let (left, right) = if up { (-45.0, 45.0) } else { (45.0, -45.0) };

    cell.spawn(Node {
        width: Val::Px(ARROW_BOX),
        height: Val::Px(ARROW_BOX),
        ..default()
    })
    .with_children(|arrow| {
        spawn_arm(arrow, -ARM_SHIFT, left);
        spawn_arm(arrow, ARM_SHIFT, right);
    });
}

fn spawn_arm(arrow: &mut ChildSpawnerCommands, shift: f32, degrees: f32) {
    arrow.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((ARROW_BOX - ARM_LENGTH) / 2.0 + shift),
            top: Val::Px((ARROW_BOX - ARM_THICKNESS) / 2.0),
            width: Val::Px(ARM_LENGTH),
            height: Val::Px(ARM_THICKNESS),
            border_radius: BorderRadius::all(Val::Px(ARM_THICKNESS / 2.0)),
            ..default()
        },
        UiTransform {
            rotation: Rot2::degrees(degrees),
            ..default()
        },
        BackgroundColor(UI_OUTLINE),
    ));
}