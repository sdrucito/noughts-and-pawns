use std::fmt;

use crate::game::piece::PieceKind;

/// Why a move (or a board access) was rejected.
///
/// `Display` gives a short message, so frontends can still print the error
/// with `{}` or `to_string()`; they can also `match` on the variant (e.g. to pick
/// a localized text or to highlight the offending cell).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    /// A winner has already been decided: no more moves are accepted.
    GameOver,
    /// A position (source, target or placement) is outside the board.
    OutOfBounds,
    /// Placement on an occupied cell.
    CellNotEmpty,
    /// The piece to place is not in the current player's reserve.
    PieceNotInReserve,
    /// The source cell of a move is empty.
    NoPieceAtSource,
    /// The piece at the source cell belongs to the opponent.
    NotYourPiece,
    /// Source and destination are the same cell.
    SameSquare,
    /// The piece cannot move like that
    /// (rook: straight lines, bishop: diagonals, knight: L shape, pawn: any other pattern).
    InvalidPattern(PieceKind),
    /// Another piece sits between source and destination.
    PathBlocked,
    /// The destination holds a piece of the same player.
    CannotCaptureOwnPiece,
    /// A pawn cannot advance into an occupied cell.
    PawnBlocked,
    /// A pawn can move diagonally only to capture.
    PawnDiagonalNeedsCapture,
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            MoveError::GameOver => "Game is already over",
            MoveError::OutOfBounds => "Position is outside the board",
            MoveError::CellNotEmpty => "Target cell is not empty",
            MoveError::PieceNotInReserve => "That piece is not available in your reserve",
            MoveError::NoPieceAtSource => "No piece at source position",
            MoveError::NotYourPiece => "You can only move your own pieces",
            MoveError::SameSquare => "Source and destination are the same",
            MoveError::InvalidPattern(PieceKind::Rook) => "Rook must move in straight lines",
            MoveError::InvalidPattern(PieceKind::Bishop) => "Bishop must move diagonally",
            MoveError::InvalidPattern(PieceKind::Knight) => "Knight must move in L shape",
            MoveError::InvalidPattern(PieceKind::Pawn) => "Invalid pawn move",
            MoveError::PathBlocked => "Path is blocked",
            MoveError::CannotCaptureOwnPiece => "Cannot capture your own piece",
            MoveError::PawnBlocked => "Pawn cannot move forward into an occupied square",
            MoveError::PawnDiagonalNeedsCapture => "Pawn can only move diagonally when capturing",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for MoveError {}