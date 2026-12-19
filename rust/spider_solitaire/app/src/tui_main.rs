//! Spider Solitaire terminal UI (TUI).
//!
//! This is a text-based front-end for `spider_solitaire_core` that runs
//! entirely in the terminal. No graphics dependencies (ggez, resvg) are
//! required.
//!
//! ```sh
//! cargo run --manifest-path rust/Cargo.toml -p spider_solitaire_app --bin spider_solitaire_tui
//! ```
//!
//! Commands:
//!   d / deal   Deal from stock
//!   u / undo   Undo last move
//!   n / new    New game
//!   h / help   Show help
//!   q / quit   Quit
//!
//! Move format: `<src><dest>` or `<src><start><dest>`.
//! Columns 1-9 use digits; column 10 uses '0'.
//! Start is a column-relative index (0 = bottom of source column).
//! Examples:
//!   12    move the face-up run from col 1 to col 2
//!   103   move from index 0 of col 1 to col 3
//!   153   move from index 5 of col 1 to col 3
//!   09    move the face-up run from col 10 to col 9

use spider_solitaire_core::{NUM_TABLEAU, SpiderConfig, SpiderGame, SpiderMove};
use std::io::{BufRead, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut seed = seed_from_args();
    let mut game = SpiderGame::new_game(SpiderConfig::default(), seed);

    print_welcome();
    print_board(&game);

    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let command = line.trim().to_lowercase();
        if command == "q" || command == "quit" {
            break;
        }
        seed = seed.wrapping_add(1);
        let finished = handle_command(&mut game, &command, seed);
        print_board(&game);
        if finished {
            break;
        }
    }
    ExitCode::SUCCESS
}

fn print_welcome() {
    println!("╔══════════════════════════════════════════════════╗");
    println!("║           SPIDER SOLITAIRE (TERMINAL)          ║");
    println!("╠══════════════════════════════════════════════════╣");
    println!("║  Move format: <src><dest> or <src><s><dest>   ║");
    println!("║  Columns 1-9 use digits, column 10 uses '0'  ║");
    println!("║  e.g. '12' = col1->col2, '103' = col1 idx0->3 ║");
    println!("║  e.g. '153' = col1 idx5->col3, '09' = 10->9  ║");
    println!("╠══════════════════════════════════════════════════╣");
    println!("║  Commands:  d=deal  u=undo  n=new  h=help  ║");
    println!("║           q=quit                              ║");
    println!("╚══════════════════════════════════════════════════╝");
}

fn print_board(game: &SpiderGame) {
    println!("\n┌────────────────────────────────────────────────────┐");
    println!(
        "│ Stock: {:>3}   Moves: {:>3}   Passes: {:>3}          │",
        game.stock.len(),
        game.moves_made,
        game.passes_used
    );
    println!("└────────────────────────────────────────────────────┘");

    // Column header (1-9, 10)
    let mut header = String::from("  ");
    for col in 0..NUM_TABLEAU {
        let col_num = col + 1;
        header.push_str(&format!("{:>2} ", col_num));
    }
    println!("{header}");

    // Max column height
    let max_height = game.tableau.iter().map(|c| c.len()).max().unwrap_or(0);

    // Each column is 3 characters wide per card row (rank padded to 2,
    // then one suit char), with 2 spaces between columns.
    for row in (0..max_height).rev() {
        for (col, pile) in game.tableau.iter().enumerate() {
            if row < pile.len() {
                let card = &pile[row];
                let rank_padded = format!("{:>2}", card.rank_label());
                if card.face_up {
                    if card.suit.is_red() {
                        print!("\x1b[31m{rank_padded}{}\x1b[0m", card.suit.letter());
                    } else {
                        print!("{rank_padded}{}", card.suit.letter());
                    }
                } else {
                    // Face-down: show a blank card back marker
                    print!("   ");
                }
            } else {
                // Empty cell: 3 spaces
                print!("   ");
            }
            if col < NUM_TABLEAU - 1 {
                print!("  ");
            }
        }
        println!();
    }

    // Column separators
    let mut sep = String::from("  ");
    for _ in 0..NUM_TABLEAU {
        sep.push_str("──── ");
    }
    println!("{sep}");

    // Face-up counts per column
    let mut counts = String::from("  ");
    for col in 0..NUM_TABLEAU {
        let pile = &game.tableau[col];
        let face_up_count = pile.iter().filter(|c| c.face_up).count();
        counts.push_str(&format!("{}/{:>2} ", face_up_count, pile.len()));
    }
    println!("{counts}");

    if game.is_won() {
        println!(
            "\n🎉  YOU WIN!  All cards cleared in {} moves!",
            game.moves_made
        );
    } else if game.is_lost() {
        println!(
            "\n💀  NO MOVES LEFT  (Cards in play: {})",
            game.cards_in_play()
        );
        println!("    Press 'u' to undo or 'n' for a new game.");
    } else if game.can_deal_stock() {
        println!("\n💡  Stock can be dealt (press 'd')");
    } else {
        println!("\n💡  No empty columns — free one up to deal stock");
    }

    print!("Move> ");
    let _ = std::io::stdout().flush();
}

