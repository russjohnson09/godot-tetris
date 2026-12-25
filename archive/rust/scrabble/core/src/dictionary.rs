//! Built-in word list.
//!
//! `words.txt` (embedded with `include_str!`) is derived from the
//! "google-10000-english" list of the 10,000 most common English
//! words (<https://github.com/first20hours/google-10000-english>,
//! itself derived from Peter Norvig's compilation of the Google
//! Trillion Word Corpus): upper-cased, restricted to alphabetic
//! words of length 2..=15 (plus the one-letter words A and I),
//! de-duplicated and sorted for binary search.
//!
//! This is a casual-game lexicon of common words, **not** an
//! official tournament lexicon (NASPA Word List / Collins Scrabble
//! Words). Some common words it contains are not tournament-legal
//! and many obscure tournament words are absent.

use std::sync::OnceLock;

static WORDS_TEXT: &str = include_str!("words.txt");

fn words() -> &'static [&'static str] {
    static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    WORDS
        .get_or_init(|| WORDS_TEXT.lines().collect())
        .as_slice()
}

/// Whether `word` (any case) is in the built-in lexicon.
pub fn is_word(word: &str) -> bool {
    if word.is_empty() || !word.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let upper = word.to_ascii_uppercase();
    words().binary_search(&upper.as_str()).is_ok()
}

/// Number of words in the built-in lexicon.
pub fn word_count() -> usize {
    words().len()
}

/// Iterate over every word in the lexicon (used by the AI).
pub fn all_words() -> impl Iterator<Item = &'static str> {
    words().iter().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_words_are_found_case_insensitively() {
        assert!(is_word("HELLO"));
        assert!(is_word("hello"));
        assert!(is_word("Quiz"));
        assert!(is_word("a"));
        assert!(is_word("I"));
    }

    #[test]
    fn non_words_are_rejected() {
        assert!(!is_word(""));
        assert!(!is_word("ZZQQX"));
        assert!(!is_word("HELLO1"));
        assert!(!is_word("B")); // single letters other than A/I are not words
    }

    #[test]
    fn list_is_sorted_and_sized() {
        let list: Vec<&str> = all_words().collect();
        assert!(list.windows(2).all(|w| w[0] < w[1]));
        assert!(word_count() > 9_000);
    }
}
