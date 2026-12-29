//! The name a game's folders are created under.

/// Characters Windows doesn't allow in a folder name.
const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Names Windows keeps for devices, in any case and with any extension.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// The name of the folder a game keeps its files in.
///
/// This is not the title players see, so the two can differ. Changing it after release loses
/// access to existing saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppName(&'static str);

impl AppName {
    /// Wraps `name` after checking that it works as a folder name on every platform.
    ///
    /// # Panics
    ///
    /// Panics if `name` isn't a valid folder name. A bad name is a programming mistake, so it
    /// fails as soon as the game starts.
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        assert!(
            is_valid(name),
            "invalid app name {name:?}: it must not be empty, contain control characters or any \
             of < > : \" / \\ | ? *, start or end with a space, end with a dot, or be a \
             name Windows reserves, such as CON"
        );
        Self(name)
    }

    /// Returns the name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

/// Whether `name` works as a folder name on every platform.
fn is_valid(name: &str) -> bool {
    let not_empty = !name.is_empty();
    // `|c|` is a small function: it runs once for each character.
    let allowed = name
        .chars()
        .all(|c| !c.is_control() && !FORBIDDEN.contains(&c));
    let clean_ends = name.trim() == name && !name.ends_with('.');
    // Windows ignores everything after the first dot, so `Aux.Game` counts as `AUX`.
    let stem = name.split('.').next().unwrap_or(name);
    let reserved = RESERVED.iter().any(|r| stem.eq_ignore_ascii_case(r));

    not_empty && allowed && clean_ends && !reserved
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

    #[test]
    fn rejects_names_windows_reserves() {
        assert!(!is_valid("CON"));
        assert!(!is_valid("nul"));
        assert!(!is_valid("COM1"));
        assert!(!is_valid("Aux.Game"));
        // Only the whole word is reserved.
        assert!(is_valid("Console"));
    }

    #[test]
    fn app_name_keeps_a_valid_name_as_it_is() {
        assert_eq!(AppName::new("My Game 2").as_str(), "My Game 2");
    }

    #[test]
    #[should_panic(expected = "Pong: Deluxe")]
    fn app_name_panics_on_an_invalid_name() {
        let _ = AppName::new("Pong: Deluxe");
    }
}
