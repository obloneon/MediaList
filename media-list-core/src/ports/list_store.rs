use crate::domain::MediaList;
use crate::storage::StorageError;

/// Port trait defining the core's storage I/O boundary.
/// Frontends implement this trait to provide storage backends.
pub trait ListStore {
    /// Load the stored list.
    ///
    /// # Errors
    /// Returns a `StorageError` if the backing store cannot be read or parsed.
    fn load(&self) -> Result<MediaList, StorageError>;
    /// Persist the list.
    ///
    /// # Errors
    /// Returns a `StorageError` if the list is invalid or cannot be written.
    fn save(&self, list: &MediaList) -> Result<(), StorageError>;
}
