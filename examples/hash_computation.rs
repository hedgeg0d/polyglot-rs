use polyglot_rs::hash::polyglot_hash_from_fen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Compute hashes for various positions
    let positions = vec![
        ("Starting position", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
        ("After 1.e4", "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"),
        ("After 1.e4 e5", "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2"),
        ("After 1.e4 e5 2.Nf3", "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"),
    ];
    
    println!("Polyglot hash computation examples:\n");
    
    for (name, fen) in positions {
        match polyglot_hash_from_fen(fen) {
            Ok(hash) => {
                println!("{}: 0x{:016X}", name, hash);
                println!("  FEN: {}", fen);
                println!();
            }
            Err(e) => {
                println!("Error computing hash for {}: {}", name, e);
            }
        }
    }
    
    // Verify the starting position hash matches the known correct value
    let starting_hash = polyglot_hash_from_fen(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    )?;
    
    const EXPECTED_STARTING_HASH: u64 = 0x463B96181691FC9C;
    
    if starting_hash == EXPECTED_STARTING_HASH {
        println!("✅ Starting position hash verification: PASSED");
    } else {
        println!("❌ Starting position hash verification: FAILED");
        println!("   Expected: 0x{:016X}", EXPECTED_STARTING_HASH);
        println!("   Got:      0x{:016X}", starting_hash);
    }
    
    Ok(())
}
