//! Tests for the seeded startup fun-fact pick.

use klondike_core::{FUN_FACTS, random_fun_fact};
use std::collections::HashSet;

#[test]
fn fun_facts_are_nonempty_unique_and_status_line_sized() {
    assert!(!FUN_FACTS.is_empty());
    let unique: HashSet<&str> = FUN_FACTS.iter().copied().collect();
    assert_eq!(unique.len(), FUN_FACTS.len(), "fun facts must not repeat");
    for fact in FUN_FACTS {
        assert!(!fact.trim().is_empty());
        // The front-end shows "Fun fact: <fact>" on one status line, so
        // keep every fact to a single-line length.
        assert!(
            fact.chars().count() <= 92,
            "fun fact too long for one status line: {fact:?}"
        );
    }
}

#[test]
fn random_fun_fact_is_deterministic_and_always_a_listed_fact() {
    for seed in 0..256 {
        let fact = random_fun_fact(seed);
        assert_eq!(fact, random_fun_fact(seed), "same seed, same fact");
        assert!(FUN_FACTS.contains(&fact), "fact must come from FUN_FACTS");
    }
}

#[test]
fn random_fun_fact_varies_with_the_seed() {
    let picked: HashSet<&str> = (0..256).map(random_fun_fact).collect();
    assert!(
        picked.len() > 1,
        "different seeds should not all pick the same fact"
    );
}