fn handle_command(game: &mut SpiderGame, command: &str, next_seed: u64) -> bool {
    match command {
        "h" | "help" => {
            print_help();
        }
        "d" | "deal" => {
            if game.deal_stock() {
                println!("Dealt a new row from stock.");
            } else {
                println!("Cannot deal: stock empty or an empty column exists.");
            }
        }
        "u" | "undo" => {
            if game.undo() {
                println!("Undid the last move.");
            } else {
                println!("Nothing to undo.");
            }
        }
        "n" | "new" => {
            *game = SpiderGame::new_game(SpiderConfig::default(), next_seed);
            println!("New game started!");
        }
        _ => {
            if let Some(mv) = parse_move(command, game) {
                match mv {
                    SpiderMove::MoveRun { src, start, dest } => {
                        // The run moved is the suffix of the source
                        // column starting at `start`.
                        let count = game.tableau[src].len() - start;
                        if game.apply_move(mv) {
                            println!(
                                "Moved run: col {} -> col {} ({} cards).",
                                src + 1,
                                dest + 1,
                                count
                            );
                            if game.is_won() {
                                return true;
                            }
                        } else {
                            println!("Invalid move: {command}");
                        }
                    }
                    SpiderMove::DealStock => {
                        if game.apply_move(mv) {
                            println!("Dealt a new row from stock.");
                        } else {
                            println!("Invalid move: {command}");
                        }
                    }
                }
            } else {
                println!("Unknown command: '{command}'. Type 'h' for help.");
            }
        }
    }
    game.is_won() || game.is_lost()
}

fn parse_move(input: &str, game: &SpiderGame) -> Option<SpiderMove> {
    // Input format: src dest OR src start dest
    // Columns: 1-9 for columns 1-9, 0 for column 10
    let chars: Vec<char> = input.chars().collect();
    if chars.len() < 2 || chars.len() > 3 {
        return None;
    }

    let src = parse_col(chars[0])?;
    let dest = parse_col(chars[chars.len() - 1])?;
    if src == dest || src >= NUM_TABLEAU || dest >= NUM_TABLEAU {
        return None;
    }

    if chars.len() == 2 {
        // Auto-detect the start of the face-up run in the source column
        let pile = &game.tableau[src];
        if pile.is_empty() {
            return None;
        }
        // Find first face-up card from bottom (index where face-up suffix begins)
        let mut start = 0;
        while start < pile.len() && !pile[start].face_up {
            start += 1;
        }
        if start >= pile.len() {
            return None; // No face-up cards
        }
        Some(SpiderMove::MoveRun { src, start, dest })
    } else {
        // 3 chars: src start dest
        let start = parse_start(chars[1])?;
        if start >= game.tableau[src].len() {
            return None;
        }
        Some(SpiderMove::MoveRun { src, start, dest })
    }
}

fn parse_col(c: char) -> Option<usize> {
    match c {
        '1'..='9' => Some(c as usize - '1' as usize),
        '0' => Some(9), // Column 10
        _ => None,
    }
}

fn parse_start(c: char) -> Option<usize> {
    if c.is_ascii_digit() {
        c.to_digit(10).map(|d| d as usize)
    } else {
        None
    }
}

fn print_help() {
    println!("\n┌────────────────────────────────────────────────────┐");
    println!("│                    HELP                         │");
    println!("├────────────────────────────────────────────────────┤");
    println!("│ Move a run: <src><dest> or <src><start><dest>  │");
    println!("│   Columns: 1-9 for columns 1-9, 0 for column 10  │");
    println!("│   Start: 0-9 (index within source column)        │");
    println!("│ Examples:                                        │");
    println!("│   12    Move face-up run from col 1 to col 2  │");
    println!("│   103   Move from index 0 of col 1 to col 3  │");
    println!("│   153   Move from index 5 of col 1 to col 3  │");
    println!("│   09    Move face-up run from col 10 to col 9 │");
    println!("├────────────────────────────────────────────────────┤");
    println!("│ Commands:                                       │");
    println!("│   d, deal   Deal one card to each column        │");
    println!("│   u, undo   Undo the last move                  │");
    println!("│   n, new    Start a new game                    │");
    println!("│   h, help   Show this help                     │");
    println!("│   q, quit   Quit the game                      │");
    println!("├────────────────────────────────────────────────────┤");
    println!("│ Rules:                                          │");
    println!("│ - Move descending runs (K→A) of same suit     │");
    println!("│ - Any card/run can go to empty column          │");
    println!("│ - Complete K-A sequences auto-remove           │");
    println!("│ - Deal stock when no empty columns             │");
    println!("└────────────────────────────────────────────────────┘");
}

fn seed_from_args() -> u64 {
    let args: Vec<String> = std::env::args().collect();
    for pair in args.windows(2) {
        if pair[0] == "--seed" {
            if let Ok(seed) = pair[1].parse::<u64>() {
                return seed;
            }
        }
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    nanos ^ 0x9e37_79b9_7f4a_7c15
}
