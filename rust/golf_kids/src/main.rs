//! Kid-friendly Golf in the terminal, with spoken instructions.
//!
//! The deck has no face cards (Ace–Ten only, 40 cards; see
//! `golf_core::GolfConfig::kid_friendly`). Every instruction is both
//! printed and spoken through `tts_wrapper` — the repo's preferred
//! text-to-speech library wrapping the [`tts`](https://crates.io/crates/tts)
//! crate — using `best_effort_speaker()`, so on a machine with no OS
//! speech service the game simply prints the same text quietly.
//!
//! ```sh
//! cargo run --manifest-path rust/golf_kids/Cargo.toml            # random deal
//! cargo run --manifest-path rust/golf_kids/Cargo.toml -- --seed 7 # reproducible deal
//! ```
//!
//! Commands: `1`-`4` play a pile, `d` draw, `u` undo, `n` new game,
//! `h` hear the instructions, `q` quit.

use golf_core::{GolfConfig, GolfGame};
use golf_kids_app::instructions;
use std::io::{BufRead, Write};
use std::process::ExitCode;
use tts_wrapper::Speaker;

fn main() -> ExitCode {
    let mut seed = seed_from_args();
    let mut speaker = tts_wrapper::best_effort_speaker();
    let mut game = GolfGame::new_game(GolfConfig::kid_friendly(), seed);

    announce(&mut *speaker, instructions::welcome_instructions());
    announce(&mut *speaker, &instructions::turn_instructions(&game));
    print_board(&game);

    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let command = line.trim().to_lowercase();
        if command == "q" || command == "quit" {
            break;
        }
        seed = seed.wrapping_add(1);
        let finished = handle_command(&mut *speaker, &mut game, &command, seed);
        print_board(&game);
        if finished {
            break;
        }
    }
    ExitCode::SUCCESS
}

/// Applies one typed command, speaking the resulting instruction.
/// Returns `true` when the game just ended (win or loss).
fn handle_command(
    speaker: &mut dyn Speaker,
    game: &mut GolfGame,
    command: &str,
    next_seed: u64,
) -> bool {
    match command {
        "h" | "help" => {
            announce(speaker, instructions::help_instructions());
            announce(speaker, &instructions::turn_instructions(game));
        }
        "d" | "draw" => {
            draw(speaker, game);
        }
        "u" | "undo" => {
            undo(speaker, game);
        }
        "n" | "new" => {
            *game = GolfGame::new_game(GolfConfig::kid_friendly(), next_seed);
            announce(speaker, "New game!");
            announce_turn_if_playing(speaker, game);
        }
        "1" | "2" | "3" | "4" => {
            play_pile(speaker, game, command);
        }
        _ => announce(
            speaker,
            "I did not understand that. Type a pile number 1 to 4, \
             D to draw, U to undo, N for a new game, H for help, or Q to quit.",
        ),
    }
    finish_turn(speaker, game)
}

/// Speaks the next-turn hint unless the game just ended, in which
/// case the win/loss announcement replaces it.
fn announce_turn_if_playing(speaker: &mut dyn Speaker, game: &GolfGame) {
    if !game.is_won() && !game.is_lost() {
        announce(speaker, &instructions::turn_instructions(game));
    }
}

/// After any command: announce a win/loss when the game ended. Help
/// and errors already spoke their own instructions.
fn finish_turn(speaker: &mut dyn Speaker, game: &GolfGame) -> bool {
    if game.is_won() {
        announce(speaker, instructions::win_instructions());
        return true;
    }
    if game.is_lost() {
        announce(speaker, &instructions::lose_instructions(game));
        return true;
    }
    false
}

fn play_pile(speaker: &mut dyn Speaker, game: &mut GolfGame, command: &str) -> bool {
    let pile: usize = match command.parse::<usize>() {
        Ok(n) if (1..=4).contains(&n) => n - 1,
        _ => return false,
    };
    let (card, waste) = (game.tableau_top(pile), game.waste_top());
    if game.move_to_waste(pile) {
        if let (Some(card), Some(_)) = (card, waste) {
            if let Some(top) = game.waste_top() {
                let text = instructions::move_instructions(pile, card, top);
                announce(speaker, &text);
                announce_turn_if_playing(speaker, game);
            }
        }
    } else {
        let text = instructions::invalid_move_instructions(game, pile);
        announce(speaker, &text);
    }
    game.is_won() || game.is_lost()
}

fn draw(speaker: &mut dyn Speaker, game: &mut GolfGame) -> bool {
    let redeals_before = game.redeals_used;
    if !game.draw_from_stock() {
        announce(
            speaker,
            "There are no cards left to draw. Press N to play a new game.",
        );
        return game.is_lost();
    }
    if game.redeals_used > redeals_before {
        announce(speaker, instructions::redeal_instructions());
    } else if let Some(top) = game.waste_top() {
        announce(speaker, &instructions::draw_instructions(top));
    }
    announce_turn_if_playing(speaker, game);
    game.is_won() || game.is_lost()
}

fn undo(speaker: &mut dyn Speaker, game: &mut GolfGame) -> bool {
    if game.undo() {
        announce(speaker, "Undid the last move.");
        announce_turn_if_playing(speaker, game);
    } else {
        announce(speaker, "There is nothing to undo yet.");
    }
    false
}

fn print_board(game: &GolfGame) {
    println!("---");
    match game.waste_top() {
        Some(card) => println!("Middle card: {}", instructions::card_name(card)),
        None => println!("Middle card: none (press D to draw)"),
    }
    for (i, pile) in game.tableau.iter().enumerate() {
        let marker = if game.can_move_to_waste(i) {
            " *can move*"
        } else {
            ""
        };
        match pile.last() {
            Some(top) => println!(
                "Pile {} ({} cards): {} on top{}",
                i + 1,
                pile.len(),
                instructions::card_name(*top),
                marker
            ),
            None => println!("Pile {}: empty", i + 1),
        }
    }
    println!(
        "Stock: {} cards left. Cards to clear: {}",
        game.stock.len(),
        game.score()
    );
    print!("Your move (1-4, d draw, u undo, n new, h help, q quit): ");
    let _ = std::io::stdout().flush();
}

/// Prints an instruction and speaks it. Speech failures are reported
/// once per instruction on stderr; the printed text always remains.
fn announce(speaker: &mut dyn Speaker, text: &str) {
    println!("{text}");
    if let Err(e) = speaker.say_now(text) {
        eprintln!("(could not speak that: {e})");
    }
}

/// `--seed N` from the command line, else a time-based seed so each
/// run deals a fresh game.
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
