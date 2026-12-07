use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;
use crate::AppState;
use super::super::shared::constants::{BLACK_RESERVE_X, WHITE_RESERVE_X, PIECE_Z};
use super::super::shared::utils::board_center;

pub const PIECE_SIZE: f32 = 125.0;
const SLOT_SIZE: f32 = 88.0;
const SLOT_PITCH: f32 = SLOT_SIZE + 6.0;
pub const PIECE_HIT_RADIUS: f32 = SLOT_SIZE / 2.0;

const RESERVE_LAYOUT: [ReserveSlot; 4] = [
    ReserveSlot { kind: PieceKind::Pawn,   y: 1.5 * SLOT_PITCH },
    ReserveSlot { kind: PieceKind::Rook,   y: 0.5 * SLOT_PITCH },
    ReserveSlot { kind: PieceKind::Knight, y: -0.5 * SLOT_PITCH },
    ReserveSlot { kind: PieceKind::Bishop, y: -1.5 * SLOT_PITCH },
];
struct ReserveSlot {
    kind: PieceKind,
    y: f32,
}
#[derive(Component)]
pub struct BoardPosition {
    pub x: i32,
    pub y: i32,
}
#[derive(Component)]
pub struct PieceVisual {
    pub owner: Player,
    pub kind: PieceKind,
}
pub struct PiecesPlugin;
impl Plugin for PiecesPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(AppState::InGame), (despawn_pieces, spawn_reserve_pieces).chain())
            .add_systems(OnEnter(AppState::MainMenu), despawn_pieces);
    }
}

fn spawn_reserve_pieces(mut commands: Commands, asset_server: Res<AssetServer>) {
    for piece in RESERVE_LAYOUT {
        spawn_piece_in_reserve(&mut commands, asset_server.as_ref(), Player::White, piece.kind);
    }
    for piece in RESERVE_LAYOUT {
        spawn_piece_in_reserve(&mut commands, asset_server.as_ref(), Player::Black, piece.kind);
    }
}

fn spawn_piece(commands: &mut Commands, asset_server: &AssetServer, owner: Player,
                   kind: PieceKind, position: Vec3) -> Entity {
    let texture = asset_server.load_with_settings(sprite_path(owner, kind), |settings: &mut ImageLoaderSettings| {
        settings.sampler = ImageSampler::linear();
    });

    commands.spawn((
            Sprite {
                image: texture,
                custom_size: Some(Vec2::splat(PIECE_SIZE)),
                ..default()
            },
            Transform::from_translation(position),
            GlobalTransform::default(),
            PieceVisual { owner, kind },
        ))
        .id()
}
pub fn spawn_piece_in_reserve(commands: &mut Commands, asset_server: &AssetServer, owner: Player,
    kind: PieceKind) -> Entity {
    let position = reserve_position(owner, kind);
    spawn_piece(commands, asset_server, owner, kind, position)
}

fn despawn_pieces(mut commands: Commands, query: Query<Entity, With<PieceVisual>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
pub fn reserve_position(owner: Player, kind: PieceKind) -> Vec3 {
    let x = match owner {
        Player::White => WHITE_RESERVE_X,
        Player::Black => BLACK_RESERVE_X,
    };

    let y= RESERVE_LAYOUT
        .iter()
        .find(|slot| slot.kind == kind)
        .map(|slot| slot.y)
        .expect("Kind not in reserve layout");

    Vec3::new(x, y + board_center().y, PIECE_Z)
}

fn sprite_path(player: Player, kind: PieceKind) -> String {
    let color = match player {
        Player::White => "white",
        Player::Black => "black",
    };

    let name = match kind {
        PieceKind::Pawn => "pawn",
        PieceKind::Rook => "rook",
        PieceKind::Knight => "knight",
        PieceKind::Bishop => "bishop",
    };

    format!("sprites/{}_{}.png", color, name)
}
