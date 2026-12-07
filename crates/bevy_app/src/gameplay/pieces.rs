use bevy::prelude::*;
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;
use crate::AppState;
use super::super::shared::constants::{BLACK_RESERVE_X, WHITE_RESERVE_X, PIECE_Z};
use super::super::shared::display::{tier_sprite, DisplayTier};
use super::super::shared::utils::board_center;


const SLOT_PITCH: f32 = 96.0;
pub const PIECE_HIT_RADIUS: f32 = SLOT_PITCH / 2.0;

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

fn spawn_reserve_pieces(mut commands: Commands, asset_server: Res<AssetServer>, tier: Res<DisplayTier>) {
    for owner in [Player::White, Player::Black] {
        for piece in RESERVE_LAYOUT {
            spawn_piece_in_reserve(&mut commands, asset_server.as_ref(), *tier, owner, piece.kind);
        }
    }
}

fn spawn_piece(commands: &mut Commands, asset_server: &AssetServer, tier: DisplayTier, owner: Player,
                   kind: PieceKind, position: Vec3) -> Entity {
    commands.spawn((
            tier_sprite(tier, asset_server, &sprite_path(owner, kind), position),
            PieceVisual { owner, kind },
        ))
        .id()
}
pub fn spawn_piece_in_reserve(commands: &mut Commands, asset_server: &AssetServer, tier: DisplayTier,
    owner: Player, kind: PieceKind) -> Entity {
    let position = reserve_position(owner, kind);
    spawn_piece(commands, asset_server, tier, owner, kind, position)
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

    format!("sprites/{color}_{name}.png")
}
