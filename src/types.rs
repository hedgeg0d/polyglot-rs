//! Core types and traits for the Polyglot library.

use std::fmt;

/// Represents a chess piece in the Polyglot format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    WPawn,
    WKnight,
    WBishop,
    WRook,
    WQueen,
    WKing,
    BPawn,
    BKnight,
    BBishop,
    BRook,
    BQueen,
    BKing,
    Empty,
}

impl Piece {
    /// Create a piece from a FEN character.
    pub fn from_char(c: char) -> Self {
        match c {
            'P' => Piece::WPawn,
            'N' => Piece::WKnight,
            'B' => Piece::WBishop,
            'R' => Piece::WRook,
            'Q' => Piece::WQueen,
            'K' => Piece::WKing,
            'p' => Piece::BPawn,
            'n' => Piece::BKnight,
            'b' => Piece::BBishop,
            'r' => Piece::BRook,
            'q' => Piece::BQueen,
            'k' => Piece::BKing,
            _ => Piece::Empty,
        }
    }

    /// Convert piece to FEN character.
    pub fn to_char(&self) -> char {
        match self {
            Piece::WPawn => 'P',
            Piece::WKnight => 'N',
            Piece::WBishop => 'B',
            Piece::WRook => 'R',
            Piece::WQueen => 'Q',
            Piece::WKing => 'K',
            Piece::BPawn => 'p',
            Piece::BKnight => 'n',
            Piece::BBishop => 'b',
            Piece::BRook => 'r',
            Piece::BQueen => 'q',
            Piece::BKing => 'k',
            Piece::Empty => '.',
        }
    }

    /// Check if piece is white.
    pub fn is_white(&self) -> bool {
        matches!(self, Piece::WPawn | Piece::WKnight | Piece::WBishop | Piece::WRook | Piece::WQueen | Piece::WKing)
    }

    /// Convert piece to Polyglot piece index.
    pub fn to_polyglot_index(&self) -> usize {
        // Polyglot encoding:
        // 0=BPawn, 1=WPawn, 2=BKnight, 3=WKnight, 4=BBishop, 5=WBishop,
        // 6=BRook, 7=WRook, 8=BQueen, 9=WQueen, 10=BKing, 11=WKing
        match self {
            Piece::WPawn => 1,
            Piece::WKnight => 3,
            Piece::WBishop => 5,
            Piece::WRook => 7,
            Piece::WQueen => 9,
            Piece::WKing => 11,
            Piece::BPawn => 0,
            Piece::BKnight => 2,
            Piece::BBishop => 4,
            Piece::BRook => 6,
            Piece::BQueen => 8,
            Piece::BKing => 10,
            Piece::Empty => unreachable!("Empty piece has no Polyglot index"),
        }
    }
}

/// A chess move in algebraic notation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolyglotMove {
    /// Source square (0-63, a1=0, h8=63)
    pub from: u8,
    /// Target square (0-63, a1=0, h8=63)
    pub to: u8,
    /// Promotion piece (if any)
    pub promotion: Option<Piece>,
}

impl PolyglotMove {
    /// Create a new move.
    pub fn new(from: u8, to: u8, promotion: Option<Piece>) -> Self {
        Self { from, to, promotion }
    }

    /// Convert move to algebraic notation (e.g., "e2e4", "e7e8q").
    pub fn to_algebraic(&self) -> String {
        let files = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
        let from_file = files[(self.from % 8) as usize];
        let from_rank = (self.from / 8) + 1;
        let to_file = files[(self.to % 8) as usize];
        let to_rank = (self.to / 8) + 1;
        
        let mut result = format!("{}{}{}{}", from_file, from_rank, to_file, to_rank);
        
        if let Some(piece) = self.promotion {
            let promo_char = match piece {
                Piece::WQueen | Piece::BQueen => 'q',
                Piece::WRook | Piece::BRook => 'r',
                Piece::WBishop | Piece::BBishop => 'b',
                Piece::WKnight | Piece::BKnight => 'n',
                _ => '?',
            };
            result.push(promo_char);
        }
        
        result
    }
}

impl fmt::Display for PolyglotMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_algebraic())
    }
}

/// An entry from a Polyglot opening book.
#[derive(Debug, Clone, PartialEq)]
pub struct PolyglotEntry {
    /// The chess move
    pub chess_move: PolyglotMove,
    /// Move in algebraic notation
    pub move_string: String,
    /// Weight/frequency of this move in the book
    pub weight: u16,
    /// The position hash this move is for
    pub position_hash: u64,
}

impl PolyglotEntry {
    /// Create a new Polyglot entry.
    pub fn new(chess_move: PolyglotMove, weight: u16, position_hash: u64) -> Self {
        let move_string = chess_move.to_algebraic();
        Self {
            chess_move,
            move_string,
            weight,
            position_hash,
        }
    }
}

/// Represents a chess board position for Polyglot hashing.
/// 
/// This trait allows different chess engine implementations to provide
/// their board representation for Polyglot book lookups.
pub trait BoardPosition {
    /// Get the piece at a given square (0-63, a1=0, h8=63).
    fn piece_at(&self, square: u8) -> Piece;
    
    /// Check if it's white's turn to move.
    fn is_white_to_move(&self) -> bool;
    
    /// Get castling rights as a bitmask:
    /// - Bit 0: White kingside
    /// - Bit 1: White queenside  
    /// - Bit 2: Black kingside
    /// - Bit 3: Black queenside
    fn castling_rights(&self) -> u8;
    
    /// Get en passant target file (0-7 for a-h), or None if no en passant.
    fn en_passant_file(&self) -> Option<u8>;
}

/// A simple board representation that can be created from FEN.
#[derive(Debug, Clone)]
pub struct SimpleBoard {
    /// Pieces on each square (0-63)
    pub squares: [Piece; 64],
    /// White to move
    pub white_to_move: bool,
    /// Castling rights bitmask
    pub castling: u8,
    /// En passant target file
    pub en_passant: Option<u8>,
}

impl SimpleBoard {
    /// Create a new empty board.
    pub fn new() -> Self {
        Self {
            squares: [Piece::Empty; 64],
            white_to_move: true,
            castling: 0,
            en_passant: None,
        }
    }
}

impl Default for SimpleBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl BoardPosition for SimpleBoard {
    fn piece_at(&self, square: u8) -> Piece {
        if square < 64 {
            self.squares[square as usize]
        } else {
            Piece::Empty
        }
    }
    
    fn is_white_to_move(&self) -> bool {
        self.white_to_move
    }
    
    fn castling_rights(&self) -> u8 {
        self.castling
    }
    
    fn en_passant_file(&self) -> Option<u8> {
        self.en_passant
    }
}
