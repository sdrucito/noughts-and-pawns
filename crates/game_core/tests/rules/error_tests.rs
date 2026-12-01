//! Tests that each rejected move reports the right MoveError

use game_core::game::errors::MoveError;
use game_core::game::game_state::{GameState, Position};
use game_core::game::piece::PieceKind;
use game_core::game::player::Player;
use game_core::game::rules::{apply_move, Move};

fn pos(x: usize, y: usize) -> Position {
    Position { x, y }
}

fn place_move(kind: PieceKind, x: usize, y: usize) -> Move {
    Move::PlacePiece { kind, position: pos(x, y) }
}

fn move_piece(from: (usize, usize), to: (usize, usize)) -> Move {
    Move::MovePiece { from: pos(from.0, from.1), to: pos(to.0, to.1) }
}

/// Places a piece for the current player, then gives the turn back to White
fn place_for_white(state: &mut GameState, kind: PieceKind, x: usize, y: usize) {
    state.current_player = Player::White;
    apply_move(state, place_move(kind, x, y)).unwrap();
    state.current_player = Player::White;
}

/// Places a piece for Black, then gives the turn back to White
fn place_for_black(state: &mut GameState, kind: PieceKind, x: usize, y: usize) {
    state.current_player = Player::Black;
    apply_move(state, place_move(kind, x, y)).unwrap();
    state.current_player = Player::White;
}

/// Placing outside the board is rejected
#[test]
fn place_outside_board_returns_out_of_bounds() {
    let mut state = GameState::new();

    let result = apply_move(&mut state, place_move(PieceKind::Rook, 4, 0));

    assert_eq!(result, Err(MoveError::OutOfBounds));
}

/// Placing on an occupied cell is rejected
#[test]
fn place_on_occupied_cell_returns_cell_not_empty() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 1, 1);

    let result = apply_move(&mut state, place_move(PieceKind::Knight, 1, 1));

    assert_eq!(result, Err(MoveError::CellNotEmpty));
}

/// Placing a piece that is not in the reserve is rejected
#[test]
fn place_unavailable_piece_returns_piece_not_in_reserve() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);

    let result = apply_move(&mut state, place_move(PieceKind::Rook, 2, 2));

    assert_eq!(result, Err(MoveError::PieceNotInReserve));
}

/// Moving to or from a cell outside the board is rejected
#[test]
fn move_outside_board_returns_out_of_bounds() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);

    assert_eq!(apply_move(&mut state, move_piece((0, 0), (4, 0))), Err(MoveError::OutOfBounds));
    assert_eq!(apply_move(&mut state, move_piece((4, 0), (0, 0))), Err(MoveError::OutOfBounds));
}

/// Moving from an empty cell is rejected
#[test]
fn move_from_empty_cell_returns_no_piece_at_source() {
    let mut state = GameState::new();

    let result = apply_move(&mut state, move_piece((0, 0), (0, 1)));

    assert_eq!(result, Err(MoveError::NoPieceAtSource));
}

/// Moving an opponent's piece is rejected
#[test]
fn move_opponent_piece_returns_not_your_piece() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);
    place_for_black(&mut state, PieceKind::Rook, 1, 1);

    let result = apply_move(&mut state, move_piece((1, 1), (1, 2)));

    assert_eq!(result, Err(MoveError::NotYourPiece));
}

/// Moving a piece onto its own cell is rejected
#[test]
fn move_to_same_cell_returns_same_square() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);

    let result = apply_move(&mut state, move_piece((0, 0), (0, 0)));

    assert_eq!(result, Err(MoveError::SameSquare));
}

/// Each piece reports its own invalid pattern
#[test]
fn invalid_pattern_reports_the_piece_kind() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);
    place_for_white(&mut state, PieceKind::Bishop, 3, 0);
    place_for_white(&mut state, PieceKind::Knight, 1, 2);
    place_for_white(&mut state, PieceKind::Pawn, 3, 2);

    assert_eq!(apply_move(&mut state, move_piece((0, 0), (1, 1))), Err(MoveError::InvalidPattern(PieceKind::Rook)));
    assert_eq!(apply_move(&mut state, move_piece((3, 0), (3, 1))), Err(MoveError::InvalidPattern(PieceKind::Bishop)));
    assert_eq!(apply_move(&mut state, move_piece((1, 2), (2, 3))), Err(MoveError::InvalidPattern(PieceKind::Knight)));
    assert_eq!(apply_move(&mut state, move_piece((3, 2), (3, 0))), Err(MoveError::InvalidPattern(PieceKind::Pawn)));
}

