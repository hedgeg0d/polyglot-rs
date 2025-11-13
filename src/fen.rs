//! FEN (Forsyth-Edwards Notation) parsing utilities.

use crate::types::{Piece, SimpleBoard};

/// Parse a FEN string into a SimpleBoard.
/// 
/// # Arguments
/// * `fen` - A FEN string representing a chess position
/// 
/// # Returns
/// * `Ok(SimpleBoard)` - Successfully parsed board
/// * `Err(String)` - Error message if parsing failed
/// 
/// # Example
/// ```
/// use polyglot_rs::fen::parse_fen;
/// 
/// let starting_pos = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
/// let board = parse_fen(starting_pos).expect("Valid FEN");
/// ```
pub fn parse_fen(fen: &str) -> Result<SimpleBoard, String> {
    let parts: Vec<&str> = fen.split_whitespace().collect();
    if parts.len() < 4 {
        return Err("FEN string must have at least 4 parts".to_string());
    }

    let mut board = SimpleBoard::new();

    // Parse piece placement
    let mut rank = 7i8;
    let mut file = 0u8;
    
    for c in parts[0].chars() {
        if c == '/' {
            rank -= 1;
            file = 0;
            if rank < 0 {
                return Err("Too many ranks in FEN".to_string());
            }
        } else if c.is_ascii_digit() {
            let empty_squares = c.to_digit(10).unwrap() as u8;
            file += empty_squares;
            if file > 8 {
                return Err("Too many files in FEN rank".to_string());
            }
        } else {
            if file >= 8 {
                return Err("Too many pieces in FEN rank".to_string());
            }
            let square = (rank as u8) * 8 + file;
            board.squares[square as usize] = Piece::from_char(c);
            file += 1;
        }
    }

    // Parse active color
    board.white_to_move = match parts[1] {
        "w" => true,
        "b" => false,
        _ => return Err("Invalid active color in FEN".to_string()),
    };

    // Parse castling rights
    board.castling = 0;
    if parts[2] != "-" {
        for c in parts[2].chars() {
            match c {
                'K' => board.castling |= 1,  // White kingside
                'Q' => board.castling |= 2,  // White queenside
                'k' => board.castling |= 4,  // Black kingside
                'q' => board.castling |= 8,  // Black queenside
                _ => return Err(format!("Invalid castling character: {}", c)),
            }
        }
    }

    // Parse en passant
    board.en_passant = if parts[3] == "-" {
        None
    } else {
        let ep_square = parts[3];
        if ep_square.len() != 2 {
            return Err("Invalid en passant square".to_string());
        }
        let file_char = ep_square.chars().next().unwrap();
        if file_char < 'a' || file_char > 'h' {
            return Err("Invalid en passant file".to_string());
        }
        Some((file_char as u8) - b'a')
    };

    Ok(board)
}

/// Convert a SimpleBoard back to FEN notation.
/// 
/// # Arguments
/// * `board` - The board to convert
/// * `halfmove` - Halfmove clock (optional, defaults to 0)
/// * `fullmove` - Fullmove number (optional, defaults to 1)
/// 
/// # Returns
/// * FEN string representation of the board
pub fn board_to_fen(board: &SimpleBoard, halfmove: u8, fullmove: u16) -> String {
    let mut fen = String::new();

    // Piece placement
    for rank in (0..8).rev() {
        let mut empty_count = 0;
        for file in 0..8 {
            let square = rank * 8 + file;
            let piece = board.squares[square as usize];
            if piece == Piece::Empty {
                empty_count += 1;
            } else {
                if empty_count > 0 {
                    fen.push_str(&empty_count.to_string());
                    empty_count = 0;
                }
                fen.push(piece.to_char());
            }
        }
        if empty_count > 0 {
            fen.push_str(&empty_count.to_string());
        }
        if rank > 0 {
            fen.push('/');
        }
    }

    // Active color
    fen.push(' ');
    fen.push(if board.white_to_move { 'w' } else { 'b' });

    // Castling rights
    fen.push(' ');
    let mut castling = String::new();
    if board.castling & 1 != 0 {
        castling.push('K');
    }
    if board.castling & 2 != 0 {
        castling.push('Q');
    }
    if board.castling & 4 != 0 {
        castling.push('k');
    }
    if board.castling & 8 != 0 {
        castling.push('q');
    }
    if castling.is_empty() {
        castling.push('-');
    }
    fen.push_str(&castling);

    // En passant
    fen.push(' ');
    if let Some(file) = board.en_passant {
        let rank = if board.white_to_move { '6' } else { '3' };
        fen.push((b'a' + file) as char);
        fen.push(rank);
    } else {
        fen.push('-');
    }

    // Halfmove and fullmove
    fen.push(' ');
    fen.push_str(&halfmove.to_string());
    fen.push(' ');
    fen.push_str(&fullmove.to_string());

    fen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_starting_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let board = parse_fen(fen).expect("Should parse starting position");
        
        assert!(board.white_to_move);
        assert_eq!(board.castling, 15); // All castling rights
        assert_eq!(board.en_passant, None);
        
        // Check some pieces
        assert_eq!(board.squares[0], Piece::WRook);   // a1
        assert_eq!(board.squares[4], Piece::WKing);   // e1
        assert_eq!(board.squares[60], Piece::BKing);  // e8
        assert_eq!(board.squares[63], Piece::BRook);  // h8
    }

    #[test]
    fn test_fen_roundtrip() {
        let original_fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
        let board = parse_fen(original_fen).expect("Should parse FEN");
        let reconstructed_fen = board_to_fen(&board, 0, 1);
        
        // The FEN should be equivalent (though not necessarily identical due to formatting)
        let board2 = parse_fen(&reconstructed_fen).expect("Should parse reconstructed FEN");
        
        assert_eq!(board.white_to_move, board2.white_to_move);
        assert_eq!(board.castling, board2.castling);
        assert_eq!(board.en_passant, board2.en_passant);
        assert_eq!(board.squares, board2.squares);
    }
}
