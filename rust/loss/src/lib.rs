//! `loss` — a minimalist interpretation of Tim Buckley's Loss.
//!
//! Provides ASCII art representation of the four panels of Loss
//! (`I`, `I I`, `I I`, `I _`).

/// Returns the classic 4-panel minimalist ASCII art representation of Loss.
pub fn loss_ascii() -> String {
    let lines = [
        " |      | |",
        " |      | |",
        "-----------",
        " |      | |",
        " |      |_ ",
    ];
    lines.join("\n")
}

/// Returns individual panels of Loss.
pub fn loss_panels() -> [&'static str; 4] {
    [
        " |\n |",
        " | |\n | |",
        " | |\n | _",
        " | _\n | _",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loss_ascii_not_empty() {
        let art = loss_ascii();
        assert!(!art.is_empty());
        assert!(art.contains('|'));
    }

    #[test]
    fn test_loss_panels() {
        let panels = loss_panels();
        assert_eq!(panels.len(), 4);
    }
}
