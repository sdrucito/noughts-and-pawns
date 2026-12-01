//! Tests related to the end of the game

use game_core::game::errors::MoveError;
use game_core::game::game_state::{GameState, Position};
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;
use game_core::game::rules::{apply_move, valid_moves_for, Move};

fn place(state: &mut GameState, kind: PieceKind, x: usize, y: usize) {
    apply_move(state, Move::PlacePiece {
        kind,
        position: Position { x, y },
    }).unwrap();
}

/// White completes the row y = 0 with its last piece.
/// Black has three pieces on row y = 2 and a bishop still in reserve:
/// placing it on (3, 2) would win for Black if the game were still running.
fn white_wins_by_placement() -> GameState {
    let mut state = GameState::new();

    place(&mut state, PieceKind::Pawn, 0, 0);   // White
    place(&mut state, PieceKind::Pawn, 0, 2);   // Black
    place(&mut state, PieceKind::Rook, 1, 0);   // White
    place(&mut state, PieceKind::Rook, 1, 2);   // Black
    place(&mut state, PieceKind::Knight, 2, 0); // White
    place(&mut state, PieceKind::Knight, 2, 2); // Black
    place(&mut state, PieceKind::Bishop, 3, 0); // White completes the row

    state
}

/// A new game is not over
#[test]
fn game_is_not_over_at_start() {
    // Given
    let state = GameState::new();

    // Then
    assert!(!state.is_over());
}

/// The game is over as soon as a winner is decided
#[test]
fn game_is_over_after_winning_move() {
    // Given
    let state = white_wins_by_placement();

    // Then
    assert!(state.is_over());
    assert_eq!(state.winner, Some(Player::White));
}

/// No piece can be placed once the game is over
#[test]
fn cannot_place_piece_after_game_over() {
    // Given
    let mut state = white_wins_by_placement();

    // When
    let result = apply_move(&mut state, Move::PlacePiece {
        kind: PieceKind::Bishop,
        position: Position { x: 3, y: 2 },
    });

    // Then
    assert_eq!(result, Err(MoveError::GameOver));
}

/// No piece can be moved once the game is over
#[test]
fn cannot_move_piece_after_game_over() {
    // Given: the rook on (1, 0) could normally move to (1, 1)
    let mut state = white_wins_by_placement();

    // When
    let result = apply_move(&mut state, Move::MovePiece {
        from: Position { x: 1, y: 0 },
        to: Position { x: 1, y: 1 },
    });

    // Then
    assert_eq!(result, Err(MoveError::GameOver));
    assert!(state.board.get(Position { x: 1, y: 0 }).is_some());
}

/// The winner cannot change after the game is over, even if the opponent would complete a line
#[test]
fn winner_cannot_change_after_game_over() {
    // Given
    let mut state = white_wins_by_placement();
    state.current_player = Player::Black;

    // When: Black tries to complete row y = 2
    let result = apply_move(&mut state, Move::PlacePiece {
        kind: PieceKind::Bishop,
        position: Position { x: 3, y: 2 },
    });

    // Then
    assert!(result.is_err());
    assert_eq!(state.winner, Some(Player::White));
    assert!(state.board.is_empty_cell(Position { x: 3, y: 2 }));
}

/// A winning move does not pass the turn: the current player stays the winner
#[test]
fn winning_move_does_not_pass_the_turn() {
    // Given
    let state = white_wins_by_placement();

    // Then
    assert_eq!(state.current_player, Player::White);
}

/// A move that does not win passes the turn
#[test]
fn non_winning_move_passes_the_turn() {
    // Given
    let mut state = GameState::new();

    // When
    place(&mut state, PieceKind::Pawn, 0, 0);

    // Then
    assert_eq!(state.current_player, Player::Black);
    assert!(!state.is_over());
}

/// No valid moves are suggested once the game is over
#[test]
fn no_valid_moves_after_game_over() {
    // Given: White is still the current player and the rook on (1, 0) could move
    let state = white_wins_by_placement();

    // When
    let moves = valid_moves_for(&state, Position { x: 1, y: 0 });

    // Then
    assert!(moves.is_empty());
}
