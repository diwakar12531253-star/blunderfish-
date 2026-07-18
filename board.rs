/// Board representation combining Reckless bitboard approach with Stockfish architecture

use crate::types::*;
use std::fmt;

/// Board state combining both engines' approaches
#[derive(Debug, Clone)]
pub struct Board {
    /// Bitboards for each piece type and color
    pub pieces: [[BitBoard; 6]; 2],
    pub occupancies: [BitBoard; 3], // White, Black, All
    
    /// Current side to move
    pub side_to_move: Color,
    
    /// Board state history
    pub state: BoardState,
    
    /// Move counter
    pub fullmove_number: u32,
    
    /// Threats and attack info (from Stockfish)
    pub threats: BitBoard,
}

#[derive(Debug, Clone)]
pub struct BoardState {
    pub halfmove_clock: u32,
    pub en_passant: Option<Square>,
    pub castling: CastlingRights,
    pub material: i32,
    pub hash: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CastlingRights {
    pub white_ks: bool,
    pub white_qs: bool,
    pub black_ks: bool,
    pub black_qs: bool,
}

impl Default for Board {
    fn default() -> Self {
        Board::from_fen(crate::board::DEFAULT_FEN).unwrap()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "\n  a b c d e f g h")?;
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let square = Square::from_rank_file(rank, file);
                let piece = self.piece_on(square);
                let ch = match piece.piece_type {
                    PieceType::Pawn => 'p',
                    PieceType::Knight => 'n',
                    PieceType::Bishop => 'b',
                    PieceType::Rook => 'r',
                    PieceType::Queen => 'q',
                    PieceType::King => 'k',
                    PieceType::None => '.',
                };
                let ch = if piece.color == Color::White {
                    ch.to_ascii_uppercase()
                } else {
                    ch
                };
                write!(f, "{} ", ch)?;
            }
            writeln!(f, "{}", rank + 1)?;
        }
        writeln!(f, "  a b c d e f g h\n")?;
        Ok(())
    }
}

pub const DEFAULT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

