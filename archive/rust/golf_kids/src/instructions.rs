//! Spoken instruction text for kid-friendly Golf.
//!
//! Every function here is pure: it turns game state into a short,
//! kid-sized sentence. The front-end in `main.rs` prints each sentence
//! and speaks it through `tts_wrapper` (the `tts` crate's OS voices),
//! so the exact wording is unit-testable headlessly — no audio
//! hardware or speech daemon needed to verify what a child would hear.

use golf_core::{Card, GolfGame};

/// How a card sounds when spoken: `"seven of hearts"`, `"ace of spades"`.
pub fn card_name(card: Card) -> String {
    let rank = match card.rank {
        1 => "ace",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        6 => "six",
        7 => "seven",
        8 => "eight",
        9 => "nine",
        10 => "ten",
        11 => "jack",
        12 => "queen",
        13 => "king",
        rank => return format!("{rank} of {}", card.suit.name().to_lowercase()),
    };
    format!("{rank} of {}", card.suit.name().to_lowercase())
}

/// The opening explanation, spoken at the start of every game.
pub fn welcome_instructions() -> &'static str {
    "Welcome to Golf! There are no Jacks, Queens, or Kings in this \
game, only Ace through Ten. You have four piles. Look at the top card \
of a pile. If it is one number higher or one lower than the card in \
the middle, you can move it there. Ten and Ace are friends too: an \
Ace can go on a Ten, and a Ten can go on an Ace. If no card can move, \
draw a new card. Try to clear all four piles. Good luck!"
}

/// The controls, spoken on request (`h`).
pub fn help_instructions() -> &'static str {
    "Here is how to play. Type a pile number, 1 to 4, to move its top \
card. Type D to draw a new card. Type U to undo a move. Type N for a \
new game. Type H to hear these instructions again. Type Q to quit."
}

/// What to do right now: names a playable pile if there is one, and
/// otherwise points at drawing.
pub fn turn_instructions(game: &GolfGame) -> String {
    let Some(waste) = game.waste_top() else {
        return "Draw a card to start. Press D.".to_string();
    };
    let legal = game.legal_moves();
    if legal.is_empty() {
        if game.stock.is_empty() && !game.can_redeal() {
            return format!(
                "No pile can move onto the {}. There are no cards left to draw.",
                card_name(waste)
            );
        }
        return format!(
            "No pile can move onto the {}. Press D to draw a new card.",
            card_name(waste)
        );
    }
    let mut text = format!(
        "Your turn. The card in the middle is the {}.",
        card_name(waste)
    );
    for pile in &legal {
        if let Some(card) = game.tableau_top(*pile) {
            text.push_str(&format!(
                " You can play pile {}, the {}.",
                pile + 1,
                card_name(card)
            ));
        }
    }
    if !game.stock.is_empty() {
        text.push_str(" Or press D to draw a new card.");
    }
    text
}

/// Confirmation after a successful move.
pub fn move_instructions(pile: usize, card: Card, waste: Card) -> String {
    format!(
        "Great! You played the {} from pile {} onto the {}.",
        card_name(card),
        pile + 1,
        card_name(waste)
    )
}

/// Why a move was refused, in numbers a kid can check, plus a hint
/// when another pile can be played.
pub fn invalid_move_instructions(game: &GolfGame, pile: usize) -> String {
    let (Some(card), Some(waste)) = (game.tableau_top(pile), game.waste_top()) else {
        return format!(
            "Pile {} is empty. Pick a pile with a card on top.",
            pile + 1
        );
    };
    let mut text = format!(
        "Pile {} shows the {}. The middle card is the {}. A card can \
move only when the numbers are one apart, like 4 and 5, or 5 and 4.",
        pile + 1,
        card_name(card),
        card_name(waste)
    );
    if let Some(hint) = game.legal_moves().first() {
        if let Some(hint_card) = game.tableau_top(*hint) {
            text.push_str(&format!(
                " Hint: pile {} has the {}, and that one can move.",
                hint + 1,
                card_name(hint_card)
            ));
        }
    } else {
        text.push_str(" Press D to draw a new card.");
    }
    text
}

/// Confirmation after drawing the stock top onto the waste.
pub fn draw_instructions(card: Card) -> String {
    format!("You drew the {}.", card_name(card))
}

/// Confirmation after the waste is turned back into a draw pile.
pub fn redeal_instructions() -> &'static str {
    "The middle cards became a new pile to draw from. Press D to draw."
}

/// Spoken when the tableau is cleared.
pub fn win_instructions() -> &'static str {
    "You did it! You cleared all four piles. You win!"
}

/// Spoken when no moves remain, with the score (cards left).
pub fn lose_instructions(game: &GolfGame) -> String {
    format!(
        "No more moves. You had {} card{} left. Good playing! \
Press N to play again.",
        game.score(),
        if game.score() == 1 { "" } else { "s" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use golf_core::{GolfConfig, Suit};

    fn card(suit: Suit, rank: u8) -> Card {
        Card::new(suit, rank)
    }

    fn kid_game_with(waste: Card, pile0_top: Card) -> GolfGame {
        let mut game = GolfGame::empty(GolfConfig::kid_friendly());
        game.waste = vec![waste];
        game.tableau[0] = vec![pile0_top];
        game
    }

    #[test]
    fn card_names_are_spoken_words() {
        assert_eq!(card_name(card(Suit::Spades, 1)), "ace of spades");
        assert_eq!(card_name(card(Suit::Hearts, 7)), "seven of hearts");
        assert_eq!(card_name(card(Suit::Clubs, 10)), "ten of clubs");
    }

    #[test]
    fn welcome_says_there_are_no_face_cards() {
        let text = welcome_instructions();
        assert!(text.contains("no Jacks, Queens, or Kings"), "{text}");
        assert!(text.contains("Ace through Ten"), "{text}");
    }

    #[test]
    fn turn_instructions_name_a_playable_pile() {
        let game = kid_game_with(card(Suit::Spades, 6), card(Suit::Hearts, 7));
        let text = turn_instructions(&game);
        assert!(text.contains("six of spades"), "{text}");
        assert!(text.contains("pile 1"), "{text}");
        assert!(text.contains("seven of hearts"), "{text}");
    }

    #[test]
    fn turn_instructions_without_moves_say_to_draw() {
        let game = kid_game_with(card(Suit::Spades, 6), card(Suit::Hearts, 2));
        let text = turn_instructions(&game);
        assert!(text.contains("No pile can move"), "{text}");
        assert!(text.contains("Press D"), "{text}");
    }

    #[test]
    fn invalid_move_explains_the_numbers_and_hints() {
        let mut game = kid_game_with(card(Suit::Spades, 6), card(Suit::Hearts, 2));
        game.tableau[1] = vec![card(Suit::Clubs, 5)];
        let text = invalid_move_instructions(&game, 0);
        assert!(text.contains("two of hearts"), "{text}");
        assert!(text.contains("six of spades"), "{text}");
        assert!(text.contains("Hint: pile 2"), "{text}");
        assert!(text.contains("five of clubs"), "{text}");
    }

    #[test]
    fn win_and_lose_wording() {
        assert!(win_instructions().contains("You win"));
        let mut game = GolfGame::empty(GolfConfig::kid_friendly());
        game.tableau[0] = vec![card(Suit::Hearts, 3), card(Suit::Clubs, 4)];
        let text = lose_instructions(&game);
        assert!(text.contains("2 cards left"), "{text}");
    }
}
