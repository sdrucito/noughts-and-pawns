use crate::game::errors::MoveError;
use crate::game::game_state::{BOARD_SIZE, GameState, Position};
use crate::game::piece::{PawnDirection, Piece, PieceKind};
use crate::game::player::Player;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    PlacePiece {
        kind: PieceKind,
        position: Position,
    },
    MovePiece {
        from: Position,
        to: Position
    }
}

pub fn apply_move(state: &mut GameState, mv: Move) -> Result<(), MoveError> {
    if state.is_over() {
        return Err(MoveError::GameOver);
    }

    match mv {
        Move::PlacePiece { kind, position } => {
            if !position.is_valid() {
                return Err(MoveError::OutOfBounds);
            }
            if !state.board.is_empty_cell(position) {
                return Err(MoveError::CellNotEmpty);
            }
            if !state.player_state(state.current_player).has_piece(kind) {
                return Err(MoveError::PieceNotInReserve);
            }

            let mut piece = Piece::new(state.current_player, kind);
            update_pawn_direction_at_edge(&mut piece, position);

            state.board.set(position, Some(piece))?;
            state.player_state_mut(state.current_player).remove_piece(kind);
        }
        Move::MovePiece { from, to } => {
            if !from.is_valid() || !to.is_valid() {
                return Err(MoveError::OutOfBounds);
            }
            validate_move_piece(state, from, to)?;

            let mut piece = state.board.get(from).ok_or(MoveError::NoPieceAtSource)?;
            let captured = state.board.get(to);

            update_pawn_direction_at_edge(&mut piece, to);

            state.board.set(from, None)?;
            state.board.set(to, Some(piece))?;

            if let Some(captured) = captured {
                state.player_state_mut(captured.owner).add_piece(captured.kind);
            }
        }
    }

    end_turn(state);
    Ok(())
}

/// Ends the turn of the player who just moved: if the move completes a line the game
/// is over (and the turn is not passed), otherwise the turn goes to the opponent.
fn end_turn(state: &mut GameState) {
    if let Some(winner) = check_win_condition(state, state.current_player) {
        state.winner = Some(winner);
    } else {
        state.switch_turn();
    }
}

fn validate_move_piece(state: &GameState, from: Position, to: Position) -> Result<(), MoveError> {
    let piece = state.board.get(from).ok_or(MoveError::NoPieceAtSource)?;

    if piece.owner != state.current_player {
        return Err(MoveError::NotYourPiece);
    }

    if from == to {
        return Err(MoveError::SameSquare);
    }

    match piece.kind {
        PieceKind::Rook => validate_rook_move(state, from, to),
        PieceKind::Bishop => validate_bishop_move(state, from, to),
        PieceKind::Knight => validate_knight_move(state, from, to),
        PieceKind::Pawn => validate_pawn_move(state, from, to)
    }
}
fn validate_rook_move(state: &GameState, from: Position, to: Position) -> Result<(), MoveError> {
    let same_row = from.y == to.y;
    let same_col = from.x == to.x;

    if !same_row && !same_col {
        return Err(MoveError::InvalidPattern(PieceKind::Rook));
    }

    let dx = (to.x as isize - from.x as isize).signum();
    let dy = (to.y as isize - from.y as isize).signum();

    let mut x = from.x as isize + dx;
    let mut y = from.y as isize + dy;

    while (x as usize, y as usize) != (to.x, to.y) {
        if state.board.get(Position { x: x as usize, y: y as usize }).is_some() {
            return Err(MoveError::PathBlocked);
        }
        x += dx;
        y += dy;
    }

    if let Some(dest_piece) = state.board.get(to) {
        if dest_piece.owner == state.current_player {
            return Err(MoveError::CannotCaptureOwnPiece);
        }
    }

    Ok(())
}

fn validate_bishop_move(state: &GameState, from: Position, to: Position) -> Result<(), MoveError> {
    let dx = to.x as isize - from.x as isize;
    let dy = to.y as isize - from.y as isize;

    if dx.abs() != dy.abs() {
        return Err(MoveError::InvalidPattern(PieceKind::Bishop));
    }

    let step_x = dx.signum();
    let step_y = dy.signum();

    let mut x = from.x as isize + step_x;
    let mut y = from.y as isize + step_y;

    while (x as usize, y as usize) != (to.x, to.y) {
        if state.board.get(Position { x: x as usize, y: y as usize }).is_some() {
            return Err(MoveError::PathBlocked);
        }
        x += step_x;
        y += step_y;
    }

    if let Some(dest_piece) = state.board.get(to) {
        if dest_piece.owner == state.current_player {
            return Err(MoveError::CannotCaptureOwnPiece);
        }
    }

    Ok(())
}
fn validate_knight_move(state: &GameState, from: Position, to: Position) -> Result<(), MoveError> {
    let dx = (to.x as isize - from.x as isize).abs();
    let dy = (to.y as isize - from.y as isize).abs();

    let valid = (dx == 2 && dy == 1) || (dx == 1 && dy == 2);
    if !valid {
        return Err(MoveError::InvalidPattern(PieceKind::Knight));
    }

    if let Some(dest_piece) = state.board.get(to) {
        if dest_piece.owner == state.current_player {
            return Err(MoveError::CannotCaptureOwnPiece);
        }
    }

    Ok(())
}