impl Board {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let mut board = Board {
            pieces: [[BitBoard::EMPTY; 6]; 2],
            occupancies: [BitBoard::EMPTY; 3],
            side_to_move: Color::White,
            state: BoardState {
                halfmove_clock: 0,
                en_passant: None,
                castling: CastlingRights {
                    white_ks: true,
                    white_qs: true,
                    black_ks: true,
                    black_qs: true,
                },
                material: 0,
                hash: 0,
            },
            fullmove_number: 1,
            threats: BitBoard::EMPTY,
        };

        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err("Invalid FEN".to_string());
        }

        // Parse piece placement
        let rows: Vec<&str> = parts[0].split('/').collect();
        for (rank_idx, row) in rows.iter().enumerate() {
            let rank = 7 - rank_idx;
            let mut file = 0;

            for ch in row.chars() {
                if let Some(empty_count) = ch.to_digit(10) {
                    file += empty_count as u8;
                } else {
                    if let Some(piece) = Piece::from_char(ch) {
                        let square = Square::from_rank_file(rank as u8, file);
                        board.add_piece(piece, square);
                        board.state.material += piece.value();
                    }
                    file += 1;
                }
            }
        }

        // Parse side to move
        board.side_to_move = if parts[1] == "w" {
            Color::White
        } else {
            Color::Black
        };

        // Parse castling rights
        board.state.castling = CastlingRights {
            white_ks: parts[2].contains('K'),
            white_qs: parts[2].contains('Q'),
            black_ks: parts[2].contains('k'),
            black_qs: parts[2].contains('q'),
        };

        // Parse en passant
        if parts[3] != "-" {
            board.state.en_passant = Square::from_algebraic(parts[3]);
        }

        // Parse halfmove clock
        board.state.halfmove_clock = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);

        // Parse fullmove number
        board.fullmove_number = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);

        // Update occupancies
        board.update_occupancies();

        Ok(board)
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        // Piece placement
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                let square = Square::from_rank_file(rank, file);
                let piece = self.piece_on(square);

                if piece.piece_type == PieceType::None {
                    empty += 1;
                } else {
                    if empty > 0 {
                        fen.push_str(&empty.to_string());
                        empty = 0;
                    }
                    let ch = piece.piece_type.to_char();
                    let ch = if piece.color == Color::White {
                        ch.to_ascii_uppercase()
                    } else {
                        ch
                    };
                    fen.push(ch);
                }
            }
            if empty > 0 {
                fen.push_str(&empty.to_string());
            }
            if rank > 0 {
                fen.push('/');
            }
        }

        fen.push(' ');
        fen.push(if self.side_to_move == Color::White {
            'w'
        } else {
            'b'
        });

        fen.push(' ');
        let mut castling = String::new();
        if self.state.castling.white_ks {
            castling.push('K');
        }
        if self.state.castling.white_qs {
            castling.push('Q');
        }
        if self.state.castling.black_ks {
            castling.push('k');
        }
        if self.state.castling.black_qs {
            castling.push('q');
        }
        fen.push_str(&castling);
        if castling.is_empty() {
            fen.push('-');
        }

        fen.push(' ');
        if let Some(ep) = self.state.en_passant {
            fen.push_str(&ep.to_algebraic());
        } else {
            fen.push('-');
        }

        fen.push(' ');
        fen.push_str(&self.state.halfmove_clock.to_string());

        fen.push(' ');
        fen.push_str(&self.fullmove_number.to_string());

        fen
    }

    pub fn piece_on(&self, square: Square) -> Piece {
        for color in [Color::White, Color::Black] {
            for piece_type in [
                PieceType::Pawn,
                PieceType::Knight,
                PieceType::Bishop,
                PieceType::Rook,
                PieceType::Queen,
                PieceType::King,
            ] {
                let bb = self.pieces[color.index()][piece_type as usize];
                if bb.has(square) {
                    return Piece::new(piece_type, color);
                }
            }
        }
        Piece::new(PieceType::None, Color::White)
    }

    pub fn add_piece(&mut self, piece: Piece, square: Square) {
        self.pieces[piece.color.index()][piece.piece_type as usize].set(square);
        self.occupancies[piece.color.index()].set(square);
    }

    pub fn remove_piece(&mut self, piece: Piece, square: Square) {
        self.pieces[piece.color.index()][piece.piece_type as usize].clear(square);
        self.occupancies[piece.color.index()].clear(square);
    }

    pub fn update_occupancies(&mut self) {
        self.occupancies[0] = BitBoard::EMPTY;
        self.occupancies[1] = BitBoard::EMPTY;

        for piece_type in 0..6 {
            self.occupancies[0].0 |= self.pieces[0][piece_type].0;
            self.occupancies[1].0 |= self.pieces[1][piece_type].0;
        }

        self.occupancies[2] = BitBoard::new(self.occupancies[0].0 | self.occupancies[1].0);
    }

    pub fn is_in_check(&self) -> bool {
        let king_square = self.king_square(self.side_to_move);
        self.is_attacked_by(king_square, self.side_to_move.opposite())
    }

    pub fn is_attacked_by(&self, square: Square, by_color: Color) -> bool {
        // Pawn attacks
        if self.is_attacked_by_pawn(square, by_color) {
            return true;
        }
        // Knight attacks
        if self.is_attacked_by_knight(square, by_color) {
            return true;
        }
        // Bishop/Queen attacks
        if self.is_attacked_by_bishop(square, by_color) {
            return true;
        }
        // Rook/Queen attacks
        if self.is_attacked_by_rook(square, by_color) {
            return true;
        }
        // King attacks
        if self.is_attacked_by_king(square, by_color) {
            return true;
        }

        false
    }

    fn is_attacked_by_pawn(&self, square: Square, by_color: Color) -> bool {
        let pawns = self.pieces[by_color.index()][0]; // Pawns
        let direction = if by_color == Color::White { -8 } else { 8 };

        for offset in [-1, 1] {
            let pawn_square = Square((square.0 as i32 + direction + offset) as u8);
            if pawns.has(pawn_square) {
                return true;
            }
        }
        false
    }

    fn is_attacked_by_knight(&self, square: Square, by_color: Color) -> bool {
        let knights = self.pieces[by_color.index()][1]; // Knights
        let knight_moves = [
            -17, -15, -10, -6, 6, 10, 15, 17,
        ];

        for offset in &knight_moves {
            let knight_square = Square((square.0 as i32 + offset) as u8);
            if knights.has(knight_square) {
                return true;
            }
        }
        false
    }

    fn is_attacked_by_bishop(&self, square: Square, by_color: Color) -> bool {
        let bishops = self.pieces[by_color.index()][2]; // Bishops
        let queens = self.pieces[by_color.index()][4]; // Queens
        let attackers = BitBoard::new(bishops.0 | queens.0);

        for offset in &[-9, -7, 7, 9] {
            if self.is_attacked_on_ray(square, *offset, attackers) {
                return true;
            }
        }
        false
    }

    fn is_attacked_by_rook(&self, square: Square, by_color: Color) -> bool {
        let rooks = self.pieces[by_color.index()][3]; // Rooks
        let queens = self.pieces[by_color.index()][4]; // Queens
        let attackers = BitBoard::new(rooks.0 | queens.0);

        for offset in &[-8, -1, 1, 8] {
            if self.is_attacked_on_ray(square, *offset, attackers) {
                return true;
            }
        }
        false
    }

    fn is_attacked_by_king(&self, square: Square, by_color: Color) -> bool {
        let king = self.pieces[by_color.index()][5]; // King
        let king_moves = [-9, -8, -7, -1, 1, 7, 8, 9];

        for offset in &king_moves {
            let king_square = Square((square.0 as i32 + offset) as u8);
            if king.has(king_square) {
                return true;
            }
        }
        false
    }

    fn is_attacked_on_ray(&self, square: Square, direction: i32, attackers: BitBoard) -> bool {
        let mut current = (square.0 as i32 + direction) as u8;

        while current < 64 {
            if self.occupancies[2].has(Square(current)) {
                if attackers.has(Square(current)) {
                    return true;
                }
                return false;
            }
            current = (current as i32 + direction) as u8;
        }
        false
    }

    pub fn king_square(&self, color: Color) -> Square {
        let king_bb = self.pieces[color.index()][5];
        king_bb.lsb().unwrap_or(Square::A1)
    }

    pub fn make_move(&mut self, mv: Move) -> bool {
        let piece = self.piece_on(mv.from);
        if piece.piece_type == PieceType::None {
            return false;
        }

        // Capture
        let captured = self.piece_on(mv.to);
        if captured.piece_type != PieceType::None {
            self.remove_piece(captured, mv.to);
            self.state.material -= captured.value();
            self.state.halfmove_clock = 0;
        } else {
            self.state.halfmove_clock += 1;
        }

        // Remove piece from origin
        self.remove_piece(piece, mv.from);

        // Handle promotion
        let piece_to_place = if let Some(promo) = mv.promo {
            Piece::new(promo, piece.color)
        } else {
            piece
        };

        // Add piece to destination
        self.add_piece(piece_to_place, mv.to);

        // Pawn move resets halfmove clock
        if piece.piece_type == PieceType::Pawn {
            self.state.halfmove_clock = 0;
        }

        // Update occupancies
        self.update_occupancies();

        // Switch sides
        self.side_to_move = self.side_to_move.opposite();
        if self.side_to_move == Color::White {
            self.fullmove_number += 1;
        }

        !self.is_in_check()
    }

    pub fn generate_legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        let us = self.side_to_move;

        // Generate pawn moves
        let pawns = self.pieces[us.index()][0];
        let rank_shift = if us == Color::White { 8 } else { -8 };

        for pawn in (0..64).filter(|&s| pawns.has(Square(s as u8))) {
            let pawn_sq = Square(pawn as u8);
            let dest = (pawn as i32 + rank_shift) as u8;
            if dest < 64 && !self.occupancies[2].has(Square(dest)) {
                if Square(dest).rank() == if us == Color::White { 7 } else { 0 } {
                    // Promotion
                    for p in [
                        PieceType::Queen,
                        PieceType::Rook,
                        PieceType::Bishop,
                        PieceType::Knight,
                    ] {
                        moves.push(Move::promotion(pawn_sq, Square(dest), p));
                    }
                } else {
                    moves.push(Move::new(pawn_sq, Square(dest)));
                }
            }
        }

        // Generate sliding piece moves
        for piece_type in [PieceType::Bishop, PieceType::Rook, PieceType::Queen] {
            let pieces = self.pieces[us.index()][piece_type as usize];
            for piece_sq in (0..64).filter(|&s| pieces.has(Square(s as u8))) {
                let from = Square(piece_sq as u8);
                let directions = match piece_type {
                    PieceType::Bishop => vec![-9, -7, 7, 9],
                    PieceType::Rook => vec![-8, -1, 1, 8],
                    PieceType::Queen => vec![-9, -8, -7, -1, 1, 7, 8, 9],
                    _ => continue,
                };

                for dir in directions {
                    let mut current = (from.0 as i32 + dir) as u8;
                    while current < 64 {
                        let to = Square(current);
                        if self.occupancies[us.index()].has(to) {
                            break;
                        }
                        moves.push(Move::new(from, to));
                        if self.occupancies[us.opposite().index()].has(to) {
                            break;
                        }
                        current = (current as i32 + dir) as u8;
                    }
                }
            }
        }

        // Generate king/knight moves
        for piece_type in [PieceType::King, PieceType::Knight] {
            let pieces = self.pieces[us.index()][piece_type as usize];
            for piece_sq in (0..64).filter(|&s| pieces.has(Square(s as u8))) {
                let from = Square(piece_sq as u8);
                let deltas = if piece_type == PieceType::King {
                    vec![-9, -8, -7, -1, 1, 7, 8, 9]
                } else {
                    vec![-17, -15, -10, -6, 6, 10, 15, 17]
                };

                for delta in deltas {
                    let to_idx = from.0 as i32 + delta;
                    if to_idx >= 0 && to_idx < 64 {
                        let to = Square(to_idx as u8);
                        if !self.occupancies[us.index()].has(to) {
                            moves.push(Move::new(from, to));
                        }
                    }
                }
            }
        }

        moves
    }
}

pub mod parser;
