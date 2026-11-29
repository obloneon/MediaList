//! Core domain types for entries, groups, tags, and media-specific progress.

/// Entry and group types.
pub mod entry;
/// Tag registry and resolution.
pub mod tags;
/// Shared value types.
pub mod types;

pub use entry::{Entry, GroupEntry, MediaItem, MediaList, SCHEMA_VERSION};
pub use tags::{Tag, TagRegistry, TagResolution};
pub use types::{MediaSpecifics, MediaType, Rating, Scores, Status};
