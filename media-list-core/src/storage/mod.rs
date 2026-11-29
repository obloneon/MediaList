//! JSON file persistence with atomic writes and validation.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde_json::Error as JsonError;
use thiserror::Error;

use crate::{
    domain::MediaList,
    ports::ListStore,
    validation::{ValidationError, validate_list},
};

/// Storage failure.
#[derive(Debug, Error)]
pub enum StorageError {
    /// I/O failure.
    #[error("I/O error at {path}: {source}")]
    Io {
        /// File path.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// Invalid JSON.
    #[error("Invalid JSON at line {line}, column {column}: {message}")]
    InvalidJson {
        /// Line number.
        line: usize,
        /// Column number.
        column: usize,
        /// Parser message.
        message: String,
    },

    /// The list failed validation.
    #[error("The list failed validation")]
    Validation(Vec<ValidationError>),

    /// Serialization failed.
    #[error("Could not serialize the list: {0}")]
    Serialization(String),
}

/// Json file store.
pub struct JsonFileStore {
    path: PathBuf,
}

impl JsonFileStore {
    /// Uses `media_list.json` in the current working directory.
    #[must_use]
    pub fn new() -> Self {
        Self {
            path: PathBuf::from("media_list.json"),
        }
    }

    /// With path.
    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Store path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read_error(&self, source: io::Error) -> StorageError {
        StorageError::Io {
            path: self.path.clone(),
            source,
        }
    }

    fn parse_error(error: &JsonError) -> StorageError {
        StorageError::InvalidJson {
            line: error.line(),
            column: error.column(),
            message: error.to_string(),
        }
    }

    fn validate(list: &MediaList) -> Result<(), StorageError> {
        let errors = validate_list(list);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(StorageError::Validation(errors))
        }
    }
}

impl Default for JsonFileStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ListStore for JsonFileStore {
    fn load(&self) -> Result<MediaList, StorageError> {
        let contents = match fs::read_to_string(&self.path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let list = MediaList::new();
                self.save(&list)?;
                return Ok(list);
            }
            Err(error) => return Err(self.read_error(error)),
        };

        let list: MediaList =
            serde_json::from_str(&contents).map_err(|error| Self::parse_error(&error))?;

        Self::validate(&list)?;
        Ok(list)
    }

    fn save(&self, list: &MediaList) -> Result<(), StorageError> {
        Self::validate(list)?;

        let contents = serde_json::to_string_pretty(list)
            .map_err(|error| StorageError::Serialization(error.to_string()))?;

        let tmp_path = self
            .path
            .with_extension(format!("tmp.{}", std::process::id()));

        fs::write(&tmp_path, contents).map_err(|error| StorageError::Io {
            path: tmp_path.clone(),
            source: error,
        })?;

        if let Err(error) = fs::rename(&tmp_path, &self.path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(self.read_error(error));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::{Entry, GroupEntry, MediaType};

    #[test]
    fn missing_file_is_created_with_empty_list() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("media_list.json");
        let store = JsonFileStore::with_path(&path);

        let list = store.load().unwrap();

        assert_eq!(list, MediaList::new());
        assert!(path.exists());
        assert_eq!(
            serde_json::from_str::<MediaList>(&fs::read_to_string(path).unwrap()).unwrap(),
            list
        );
    }

    #[test]
    fn invalid_json_is_not_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("media_list.json");
        let original = "{ invalid json";
        fs::write(&path, original).unwrap();
        let store = JsonFileStore::with_path(&path);

        assert!(matches!(
            store.load(),
            Err(StorageError::InvalidJson { .. })
        ));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
    }

    #[test]
    fn invalid_list_is_not_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("media_list.json");
        let original = r#"{"schema_version":99,"entries":[]}"#;
        fs::write(&path, original).unwrap();
        let store = JsonFileStore::with_path(&path);

        assert!(matches!(store.load(), Err(StorageError::Validation(_))));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
    }

    #[test]
    fn save_then_load_returns_same_list() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("media_list.json");
        let store = JsonFileStore::with_path(&path);
        let list = MediaList {
            schema_version: crate::domain::SCHEMA_VERSION,
            entries: vec![Entry::Group(GroupEntry {
                id: 1,
                title: "Films".to_string(),
                media_type: MediaType::Film,
                note: None,
                created: time::OffsetDateTime::from_unix_timestamp(0).unwrap(),
                last_modified: time::OffsetDateTime::from_unix_timestamp(0).unwrap(),
            })],
            tags: TagRegistry::new(),
        };

        store.save(&list).unwrap();

        assert_eq!(store.load().unwrap(), list);
    }

    #[test]
    fn invalid_list_cannot_be_saved() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("media_list.json");
        let original = "keep this file";
        fs::write(&path, original).unwrap();
        let store = JsonFileStore::with_path(&path);
        let invalid = MediaList {
            schema_version: 99,
            entries: vec![],
            tags: TagRegistry::new(),
        };

        assert!(matches!(
            store.save(&invalid),
            Err(StorageError::Validation(_))
        ));
        assert_eq!(fs::read_to_string(path).unwrap(), original);
    }
}
