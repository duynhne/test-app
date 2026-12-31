//! Pure policy. The platform checks accessibility and reads clipboard revisions.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Paste,
    Preview,
    Cancel,
}
pub fn insertion(
    target: Option<u32>,
    active: Option<u32>,
    trusted: bool,
    confirmed: bool,
    secure: bool,
) -> Action {
    if secure {
        Action::Cancel
    } else if trusted && confirmed && target.is_some() && target == active {
        Action::Paste
    } else {
        Action::Preview
    }
}
pub fn restore(borrowed: u64, now: u64) -> bool {
    borrowed == now
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_to_confirmed_target_only() {
        assert_eq!(
            insertion(Some(7), Some(7), true, true, false),
            Action::Paste
        );
        assert_eq!(insertion(None, None, true, true, false), Action::Preview);
    }
    #[test]
    fn focus_change_cancels_automatic_insert() {
        assert_eq!(
            insertion(Some(1), Some(2), true, true, false),
            Action::Preview
        );
    }
    #[test]
    fn secure_input_cancels_even_after_confirmation() {
        assert_eq!(
            insertion(Some(1), Some(1), true, true, true),
            Action::Cancel
        );
    }
    #[test]
    fn require_access_and_consent() {
        assert_eq!(
            insertion(Some(1), Some(1), false, true, false),
            Action::Preview
        );
        assert_eq!(
            insertion(Some(1), Some(1), true, false, false),
            Action::Preview
        );
    }
    #[test]
    fn never_overwrite_new_clipboard_data() {
        assert!(restore(8, 8));
        assert!(!restore(8, 9));
    }
}