/// Sliding pieces cannot jump over other pieces
#[test]
fn blocked_path_returns_path_blocked() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);
    place_for_black(&mut state, PieceKind::Pawn, 0, 1);

    let result = apply_move(&mut state, move_piece((0, 0), (0, 2)));

    assert_eq!(result, Err(MoveError::PathBlocked));
}

/// A piece cannot capture a piece of the same player
#[test]
fn capture_own_piece_returns_cannot_capture_own_piece() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);
    place_for_white(&mut state, PieceKind::Bishop, 0, 2);

    let result = apply_move(&mut state, move_piece((0, 0), (0, 2)));

    assert_eq!(result, Err(MoveError::CannotCaptureOwnPiece));
}

/// A pawn cannot capture a piece of the same player diagonally
#[test]
fn pawn_capture_own_piece_returns_cannot_capture_own_piece() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Pawn, 1, 1);
    place_for_white(&mut state, PieceKind::Rook, 2, 2);

    let result = apply_move(&mut state, move_piece((1, 1), (2, 2)));

    assert_eq!(result, Err(MoveError::CannotCaptureOwnPiece));
}

/// A pawn cannot advance into an occupied cell
#[test]
fn pawn_forward_into_occupied_cell_returns_pawn_blocked() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Pawn, 1, 0);
    place_for_black(&mut state, PieceKind::Rook, 1, 1);

    let result = apply_move(&mut state, move_piece((1, 0), (1, 1)));

    assert_eq!(result, Err(MoveError::PawnBlocked));
}

/// A pawn cannot move diagonally without capturing
#[test]
fn pawn_diagonal_without_capture_returns_pawn_diagonal_needs_capture() {
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Pawn, 1, 1);

    let result = apply_move(&mut state, move_piece((1, 1), (2, 2)));

    assert_eq!(result, Err(MoveError::PawnDiagonalNeedsCapture));
}

/// A rejected move leaves the whole state untouched
#[test]
fn rejected_moves_leave_state_unchanged() {
    // Given
    let mut state = GameState::new();
    place_for_white(&mut state, PieceKind::Rook, 0, 0);
    place_for_black(&mut state, PieceKind::Bishop, 1, 1);

    let rejected = [
        place_move(PieceKind::Knight, 4, 0),         // outside the board
        place_move(PieceKind::Knight, 1, 1),         // occupied cell
        place_move(PieceKind::Rook, 2, 2),           // rook already placed
        move_piece((0, 0), (1, 1)),                  // rook diagonal
        move_piece((0, 0), (0, 0)),                  // same cell
        move_piece((1, 1), (2, 2)),                  // opponent's piece
        move_piece((3, 3), (3, 2)),                  // empty source
        move_piece((0, 0), (4, 0)),                  // outside the board
    ];

    for mv in rejected {
        let before = state.clone();

        // When
        let result = apply_move(&mut state, mv);

        // Then
        assert!(result.is_err(), "{mv:?} should be rejected");
        assert_eq!(state, before, "{mv:?} changed the state");
    }
}

/// Every error has a readable message
#[test]
fn errors_have_readable_messages() {
    let all = [
        MoveError::GameOver,
        MoveError::OutOfBounds,
        MoveError::CellNotEmpty,
        MoveError::PieceNotInReserve,
        MoveError::NoPieceAtSource,
        MoveError::NotYourPiece,
        MoveError::SameSquare,
        MoveError::InvalidPattern(PieceKind::Pawn),
        MoveError::InvalidPattern(PieceKind::Rook),
        MoveError::InvalidPattern(PieceKind::Knight),
        MoveError::InvalidPattern(PieceKind::Bishop),
        MoveError::PathBlocked,
        MoveError::CannotCaptureOwnPiece,
        MoveError::PawnBlocked,
        MoveError::PawnDiagonalNeedsCapture,
    ];

    for error in all {
        assert!(!error.to_string().is_empty(), "{error:?} has an empty message");
    }
    assert_eq!(MoveError::GameOver.to_string(), "Game is already over");
}
