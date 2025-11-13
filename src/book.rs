//! Polyglot opening book loading and querying functionality.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use crate::types::{PolyglotEntry, PolyglotMove, Piece, BoardPosition};
use crate::hash::{polyglot_hash, polyglot_hash_from_fen};
use crate::fen::parse_fen;

/// Internal representation of a Polyglot book entry as stored in the file.
#[derive(Clone, Copy, Debug)]
struct RawPolyglotEntry {
    key: u64,
    move_data: u16,
    weight: u16,
}

/// A Polyglot opening book that can be queried for moves.
/// 
/// The book is loaded from a .bin file and provides methods to query
/// moves for positions using either FEN strings or custom board implementations.
pub struct PolyglotBook {
    entries: Vec<RawPolyglotEntry>,
}

impl PolyglotBook {
    /// Load a Polyglot book from a file.
    /// 
    /// # Arguments
    /// * `path` - Path to the .bin book file
    /// 
    /// # Returns
    /// * `Result<PolyglotBook, io::Error>` - The loaded book or an I/O error
    /// 
    /// # Example
    /// ```no_run
    /// use polyglot_rs::PolyglotBook;
    /// 
    /// let book = PolyglotBook::load("Perfect2023.bin").expect("Failed to load book");
    /// println!("Loaded book with {} entries", book.entry_count());
    /// ```
    pub fn load(path: &str) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let file_size = file.seek(SeekFrom::End(0))?;
        file.seek(SeekFrom::Start(0))?;

        let num_entries = (file_size / 16) as usize;
        let mut entries = Vec::with_capacity(num_entries);
        let mut buffer = vec![0u8; 16];

        for _ in 0..num_entries {
            file.read_exact(&mut buffer)?;
            let entry = RawPolyglotEntry {
                key: u64::from_be_bytes([
                    buffer[0], buffer[1], buffer[2], buffer[3],
                    buffer[4], buffer[5], buffer[6], buffer[7],
                ]),
                move_data: u16::from_be_bytes([buffer[8], buffer[9]]),
                weight: u16::from_be_bytes([buffer[10], buffer[11]]),
            };
            entries.push(entry);
        }

        // Sort entries by key for binary search
        entries.sort_by_key(|e| e.key);
        Ok(PolyglotBook { entries })
    }

    /// Get the number of entries in the book.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Get the first position hash in the book (for debugging).
    pub fn first_key(&self) -> Option<u64> {
        self.entries.first().map(|e| e.key)
    }

    /// Get the last position hash in the book (for debugging).
    pub fn last_key(&self) -> Option<u64> {
        self.entries.last().map(|e| e.key)
    }

    /// Get the best move for a position from a FEN string.
    /// 
    /// # Arguments
    /// * `fen` - FEN string representing the position
    /// 
    /// # Returns
    /// * `Option<PolyglotEntry>` - The best move entry, or None if position not in book
    /// 
    /// # Example
    /// ```no_run
    /// use polyglot_rs::PolyglotBook;
    /// 
    /// let book = PolyglotBook::load("book.bin").expect("Failed to load book");
    /// let starting_pos = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    /// 
    /// if let Some(entry) = book.get_best_move_from_fen(starting_pos) {
    ///     println!("Best move: {} (weight: {})", entry.move_string, entry.weight);
    /// }
    /// ```
    pub fn get_best_move_from_fen(&self, fen: &str) -> Option<PolyglotEntry> {
        let board = parse_fen(fen).ok()?;
        self.get_best_move(&board)
    }

    /// Get the best move for a position using a custom board implementation.
    /// 
    /// # Arguments
    /// * `board` - Any type implementing the BoardPosition trait
    /// 
    /// # Returns
    /// * `Option<PolyglotEntry>` - The best move entry, or None if position not in book
    pub fn get_best_move<B: BoardPosition>(&self, board: &B) -> Option<PolyglotEntry> {
        let hash = polyglot_hash(board);
        self.get_best_move_for_hash(hash, board)
    }

    /// Get all moves for a position from a FEN string.
    /// 
    /// # Arguments
    /// * `fen` - FEN string representing the position
    /// 
    /// # Returns
    /// * `Vec<PolyglotEntry>` - All moves for the position, sorted by weight (descending)
    pub fn get_all_moves_from_fen(&self, fen: &str) -> Vec<PolyglotEntry> {
        let board = match parse_fen(fen) {
            Ok(b) => b,
            Err(_) => return Vec::new(),
        };
        self.get_all_moves(&board)
    }

    /// Get all moves for a position using a custom board implementation.
    /// 
    /// # Arguments
    /// * `board` - Any type implementing the BoardPosition trait
    /// 
    /// # Returns
    /// * `Vec<PolyglotEntry>` - All moves for the position, sorted by weight (descending)
    pub fn get_all_moves<B: BoardPosition>(&self, board: &B) -> Vec<PolyglotEntry> {
        let hash = polyglot_hash(board);
        self.get_all_moves_for_hash(hash, board)
    }

    /// Internal method to get the best move for a given hash.
    fn get_best_move_for_hash<B: BoardPosition>(&self, hash: u64, board: &B) -> Option<PolyglotEntry> {
        let idx = self.entries.binary_search_by_key(&hash, |e| e.key).ok()?;
        
        let mut best_entry = self.entries[idx];
        let mut best_weight = best_entry.weight;
        
        // Search backwards for entries with the same hash
        let mut i = idx;
        while i > 0 && self.entries[i - 1].key == hash {
            i -= 1;
            if self.entries[i].weight > best_weight {
                best_weight = self.entries[i].weight;
                best_entry = self.entries[i];
            }
        }
        
        // Search forwards for entries with the same hash
        let mut i = idx + 1;
        while i < self.entries.len() && self.entries[i].key == hash {
            if self.entries[i].weight > best_weight {
                best_weight = self.entries[i].weight;
                best_entry = self.entries[i];
            }
            i += 1;
        }
        
        // Convert the raw entry to a PolyglotEntry
        let chess_move = polyglot_move_to_move(best_entry.move_data, board)?;
        Some(PolyglotEntry::new(chess_move, best_entry.weight, hash))
    }

    /// Internal method to get all moves for a given hash.
    fn get_all_moves_for_hash<B: BoardPosition>(&self, hash: u64, board: &B) -> Vec<PolyglotEntry> {
        let idx = match self.entries.binary_search_by_key(&hash, |e| e.key) {
            Ok(i) => i,
            Err(_) => return Vec::new(),
        };
        
        let mut moves = Vec::new();
        
        // Find the start of entries with this hash
        let mut start = idx;
        while start > 0 && self.entries[start - 1].key == hash {
            start -= 1;
        }
        
        // Collect all entries with this hash
        let mut i = start;
        while i < self.entries.len() && self.entries[i].key == hash {
            if let Some(chess_move) = polyglot_move_to_move(self.entries[i].move_data, board) {
                moves.push(PolyglotEntry::new(chess_move, self.entries[i].weight, hash));
            }
            i += 1;
        }
        
        // Sort by weight (descending)
        moves.sort_by(|a, b| b.weight.cmp(&a.weight));
        moves
    }

    /// Check if a position (by FEN) exists in the book.
    /// 
    /// # Arguments
    /// * `fen` - FEN string representing the position
    /// 
    /// # Returns
    /// * `bool` - True if the position has moves in the book
    pub fn has_position_fen(&self, fen: &str) -> bool {
        if let Ok(hash) = polyglot_hash_from_fen(fen) {
            self.entries.binary_search_by_key(&hash, |e| e.key).is_ok()
        } else {
            false
        }
    }

    /// Check if a position exists in the book.
    /// 
    /// # Arguments
    /// * `board` - Any type implementing the BoardPosition trait
    /// 
    /// # Returns
    /// * `bool` - True if the position has moves in the book
    pub fn has_position<B: BoardPosition>(&self, board: &B) -> bool {
        let hash = polyglot_hash(board);
        self.entries.binary_search_by_key(&hash, |e| e.key).is_ok()
    }
}