fn validate_pawn_move(state: &GameState, from: Position, to: Position) -> Result<(), MoveError> {
    let piece = state.board.get(from).ok_or(MoveError::NoPieceAtSource)?;

    let dx = to.x as isize - from.x as isize;
    let dy = to.y as isize - from.y as isize;

    // A pawn without a direction is a malformed piece (see `Piece::new`): it cannot move.
    let forward = pawn_forward_delta(&piece).ok_or(MoveError::InvalidPattern(PieceKind::Pawn))?;

    if dx == 0 && dy == forward {
        if state.board.get(to).is_some() {
            return Err(MoveError::PawnBlocked);
        }
        return Ok(());
    }

    if dy == forward && dx.abs() == 1 {
        return match state.board.get(to) {
            Some(dest_piece) if dest_piece.owner == piece.owner => Err(MoveError::CannotCaptureOwnPiece),
            Some(_) => Ok(()),
            None => Err(MoveError::PawnDiagonalNeedsCapture),
        };
    }

    Err(MoveError::InvalidPattern(PieceKind::Pawn))
}

/// Row delta of a pawn's forward step, or `None` if the pawn has no direction.
fn pawn_forward_delta(piece: &Piece) -> Option<isize> {
    let dir = piece.pawn_dir?;
    Some(match (piece.owner, dir) {
        (Player::White, PawnDirection::Forward) => 1,
        (Player::White, PawnDirection::Backward) => -1,
        (Player::Black, PawnDirection::Forward) => -1,
        (Player::Black, PawnDirection::Backward) => 1,
    })
}

pub fn check_win_condition(state: &GameState, player: Player) -> Option<Player> {
    winning_line(state, player).map(|_| player)
}

pub fn winning_line(state: &GameState, player: Player) -> Option<[Position; BOARD_SIZE]> {
    all_lines().find(|line| {
        line.iter().all(|cell| cell_belongs_to_player(state, cell.x, cell.y, player))
    })
}

fn all_lines() -> impl Iterator<Item = [Position; BOARD_SIZE]> {
    let rows = (0..BOARD_SIZE).map(|y| std::array::from_fn(|x| Position { x, y }));
    let columns = (0..BOARD_SIZE).map(|x| std::array::from_fn(|y| Position { x, y }));
    let diagonals = [
        std::array::from_fn(|i| Position { x: i, y: i }),
        std::array::from_fn(|i| Position { x: BOARD_SIZE - 1 - i, y: i }),
    ];

    rows.chain(columns).chain(diagonals)
}

fn cell_belongs_to_player(state: &GameState, x: usize, y: usize, player: Player) -> bool {
    state.board.get(Position { x, y })
        .map(|p| p.owner == player).unwrap_or(false)
}

pub fn valid_moves_for(state: &GameState, position: Position) -> Vec<Position> {
    if state.is_over() || !position.is_valid() {
        return vec![];
    }
    let Some(piece) = state.board.get(position) else {
        return vec![];
    };
    if piece.owner != state.current_player {
        return vec![];
    }

    let mut moves = Vec::new();

    for y in 0..BOARD_SIZE {
        for x in 0..BOARD_SIZE {
            let to = Position { x, y };

            if position == to {
                continue;
            }

            if validate_move_piece(state, position, to).is_ok() {
                moves.push(to);
            }
        }
    }

    moves
}

fn update_pawn_direction_at_edge(piece: &mut Piece, position: Position) {
    if piece.kind != PieceKind::Pawn {
        return;
    }
    let Some(forward) = pawn_forward_delta(piece) else {
        return;
    };

    let next_y = position.y as isize + forward;

    if next_y < 0 || next_y >= BOARD_SIZE as isize {
        piece.pawn_dir = piece.pawn_dir.map(PawnDirection::reversed);
    }
}