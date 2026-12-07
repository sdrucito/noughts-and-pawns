use bevy::color::Color;
use game_core::game::game_state::BOARD_SIZE as CORE_BOARD_SIZE;

pub const WINDOW_WIDTH: u32 = 960;
pub const WINDOW_HEIGHT: u32 = 640;
// Cells per side, taken from the core so view and rules cannot diverge.
pub const GRID_NUMBER: u32 = CORE_BOARD_SIZE as u32;

pub const CELL_SIZE: f32 = 96.0;
pub const BOARD_PIXEL_SIZE: f32 = CELL_SIZE * GRID_NUMBER as f32;

pub const HALF_BOARD_PIXEL_SIZE: f32 = BOARD_PIXEL_SIZE / 2.0;

pub const WHITE_RESERVE_X: f32 = -308.0;
pub const BLACK_RESERVE_X: f32 = 308.0;
pub const BACKGROUND_Z: f32 = -10.0;
pub const PIECE_Z:f32 = 10.0;
pub const DRAGGING_PIECE_Z: f32 = PIECE_Z + 1.0;
pub const HIGHLIGHT_Z:f32 = 5.0;

pub const HIGHLIGHT_CELL: Color = Color::srgba(1.0, 1.0, 0.0, 0.5);
pub const MOVE_INDICATOR_Z: f32 = PIECE_Z - 1.0;
pub const MOVE_INDICATOR_SIZE: f32 = 42.0;
pub const CAPTURE_OVERLAY_SIZE: f32 = CELL_SIZE;
pub const MOVE_INDICATOR_FREE: Color = Color::srgba(0.0, 1.0, 0.0, 0.4);
pub const MOVE_INDICATOR_CAPTURED: Color = Color::srgba(1.0, 0.0, 0.0, 0.5);

pub const NORMAL_BUTTON_COLOR: Color  = Color::srgb(0.3, 0.3, 0.3);
pub const HOVERED_BUTTON_COLOR: Color = Color::srgb(0.5, 0.5, 0.5);
pub const PRESSED_BUTTON_COLOR: Color = Color::srgb(0.2, 0.6, 0.9);
pub const TEXT_COLOR1: Color  = Color::srgb_u8(251, 246, 232);
pub const TEXT_COLOR2: Color  = Color::srgb_u8(43, 29, 18);

// Cartoon UI palette (from the "Mockup menù" canvas)
pub const UI_OUTLINE: Color = Color::srgb_u8(0x2B, 0x1D, 0x12);
pub const UI_CREAM: Color = Color::srgb_u8(0xF2, 0xEB, 0xD9);
pub const UI_PANEL: Color = Color::srgb_u8(0xFB, 0xF6, 0xE8);
pub const UI_BROWN: Color = Color::srgb_u8(0x8C, 0x5F, 0x3E);
pub const UI_MUTED: Color = Color::srgb_u8(0x6B, 0x4A, 0x30);