/// Convert a Polyglot move encoding to a PolyglotMove.
/// 
/// The Polyglot move format:
/// - Bits 0-5: destination square
/// - Bits 6-11: source square  
/// - Bits 12-15: promotion piece (0=none, 1=knight, 2=bishop, 3=rook, 4=queen)
fn polyglot_move_to_move<B: BoardPosition>(move_data: u16, board: &B) -> Option<PolyglotMove> {
    let from = ((move_data >> 6) & 0x3F) as u8;
    let to = (move_data & 0x3F) as u8;
    let promotion_idx = ((move_data >> 12) & 0x0F) as u8;
    
    let promotion = if promotion_idx > 0 {
        let is_white = board.is_white_to_move();
        Some(match promotion_idx {
            1 => if is_white { Piece::WKnight } else { Piece::BKnight },
            2 => if is_white { Piece::WBishop } else { Piece::BBishop },
            3 => if is_white { Piece::WRook } else { Piece::BRook },
            4 => if is_white { Piece::WQueen } else { Piece::BQueen },
            _ => return None,
        })
    } else {
        None
    };
    
    Some(PolyglotMove::new(from, to, promotion))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polyglot_move_conversion() {
        // Test a simple move: e2e4 (from=12, to=28)
        let move_data = (12 << 6) | 28; // e2 to e4
        let board = parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        
        let chess_move = polyglot_move_to_move(move_data, &board).expect("Should convert move");
        assert_eq!(chess_move.from, 12);
        assert_eq!(chess_move.to, 28);
        assert_eq!(chess_move.promotion, None);
        assert_eq!(chess_move.to_algebraic(), "e2e4");
    }

    #[test]
    fn test_polyglot_move_with_promotion() {
        // Test a promotion move: a7a8q (from=48, to=56, promotion=4)
        let move_data = (48 << 6) | 56 | (4 << 12); // a7 to a8 with queen promotion
        let board = parse_fen("8/P7/8/8/8/8/8/8 w - - 0 1").unwrap();
        
        let chess_move = polyglot_move_to_move(move_data, &board).expect("Should convert promotion move");
        assert_eq!(chess_move.from, 48);
        assert_eq!(chess_move.to, 56);
        assert_eq!(chess_move.promotion, Some(Piece::WQueen));
        assert_eq!(chess_move.to_algebraic(), "a7a8q");
    }

    #[test]
    fn test_empty_book() {
        let book = PolyglotBook { entries: Vec::new() };
        assert_eq!(book.entry_count(), 0);
        assert_eq!(book.first_key(), None);
        assert_eq!(book.last_key(), None);
        
        let starting_pos = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        assert_eq!(book.get_best_move_from_fen(starting_pos), None);
        assert!(!book.has_position_fen(starting_pos));
    }
}
