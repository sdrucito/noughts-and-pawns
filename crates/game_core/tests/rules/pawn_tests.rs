use game_core::game::game_state::{GameState, Position};
use game_core::game::errors::MoveError;
use game_core::game::piece::{Piece, PieceKind};
use game_core::game::player::Player;
use game_core::game::rules::{apply_move, Move};

mod pawn_tests {
    use super::*;

    /// A pawn can move one square forward into an empty cell
    #[test]
    fn pawn_can_move_forward() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 0 },
        }).unwrap();
        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 0 },
            to: Position { x: 1, y: 1 },
        });

        // Then
        assert!(result.is_ok());
    }

    /// A pawn cannot move forward into an occupied square
    #[test]
    fn pawn_cannot_move_forward_into_occupied_cell() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 0 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 1 },
        }).unwrap();
        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 0 },
            to: Position { x: 1, y: 1 },
        },
        );

        // Then
        assert!(result.is_err());
    }

    /// A pawn can capture an opponent piece diagonally
    #[test]
    fn pawn_can_capture_diagonally() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 1 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 2, y: 2 },
        }).unwrap();
        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 1 },
            to: Position { x: 2, y: 2 },
        });

        // Then
        assert!(result.is_ok());
        assert!(state.black.has_piece(PieceKind::Pawn));
    }

    /// A pawn cannot move diagonally without capturing a piece
    #[test]
    fn pawn_cannot_move_diagonally_without_capture() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 1 },
        }).unwrap();
        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 1 },
            to: Position { x: 2, y: 2 },
        });

        // Then
        assert!(result.is_err());
    }

    /// A pawn cannot capture a piece owned by the same player
    #[test]
    fn pawn_cannot_capture_own_piece() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 1 },
        }).unwrap();

        state.current_player = Player::White;

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 2, y: 2 },
        }).unwrap();
        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 1 },
            to: Position { x: 2, y: 2 },
        });

        // Then
        assert!(result.is_err());
    }

    /// A pawn reverses its movement direction when reaching the edge of the board
    #[test]
    fn pawn_reverses_direction_at_board_edge() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 2 },
        }).unwrap();
        state.current_player = Player::White;

        apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 2 },
            to: Position { x: 1, y: 3 },
        }).unwrap();

        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 3 },
            to: Position { x: 1, y: 2 },
        });

        // Then
        assert!(result.is_ok());
    }

    /// A pawn cannot move backward before its direction has been reversed
    #[test]
    fn pawn_cannot_move_backward_before_reaching_edge() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 1 },
        }).unwrap();

        state.current_player = Player::White;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 1 },
            to: Position { x: 1, y: 0 },
        });

        // Then
        assert!(result.is_err());
    }
    /// A black pawn moves forward, reaches the edge, reverses direction,
    /// traverses the board backward and reverses again
    #[test]
    fn black_pawn_performs_full_ping_pong_movement() {
        // Given
        let mut state = GameState::new();

        // When
        state.current_player = Player::Black;
        apply_move(&mut state,Move::PlacePiece {
                kind: PieceKind::Pawn,
                position: Position { x: 1, y: 3 },
            }).unwrap();

        state.current_player = Player::Black;
        apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 3 },
                to: Position { x: 1, y: 2 },
            }).unwrap();

        state.current_player = Player::Black;
        apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 2 },
                to: Position { x: 1, y: 1 },
            }).unwrap();

        state.current_player = Player::Black;
        apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 1 },
                to: Position { x: 1, y: 0 },
            }) .unwrap();

        state.current_player = Player::Black;
        apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 0 },
                to: Position { x: 1, y: 1 },
            }).unwrap();

        state.current_player = Player::Black;
        apply_move(&mut state,Move::MovePiece {
                from: Position { x: 1, y: 1 },
                to: Position { x: 1, y: 2 },
            }).unwrap();

        state.current_player = Player::Black;
        let result = apply_move(&mut state,
            Move::MovePiece {
                from: Position { x: 1, y: 2 },
                to: Position { x: 1, y: 3 },
            });

        // Then
        assert!(result.is_ok());
    }

    /// A white pawn placed directly on its forward edge reverses direction immediately
    #[test]
    fn white_pawn_placed_on_forward_edge_moves_backward() {
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
                kind: PieceKind::Pawn,
                position: Position { x: 1, y: 3 },
            }).unwrap();

        state.current_player = Player::White;
        let result = apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 3 },
                to: Position { x: 1, y: 2 },
            });

        assert!(result.is_ok());
    }
    /// A black pawn placed directly on its forward edge reverses direction immediately
    #[test]
    fn black_pawn_placed_on_forward_edge_moves_backward() {
        let mut state = GameState::new();

        state.current_player = Player::Black;
        apply_move(&mut state, Move::PlacePiece {
                kind: PieceKind::Pawn,
                position: Position { x: 1, y: 0 },
            }).unwrap();

        state.current_player = Player::Black;
        let result = apply_move(&mut state, Move::MovePiece {
                from: Position { x: 1, y: 0 },
                to: Position { x: 1, y: 1 },
            });

        assert!(result.is_ok());
    }

    /// A pawn moving backward captures diagonally towards its current direction
    #[test]
    fn backward_pawn_can_capture_diagonally() {
        // Given: a white pawn placed on its forward edge starts moving backward
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 3 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 2, y: 2 },
        }).unwrap();

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 3 },
            to: Position { x: 2, y: 2 },
        });

        // Then
        assert!(result.is_ok());
        assert!(state.black.has_piece(PieceKind::Rook));
    }

    /// A pawn moving backward cannot capture towards its old forward direction
    #[test]
    fn backward_pawn_cannot_capture_towards_old_direction() {
        // Given: the white pawn starts backward on (1, 3) and steps to (1, 2)
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 3 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 3, y: 3 },
        }).unwrap();

        apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 3 },
            to: Position { x: 1, y: 2 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 2, y: 3 },
        }).unwrap();

        // When: the diagonal in the old (forward) direction holds an opponent's piece
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 2 },
            to: Position { x: 2, y: 3 },
        });

        // Then
        assert_eq!(result, Err(MoveError::InvalidPattern(PieceKind::Pawn)));
    }

    /// A black pawn captures diagonally in its own forward direction (decreasing y)
    #[test]
    fn black_pawn_can_capture_diagonally() {
        // Given
        let mut state = GameState::new();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Rook,
            position: Position { x: 2, y: 1 },
        }).unwrap();

        apply_move(&mut state, Move::PlacePiece {
            kind: PieceKind::Pawn,
            position: Position { x: 1, y: 2 },
        }).unwrap();
        state.current_player = Player::Black;

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 2 },
            to: Position { x: 2, y: 1 },
        });

        // Then
        assert!(result.is_ok());
        assert!(state.white.has_piece(PieceKind::Rook));
    }

    /// A pawn without a direction (malformed piece) is rejected instead of causing a panic
    #[test]
    fn pawn_without_direction_is_rejected() {
        // Given: pieces should be built with Piece::new, here the invariant is broken on purpose
        let mut state = GameState::new();
        state.board.set(
            Position { x: 1, y: 1 },
            Some(Piece { owner: Player::White, kind: PieceKind::Pawn, pawn_dir: None }),
        ).unwrap();

        // When
        let result = apply_move(&mut state, Move::MovePiece {
            from: Position { x: 1, y: 1 },
            to: Position { x: 1, y: 2 },
        });

        // Then
        assert_eq!(result, Err(MoveError::InvalidPattern(PieceKind::Pawn)));
    }

}