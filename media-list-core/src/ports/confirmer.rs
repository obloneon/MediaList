use crate::domain::Entry;

/// Port trait for deletion confirmation.
/// Frontends implement this trait to provide UI-specific confirmations.
pub trait Confirmer {
    /// Ask the user to confirm deletion of `entry`.
    ///
    /// # Errors
    /// Returns a message if the confirmation interaction fails.
    fn confirm_delete(&self, entry: &Entry) -> Result<bool, String>;
}
