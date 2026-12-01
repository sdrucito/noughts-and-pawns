use crate::game::errors::MoveError;
use crate::game::piece::Piece;
use crate::game::player::{Player, PlayerState};

pub const BOARD_SIZE: usize = 4;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}
impl Position {
    pub fn is_valid(&self) -> bool {
        self.x < BOARD_SIZE && self.y < BOARD_SIZE
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Board {
    cells: [[Option<Piece>; BOARD_SIZE]; BOARD_SIZE],
}
impl Board {
    pub fn new() -> Self {
        Self {
            cells: [[None; BOARD_SIZE]; BOARD_SIZE],
        }
    }

    /// Returns the piece on `pos`.
    /// `None` means the cell is empty **or outside the board**: use
    /// [`Position::is_valid`] to tell the two cases apart.
    pub fn get(&self, pos: Position) -> Option<Piece> {
        if !pos.is_valid() {
            return None;
        }
        self.cells[pos.y][pos.x]
    }

    /// Puts `piece` on `pos` (or empties the cell with `None`).
    /// Fails with [`MoveError::OutOfBounds`] if `pos` is outside the board.
    pub fn set(&mut self, pos: Position, piece: Option<Piece>) -> Result<(), MoveError> {
        if !pos.is_valid() {
            return Err(MoveError::OutOfBounds);
        }
        self.cells[pos.y][pos.x] = piece;
        Ok(())
    }

    /// `true` only for cells that exist and hold no piece.
    pub fn is_empty_cell(&self, pos: Position) -> bool {
        pos.is_valid() && self.cells[pos.y][pos.x].is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameState {
    pub board: Board,
    pub current_player: Player,
    pub white: PlayerState,
    pub black: PlayerState,
    pub winner: Option<Player>,
}
impl GameState {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            current_player: Player::White,
            white: PlayerState::new(Player::White),
            black: PlayerState::new(Player::Black),
            winner: None
        }
    }
    pub fn player_state(&self, player: Player) -> &PlayerState {
        match player {
            Player::White => &self.white,
            Player::Black => &self.black,
        }
    }
    pub fn player_state_mut(&mut self, player: Player) -> &mut PlayerState {
        match player {
            Player::White => &mut self.white,
            Player::Black => &mut self.black,
        }
    }
    pub fn switch_turn(&mut self) {
        self.current_player = self.current_player.opposite();
    }
    /// `true` once a winner has been decided: `apply_move` rejects any further move.
    pub fn is_over(&self) -> bool {
        self.winner.is_some()
    }
}