use game_core::game::piece::{PawnDirection, Piece, PieceKind};
use game_core::game::player::Player;

/// Tests related to Piece
mod piece_tests {
    use super::*;

    /// A new pawn starts moving forward
    #[test]
    fn new_pawn_starts_with_forward_direction() {
        // When
        let white = Piece::new(Player::White, PieceKind::Pawn);
        let black = Piece::new(Player::Black, PieceKind::Pawn);

        // Then
        assert_eq!(white.pawn_dir, Some(PawnDirection::Forward));
        assert_eq!(black.pawn_dir, Some(PawnDirection::Forward));
    }

    /// Only pawns have a direction
    #[test]
    fn new_non_pawn_has_no_direction() {
        for kind in [PieceKind::Rook, PieceKind::Knight, PieceKind::Bishop] {
            // When
            let piece = Piece::new(Player::White, kind);

            // Then
            assert_eq!(piece.pawn_dir, None);
        }
    }

    /// A new piece keeps the owner and the kind it was created with
    #[test]
    fn new_piece_keeps_owner_and_kind() {
        // When
        let piece = Piece::new(Player::Black, PieceKind::Knight);

        // Then
        assert_eq!(piece.owner, Player::Black);
        assert_eq!(piece.kind, PieceKind::Knight);
    }

    /// Reversing a direction twice gives back the original one
    #[test]
    fn reversed_direction_flips_and_restores() {
        assert_eq!(PawnDirection::Forward.reversed(), PawnDirection::Backward);
        assert_eq!(PawnDirection::Backward.reversed(), PawnDirection::Forward);
        assert_eq!(PawnDirection::Forward.reversed().reversed(), PawnDirection::Forward);
    }
}
