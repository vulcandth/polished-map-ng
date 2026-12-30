//! Keep the editor labels and update channel consistent for each build.

pub(super) const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(super) const DEV_COMMIT: Option<&str> = option_env!("POLISHED_MAP_DEV_COMMIT");

/// Main window title before the user opens a map.
pub const WINDOW_TITLE: &str = if DEV_COMMIT.is_some() {
    "Polished Map NG — development"
} else {
    "Polished Map NG"
};

pub(super) const WELCOME: &str = if DEV_COMMIT.is_some() {
    "Open a map to begin. Polished Map NG development build."
} else {
    "Open a map to begin."
};

pub(super) const ABOUT: &str = if DEV_COMMIT.is_some() {
    concat!(
        "Polished Map NG ",
        env!("CARGO_PKG_VERSION"),
        " — development"
    )
} else {
    concat!("Polished Map NG ", env!("CARGO_PKG_VERSION"))
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_visible_labels_match_the_update_channel() {
        assert!(ABOUT.contains(VERSION));
        for label in [ABOUT, WELCOME, WINDOW_TITLE] {
            assert_eq!(
                label.contains("development"),
                DEV_COMMIT.is_some(),
                "{label}"
            );
        }
    }
}
