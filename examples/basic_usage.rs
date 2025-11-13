use polyglot_rs::PolyglotBook;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load a book file (you'll need to provide your own .bin file)
    let book = PolyglotBook::load("Perfect2023.bin")?;
    
    println!("Loaded book with {} entries", book.entry_count());
    
    // Query the starting position
    let starting_position = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    
    if let Some(entry) = book.get_best_move_from_fen(starting_position) {
        println!("Best move from starting position: {} (weight: {})", 
                 entry.move_string, entry.weight);
    } else {
        println!("No moves found for starting position");
    }
    
    // Get all moves for the starting position
    let all_moves = book.get_all_moves_from_fen(starting_position);
    println!("\nAll moves from starting position:");
    for (i, entry) in all_moves.iter().enumerate().take(10) {
        println!("{}. {} (weight: {})", i + 1, entry.move_string, entry.weight);
    }
    
    // Try a position after 1.e4
    let after_e4 = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
    if let Some(entry) = book.get_best_move_from_fen(after_e4) {
        println!("\nBest response to 1.e4: {} (weight: {})", 
                 entry.move_string, entry.weight);
    }
    
    Ok(())
}
