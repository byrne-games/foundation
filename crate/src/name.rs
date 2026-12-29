//! The name a game's folders are created under.

/// Characters Windows doesn't allow in a folder name.
const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Whether `name` works as a folder name on every platform.
fn is_valid(name: &str) -> bool {
    let not_empty = !name.is_empty();
    // `|c|` is a small function: it runs once for each character.
    let allowed = name
        .chars()
        .all(|c| !c.is_control() && !FORBIDDEN.contains(&c));
    let clean_ends = name.trim() == name && !name.ends_with('.');

    not_empty && allowed && clean_ends
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_an_ordinary_name() {
        assert!(is_valid("My Game 2"));
    }

    #[test]
    fn rejects_an_empty_name() {
        assert!(!is_valid(""));
    }

    #[test]
    fn rejects_forbidden_characters() {
        assert!(!is_valid("Pong: Deluxe"));
        assert!(!is_valid("saves/pong"));
    }

    #[test]
    fn rejects_spaces_or_dots_at_the_ends() {
        assert!(!is_valid(" Pong"));
        assert!(!is_valid("Pong "));
        assert!(!is_valid("Pong."));
    }
}
