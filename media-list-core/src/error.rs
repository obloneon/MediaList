//! Error types shared by the core application services.

use thiserror::Error;

use crate::domain::MediaType;
use crate::storage::StorageError;
use crate::validation::ValidationError;

/// Errors that can occur within the media-list-core application layer.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Persisting or loading the list failed.
    #[error(transparent)]
    Storage(#[from] StorageError),

    /// The operation produced an invalid list.
    #[error("The operation produced an invalid list")]
    Validation(Vec<ValidationError>),

    /// The requested entry does not exist.
    #[error("Entry {id} was not found")]
    NotFound {
        /// Missing entry ID.
        id: u32,
    },

    /// The entry exists but is not a media item.
    #[error("Entry {id} is not a media item")]
    NotAMediaItem {
        /// Entry ID.
        id: u32,
    },

    /// The entry exists but is not a group.
    #[error("Entry {id} is not a group")]
    NotAGroup {
        /// Entry ID.
        id: u32,
    },

    /// The entry does not support progress tracking.
    #[error("Entry {id} does not support progress tracking")]
    UnsupportedProgress {
        /// Entry ID.
        id: u32,
    },

    /// The entry has no progress to increment.
    #[error("Entry {id} has no progress to increment (e.g. films)")]
    NoProgressToIncrement {
        /// Entry ID.
        id: u32,
    },

    /// No entries match the increment criteria.
    #[error("No entries match the increment criteria")]
    NoEligibleEntries,

    /// A group cannot be deleted while entries refer to it.
    #[error("Group {id} cannot be deleted while entries refer to it")]
    GroupHasChildren {
        /// Group ID.
        id: u32,
    },

    /// The entry already has the requested media type.
    #[error("Entry {id} already has the requested media type")]
    SameMediaType {
        /// Entry ID.
        id: u32,
    },

    /// Media type cannot be changed; use rebuild.
    #[error("Media type cannot be changed; use rebuild")]
    MediaTypeImmutable,

    /// A group cannot be rebuilt while it has children.
    #[error("Group {id} cannot be rebuilt while it has children")]
    GroupNotEmpty {
        /// Group ID.
        id: u32,
    },

    /// Deletion of the entry was declined.
    #[error("Deletion of entry {id} was declined")]
    DeleteDeclined {
        /// Entry ID.
        id: u32,
    },

    /// Could not obtain deletion confirmation.
    #[error("Could not obtain deletion confirmation: {0}")]
    Confirmation(String),

    /// No more entry IDs are available.
    #[error("No more entry IDs are available")]
    IdExhausted,

    /// A configuration value failed validation. `reason` is a message key that
    /// frontends can localize (e.g. "error-invalid-shortlist-size").
    #[error("Invalid configuration value for {key}: {reason}")]
    InvalidConfigValue {
        /// Configuration key.
        key: String,
        /// Localizable reason key.
        reason: String,
    },

    /// A type-specific field was supplied for the wrong media type.
    #[error("{field:?} is not valid for {media_type:?}")]
    SpecificFieldMismatch {
        /// Field that was supplied.
        field: SpecificField,
        /// Actual media type.
        media_type: MediaType,
    },

    /// Progress was supplied for a media type that does not support it.
    #[error("Progress is not valid for {media_type:?}")]
    ProgressNotSupported {
        /// Actual media type.
        media_type: MediaType,
    },

    /// A JSONL import contains a duplicate original group ID.
    #[error("Duplicate original group id {id} in import")]
    DuplicateImportGroupId {
        /// Duplicate original ID.
        id: u32,
    },

    /// The configuration file could not be loaded.
    #[error("Could not load configuration at {path}: {detail}")]
    ConfigLoad {
        /// Configuration file path.
        path: std::path::PathBuf,
        /// Underlying load failure.
        detail: String,
    },

    /// The configuration file could not be saved.
    #[error("Could not save configuration at {path}: {source}")]
    ConfigSave {
        /// Configuration file path.
        path: std::path::PathBuf,
        /// Underlying save failure.
        source: std::io::Error,
    },

    /// The configuration path could not be resolved.
    #[error("Could not resolve configuration path: {source}")]
    ConfigPath {
        /// Underlying path failure.
        source: std::io::Error,
    },
}

/// Type-specific fields that can be supplied for a media item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecificField {
    /// Episode runtime.
    EpisodeRuntime,
    /// Film runtime.
    Runtime,
    /// Game playtime.
    Playtime,
    /// Total episode or chapter count.
    Total,
    /// Progress value (episodes watched / chapters read).
    Value,
}
