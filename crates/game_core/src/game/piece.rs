use crate::game::player::Player;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Rook,
    Knight,
    Bishop,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Piece {
    pub owner: Player,
    pub kind: PieceKind,
    pub pawn_dir: Option<PawnDirection>,
}
impl Piece {
    /// Creates a piece as it is when it leaves the reserve:
    /// a pawn starts moving `Forward`, any other piece has no direction.
    pub fn new(owner: Player, kind: PieceKind) -> Self {
        let pawn_dir = (kind == PieceKind::Pawn).then_some(PawnDirection::Forward);
        Self { owner, kind, pawn_dir }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum PawnDirection {
    Forward,
    Backward,
}
impl PawnDirection {
    pub fn reversed(self) -> Self {
        match self {
            PawnDirection::Forward => PawnDirection::Backward,
            PawnDirection::Backward => PawnDirection::Forward,
        }
    }
}