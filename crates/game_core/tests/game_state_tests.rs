use game_core::game::game_state::{GameState, Position};
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;

/// Tests related to GameState
mod game_state_tests {
    use game_core::game::errors::MoveError;
    use game_core::game::piece::Piece;
    use super::*;

    /// The game starts with an empty board
    #[test]
    fn game_starts_with_empty_board() {
        // Given
        let state = GameState::new();

        // Then
        for y in 0..4 {
            for x in 0..4 {
                assert!(state.board.get(Position { x, y }).is_none());
            }
        }
    }

    /// The game starts with White as the current player
    #[test]
    fn game_starts_with_white_player() {
        // Given
        let state = GameState::new();

        // Then
        assert_eq!(state.current_player, Player::White);
    }

    /// Switching turn alternates the current player
    #[test]
    fn switch_turn_alternates_player() {
        // Given
        let mut state = GameState::new();

        // When
        state.switch_turn();

        // Then
        assert_eq!(state.current_player, Player::Black);

        // When
        state.switch_turn();

        // Then
        assert_eq!(state.current_player, Player::White);
    }

    /// current_player_state_mut allows mutating the active player's state
    #[test]
    fn current_player_state_mut_returns_mutable_state() {
        // Given
        let mut state = GameState::new();

        // When
        state.player_state_mut(state.current_player).remove_piece(PieceKind::Pawn);

        // Then
        assert!(!state.player_state(state.current_player).has_piece(PieceKind::Pawn));
    }

    /// player_state_mut returns the correct PlayerState for a given player
    #[test]
    fn player_state_returns_correct_state_for_both_players() {
        // Given
        let mut state = GameState::new();

        // When
        state.player_state_mut(Player::Black).remove_piece(PieceKind::Pawn);

        // Then
        assert!(!state.player_state(Player::Black).has_piece(PieceKind::Pawn));
        assert!(state.player_state(Player::White).has_piece(PieceKind::Pawn));
    }

    /// A piece put on the board can be read back, and the cell can be emptied again
    #[test]
    fn board_set_and_get_roundtrip() {
        // Given
        let mut state = GameState::new();
        let pos = Position { x: 2, y: 3 };
        let piece = Piece::new(Player::Black, PieceKind::Knight);

        // When
        state.board.set(pos, Some(piece)).unwrap();

        // Then
        assert_eq!(state.board.get(pos), Some(piece));
        assert!(!state.board.is_empty_cell(pos));

        // When
        state.board.set(pos, None).unwrap();

        // Then
        assert_eq!(state.board.get(pos), None);
        assert!(state.board.is_empty_cell(pos));
    }

    /// Reading a cell outside the board returns None instead of panicking
    #[test]
    fn board_get_outside_returns_none() {
        // Given
        let state = GameState::new();

        // Then
        assert_eq!(state.board.get(Position { x: 4, y: 0 }), None);
        assert_eq!(state.board.get(Position { x: 0, y: 4 }), None);
        assert_eq!(state.board.get(Position { x: 100, y: 100 }), None);
    }

    /// Writing a cell outside the board fails and leaves the board untouched
    #[test]
    fn board_set_outside_returns_error() {
        // Given
        let mut state = GameState::new();
        let before = state.clone();

        // When
        let result = state.board.set(
            Position { x: 4, y: 0 },
            Some(Piece::new(Player::White, PieceKind::Rook)),
        );

        // Then
        assert_eq!(result, Err(MoveError::OutOfBounds));
        assert_eq!(state, before);
    }

    /// A cell outside the board is not an empty cell
    #[test]
    fn cell_outside_board_is_not_empty() {
        // Given
        let state = GameState::new();

        // Then
        assert!(state.board.is_empty_cell(Position { x: 3, y: 3 }));
        assert!(!state.board.is_empty_cell(Position { x: 4, y: 3 }));
    }

    /// A cloned state is independent from the original
    #[test]
    fn cloned_state_is_independent() {
        // Given
        let mut original = GameState::new();
        let snapshot = original.clone();

        // When
        original.switch_turn();
        original.player_state_mut(Player::White).remove_piece(PieceKind::Rook);
        original.board.set(
            Position { x: 0, y: 0 },
            Some(Piece::new(Player::White, PieceKind::Pawn)),
        ).unwrap();

        // Then
        assert_ne!(original, snapshot);
        assert_eq!(snapshot.current_player, Player::White);
        assert!(snapshot.white.has_piece(PieceKind::Rook));
        assert!(snapshot.board.is_empty_cell(Position { x: 0, y: 0 }));
    }
}