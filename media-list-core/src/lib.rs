//! Core domain, application, and persistence logic for `MediaList`.
//!
//! The crate is organized as a ports-and-adapters core: domain types and
//! application services are independent of any specific frontend, while
//! [`ListStore`] and [`Confirmer`] define the boundaries frontends implement.

// Accepted pedantic/nursery lints (documented, intentional):
// - option_if_let_else, similar_names, enum_variant_names, assert_is_empty: subjective style.
// - format_push_string, format_in_format_args: string-building style.
// - cast_*: ratings are clamped to 0-100 and magnitudes are small, so these casts are intentional.
// - too_many_lines: large aggregators/dispatch are kept as single units on purpose.
#![allow(
    clippy::option_if_let_else,
    clippy::similar_names,
    clippy::enum_variant_names,
    clippy::assert_is_empty,
    clippy::format_push_string,
    clippy::format_in_format_args,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::too_many_lines
)]

/// Application.
pub mod application;
/// Config.
pub mod config;
/// Domain.
pub mod domain;
/// Error.
pub mod error;
/// Media config.
pub mod media_config;
/// Ports.
pub mod ports;
/// Query.
pub mod query;
/// Scoring.
pub mod scoring;
/// Storage.
pub mod storage;
/// Text.
pub mod text;
/// Validation.
pub mod validation;

pub use crate::domain::{
    Entry, GroupEntry, MediaItem, MediaList, MediaSpecifics, MediaType, Rating, Scores, Status,
};
pub use crate::domain::{SCHEMA_VERSION, Tag, TagRegistry, TagResolution};
pub use crate::error::CoreError;
pub use crate::media_config::{
    Criterion, MediaConfig, additional_fields_for, config_for, criteria_for, note_template_key_for,
};
pub use crate::ports::{Confirmer, ListStore};
pub use crate::query::{Filter, ListDisplayMode, QueryResult, SortKey, query};
pub use crate::scoring::{
    GroupAggregateError, GroupDuration, GroupProgress, group_duration, group_progress,
    group_scores, total_score,
};
pub use crate::storage::{JsonFileStore, StorageError};
pub use crate::text::Text;
pub use crate::validation::{ValidationError, validate_entry, validate_list};
