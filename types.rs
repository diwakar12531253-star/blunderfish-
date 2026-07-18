/// Type definitions combining Reckless and Stockfish architectures

use std::fmt;

/// Score type - represents position evaluation
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score(pub i32);

impl Score {
    pub const DRAW: Score = Score(0);
    pub const MAX_EVAL: Score = Score(32000);
    pub const MIN_EVAL: Score = Score(-32000);
    pub const MATE: Score = Score(32767);
    pub const MATED: Score = Score(-32767);
    pub const TB_WIN_IN_MAX: Score = Score(15000);
    pub const TB_LOSS_IN_MAX: Score = Score(-15000);

    pub fn new(value: i32) -> Self {
        Score(value)
    }

    pub fn is_mate(self) -> bool {
        self.0.abs() > 15000
    }

    pub fn is_tb_win(self) -> bool {
        self.0.abs() > Score::TB_WIN_IN_MAX.0
    }

    pub fn mate_in(moves: u32) -> Self {
        Score(32767 - moves as i32)
    }

    pub fn mated_in(moves: u32) -> Self {
        Score(-32767 + moves as i32)
    }
}

impl fmt::Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<i32> for Score {
    fn from(value: i32) -> Self {
        Score(value)
    }
}

/// Square on the chessboard (0-63)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Square(pub u8);

impl Square {
    pub const A1: Square = Square(0);
    pub const H1: Square = Square(7);
    pub const A8: Square = Square(56);
    pub const H8: Square = Square(63);

    pub fn new(index: u8) -> Option<Self> {
        if index < 64 {
            Some(Square(index))
        } else {
            None
        }
    }

    pub fn from_rank_file(rank: u8, file: u8) -> Self {
        Square(rank * 8 + file)
    }

    pub fn rank(self) -> u8 {
        self.0 >> 3
    }

    pub fn file(self) -> u8 {
        self.0 & 7
    }

    pub fn from_algebraic(s: &str) -> Option<Self> {
        if s.len() != 2 {
            return None;
        }
        let file = (s.as_bytes()[0] - b'a') as u8;
        let rank = (s.as_bytes()[1] - b'1') as u8;
        if file < 8 && rank < 8 {
            Some(Square::from_rank_file(rank, file))
        } else {
            None
        }
    }

    pub fn to_algebraic(self) -> String {
        format!(
            "{}{}",
            (b'a' + self.file()) as char,
            (b'1' + self.rank()) as char
        )
    }

    pub fn shift(self, offset: i32) -> Square {
        Square((self.0 as i32 + offset) as u8)
    }
}

/// Piece type
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PieceType {
    Pawn = 0,
    Knight = 1,
    Bishop = 2,
    Rook = 3,
    Queen = 4,
    King = 5,
    None = 6,
}

impl PieceType {
    pub fn value(self) -> i32 {
        match self {
            PieceType::Pawn => 100,
            PieceType::Knight => 320,
            PieceType::Bishop => 330,
            PieceType::Rook => 500,
            PieceType::Queen => 900,
            PieceType::King => 10000,
            PieceType::None => 0,
        }
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'p' => Some(PieceType::Pawn),
            'n' => Some(PieceType::Knight),
            'b' => Some(PieceType::Bishop),
            'r' => Some(PieceType::Rook),
            'q' => Some(PieceType::Queen),
            'k' => Some(PieceType::King),
            _ => None,
        }
    }

    pub fn to_char(self) -> char {
        match self {
            PieceType::Pawn => 'p',
            PieceType::Knight => 'n',
            PieceType::Bishop => 'b',
            PieceType::Rook => 'r',
            PieceType::Queen => 'q',
            PieceType::King => 'k',
            PieceType::None => '.',
        }
    }
}

/// Color
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    pub fn pawn_direction(self) -> i32 {
        match self {
            Color::White => 8,
            Color::Black => -8,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Move representation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promo: Option<PieceType>,
}

impl Move {
    pub fn new(from: Square, to: Square) -> Self {
        Move {
            from,
            to,
            promo: None,
        }
    }

    pub fn promotion(from: Square, to: Square, piece: PieceType) -> Self {
        Move {
            from,
            to,
            promo: Some(piece),
        }
    }

    pub fn from_uci(s: &str) -> Option<Self> {
        if s.len() < 4 {
            return None;
        }
        let from = Square::from_algebraic(&s[0..2])?;
        let to = Square::from_algebraic(&s[2..4])?;

        let promo = if s.len() > 4 {
            PieceType::from_char(s.chars().nth(4).unwrap())
        } else {
            None
        };

        Some(Move { from, to, promo })
    }

    pub fn to_uci(self) -> String {
        let mut s = format!("{}{}", self.from.to_algebraic(), self.to.to_algebraic());
        if let Some(p) = self.promo {
            s.push(p.to_char());
        }
        s
    }
}

/// Piece (with color)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Piece {
    pub piece_type: PieceType,
    pub color: Color,
}

impl Piece {
    pub fn new(piece_type: PieceType, color: Color) -> Self {
        Piece { piece_type, color }
    }

    pub fn value(self) -> i32 {
        self.piece_type.value()
    }

    pub fn from_char(c: char) -> Option<Self> {
        let pt = PieceType::from_char(c)?;
        let color = if c.is_uppercase() {
            Color::White
        } else {
            Color::Black
        };
        Some(Piece {
            piece_type: pt,
            color,
        })
    }
}

/// Bitboard - 64-bit representation of squares
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitBoard(pub u64);

impl BitBoard {
    pub const EMPTY: BitBoard = BitBoard(0);
    pub const FULL: BitBoard = BitBoard(u64::MAX);

    pub fn new(value: u64) -> Self {
        BitBoard(value)
    }

    pub fn from_square(square: Square) -> Self {
        BitBoard(1u64 << square.0)
    }

    pub fn popcount(self) -> u32 {
        self.0.count_ones()
    }

    pub fn lsb(self) -> Option<Square> {
        if self.0 == 0 {
            None
        } else {
            Some(Square(self.0.trailing_zeros() as u8))
        }
    }

    pub fn has(self, square: Square) -> bool {
        (self.0 & (1u64 << square.0)) != 0
    }

    pub fn set(&mut self, square: Square) {
        self.0 |= 1u64 << square.0;
    }

    pub fn clear(&mut self, square: Square) {
        self.0 &= !(1u64 << square.0);
    }

    pub fn toggle(&mut self, square: Square) {
        self.0 ^= 1u64 << square.0;
    }

    pub fn rank(rank: u8) -> BitBoard {
        BitBoard(0xFFu64 << (rank * 8))
    }

    pub fn file(file: u8) -> BitBoard {
        BitBoard(0x0101010101010101u64 << file)
    }
}

pub const MAX_PLY: usize = 128;
pub const MAX_MOVES: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Lower,
    Upper,
    Exact,
}
