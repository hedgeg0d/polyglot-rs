//! Polyglot hash computation for chess positions.

use crate::types::{BoardPosition, Piece};
use crate::fen::parse_fen;

// Include the polyglot random table
include!("polyglot_random.rs");

/// Compute the Polyglot hash for a chess position.
/// 
/// This implements the official Polyglot specification:
/// - offset_piece = 64 * kind_of_piece + 8 * row + file
/// - Piece encoding: 0=BPawn, 1=WPawn, 2=BKnight, 3=WKnight, etc.
/// - Square encoding: a1=0, b1=1, ..., h8=63
/// - Castling rights: indices 768-771
/// - En passant: indices 772-779 (one per file)
/// - Turn: index 780 (XOR if white to move)
/// 
/// # Arguments
/// * `board` - Any type implementing BoardPosition trait
/// 
/// # Returns
/// * `u64` - The Polyglot hash for the position
pub fn polyglot_hash<B: BoardPosition>(board: &B) -> u64 {
    let mut hash = 0u64;
    
    // Hash all pieces on the board
    for square in 0..64 {
        let piece = board.piece_at(square);
        if piece != Piece::Empty {
            let polyglot_piece_idx = piece.to_polyglot_index();
            let row = square / 8;
            let file = square % 8;
            let random_idx = 64 * polyglot_piece_idx + 8 * (row as usize) + (file as usize);
            hash ^= get_polyglot_random(random_idx);
        }
    }
    
    // Castling rights: indices 768-771
    let castling = board.castling_rights();
    if (castling & 1) != 0 {  // White kingside
        hash ^= get_polyglot_random(768);
    }
    if (castling & 2) != 0 {  // White queenside
        hash ^= get_polyglot_random(769);
    }
    if (castling & 4) != 0 {  // Black kingside
        hash ^= get_polyglot_random(770);
    }
    if (castling & 8) != 0 {  // Black queenside
        hash ^= get_polyglot_random(771);
    }
    
    // En passant: indices 772-779 (one per file, a-h)
    if let Some(ep_file) = board.en_passant_file() {
        hash ^= get_polyglot_random(772 + ep_file as usize);
    }
    
    // Turn: index 780
    // XOR if WHITE is to move
    if board.is_white_to_move() {
        hash ^= get_polyglot_random(780);
    }
    
    hash
}

/// Compute Polyglot hash directly from a FEN string.
/// 
/// This is a convenience function that parses the FEN and computes the hash.
/// 
/// # Arguments
/// * `fen` - FEN string representing the position
/// 
/// # Returns
/// * `Result<u64, String>` - The hash or an error if FEN parsing failed
/// 
/// # Example
/// ```
/// use polyglot_rs::hash::polyglot_hash_from_fen;
/// 
/// let starting_pos = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
/// let hash = polyglot_hash_from_fen(starting_pos).expect("Valid FEN");
/// assert_eq!(hash, 0x463B96181691FC9C); // Known hash for starting position
/// ```
pub fn polyglot_hash_from_fen(fen: &str) -> Result<u64, String> {
    let board = parse_fen(fen)?;
    Ok(polyglot_hash(&board))
}

/// Get a random number from the Polyglot random table.
/// 
/// # Arguments
/// * `idx` - Index into the random table (0-780)
/// 
/// # Returns
/// * `u64` - Random number, or 0 if index is out of bounds
fn get_polyglot_random(idx: usize) -> u64 {
    POLYGLOT_RANDOM.get(idx).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polyglot_hash_starting_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let hash = polyglot_hash_from_fen(fen).expect("Should parse starting position");
        
        // This is the known correct hash for the starting position
        assert_eq!(hash, 0x463B96181691FC9C);
    }

    #[test]
    fn test_polyglot_hash_consistency() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let hash1 = polyglot_hash_from_fen(fen).expect("Should parse FEN");
        let hash2 = polyglot_hash_from_fen(fen).expect("Should parse FEN");
        
        assert_eq!(hash1, hash2, "Same position should produce same hash");
    }

    #[test]
    fn test_polyglot_random_table_loaded() {
        // Verify the table has 781 entries
        assert_eq!(POLYGLOT_RANDOM.len(), 781, "Polyglot random table should have 781 entries");
        
        // Verify some entries are non-zero
        assert_ne!(POLYGLOT_RANDOM[0], 0, "First entry should be non-zero");
        assert_ne!(POLYGLOT_RANDOM[780], 0, "Last entry should be non-zero");
    }

    #[test]
    fn test_different_positions_different_hashes() {
        let starting_pos = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let after_e4 = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        
        let hash1 = polyglot_hash_from_fen(starting_pos).expect("Should parse starting position");
        let hash2 = polyglot_hash_from_fen(after_e4).expect("Should parse position after e4");
        
        assert_ne!(hash1, hash2, "Different positions should have different hashes");
    }
}
