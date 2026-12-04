use game_core::game::game_state::{GameState, Position};
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;

mod win_condition_tests {
    use game_core::game::piece::Piece;
    use game_core::game::rules::{apply_move, check_win_condition, winning_line, Move};
    use super::*;

    /// Puts a piece directly on the board, bypassing the reserve (to build arbitrary positions)
    fn put(state: &mut GameState, x: usize, y: usize, owner: Player, kind: PieceKind) {
        state.board.set(Position { x, y }, Some(Piece::new(owner, kind))).unwrap();
    }

    /// A player wins with four pieces aligned horizontally
    #[test]
    fn win_with_horizontal_line() {
        // Given
        let mut state = GameState::new();

        // When
        for x in 0..4 {
            put(&mut state, x, 0, Player::White, PieceKind::Pawn);
        }

        // Then
        assert_eq!(check_win_condition(&state, Player::White), Some(Player::White));
    }

    /// A player wins with four pieces aligned vertically
    #[test]
    fn win_with_vertical_line() {
        // Given
        let mut state = GameState::new();

        // When
        for y in 0..4 {
            put(&mut state, 1, y, Player::White, PieceKind::Pawn);
        }

        // Then
        assert_eq!(check_win_condition(&state, Player::White), Some(Player::White));
    }

    /// A player wins with four pieces on the main diagonal
    #[test]
    fn win_with_main_diagonal() {
        // Given
        let mut state = GameState::new();

        // When
        for i in 0..4 {
            put(&mut state, i, i, Player::White, PieceKind::Pawn);
        }

        // Then
        assert_eq!(check_win_condition(&state, Player::White), Some(Player::White));
    }

    /// A player wins with four pieces on the secondary diagonal
    #[test]
    fn win_with_secondary_diagonal() {
        // Given
        let mut state = GameState::new();

        // When
        for i in 0..4 {
            put(&mut state, 3 - i, i, Player::White, PieceKind::Pawn);
        }

        // Test
        assert_eq!(check_win_condition(&state, Player::White), Some(Player::White));
    }

    /// A line with mixed player pieces does not trigger a win
    #[test]
    fn no_win_with_mixed_player_line() {
        let mut state = GameState::new();

        put(&mut state, 0, 0, Player::White, PieceKind::Pawn);
        put(&mut state, 1, 0, Player::Black, PieceKind::Pawn);
        put(&mut state, 2, 0, Player::White, PieceKind::Rook);
        put(&mut state, 3, 0, Player::White, PieceKind::Bishop);

        assert_eq!(check_win_condition(&state, Player::White), None);
    }

    /// Placing the fourth aligned piece updates the game's winner
    #[test]
    fn placing_piece_can_trigger_win() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 0, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 0, y: 2 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 1, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 1, y: 2 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Knight,
            position: Position { x: 2, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Knight,
            position: Position { x: 2, y: 2 },
        }).unwrap();

        // When
        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Bishop,
            position: Position { x: 3, y: 0 },
        }).unwrap();

        // Then
        assert_eq!(state.winner, Some(Player::White));
    }

    /// Moving a piece into the fourth aligned position updates the game's winner
    #[test]
    fn moving_piece_can_trigger_win() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 0, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 0, y: 3 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Bishop,
            position: Position { x: 1, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Bishop,
            position: Position { x: 1, y: 2 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Knight,
            position: Position { x: 2, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Knight,
            position: Position { x: 2, y: 3 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 3, y: 1 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 3, y: 2 },
        }).unwrap();

        // When
        apply_move(&mut state, Move::MovePiece {
            from: Position { x: 3, y: 1 },
            to: Position { x: 3, y: 0 },
        }).unwrap();

        // Then
        assert_eq!(state.winner, Some(Player::White));
    }

    /// The winning line lists the four cells of the row, column or diagonal
    #[test]
    fn winning_line_returns_the_cells_of_the_line() {
        // Given
        let mut state = GameState::new();
        for y in 0..4 {
            put(&mut state, 2, y, Player::Black, PieceKind::Pawn);
        }

        // When
        let line = winning_line(&state, Player::Black).unwrap();

        // Then
        assert_eq!(line, [
            Position { x: 2, y: 0 },
            Position { x: 2, y: 1 },
            Position { x: 2, y: 2 },
            Position { x: 2, y: 3 },
        ]);
    }

    /// The anti-diagonal is reported from top to bottom, and only for the player who owns it
    #[test]
    fn winning_line_finds_the_secondary_diagonal_of_its_owner_only() {
        // Given
        let mut state = GameState::new();
        for i in 0..4 {
            put(&mut state, 3 - i, i, Player::White, PieceKind::Pawn);
        }

        // Then
        assert_eq!(winning_line(&state, Player::White).unwrap()[0], Position { x: 3, y: 0 });
        assert_eq!(winning_line(&state, Player::Black), None);
    }

    /// Three pieces and a stranger do not make a line
    #[test]
    fn no_winning_line_with_a_stranger_in_the_row() {
        // Given
        let mut state = GameState::new();
        for x in 0..3 {
            put(&mut state, x, 1, Player::White, PieceKind::Pawn);
        }
        put(&mut state, 3, 1, Player::Black, PieceKind::Pawn);

        // Then
        assert_eq!(winning_line(&state, Player::White), None);
    }
}