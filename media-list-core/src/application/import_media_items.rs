use crate::application::add_media_item::AddMediaItemInput;
use crate::application::{commit, next_id, now};
use crate::domain::{Entry, GroupEntry, MediaItem, MediaType, Status};
use crate::error::CoreError;
use crate::ports::ListStore;
use crate::validation::{ValidationError, validate_entry};
use std::collections::{HashMap, HashSet};

/// A group line in a JSONL import.
pub struct GroupImportInput {
    /// Id.
    pub id: Option<u32>,
    /// Title.
    pub title: String,
    /// Media type.
    pub media_type: MediaType,
    /// Note.
    pub note: Option<String>,
}

/// A parsed JSONL import entry.
pub enum ImportEntryInput {
    /// Group line.
    Group(GroupImportInput),
    /// Media item line.
    MediaItem(AddMediaItemInput),
}

/// A single failed entry in a batch import.
pub struct ImportEntryError {
    /// Index.
    pub index: usize,
    /// Error.
    pub error: CoreError,
}

/// Output from a batch import.
pub struct ImportEntriesOutput {
    /// Imported.
    pub imported: Vec<(u32, String)>,
    /// Errors.
    pub errors: Vec<ImportEntryError>,
}

/// Import multiple media items with one load and one save.
///
/// Invalid items are skipped and reported. Valid items are committed together.
///
/// # Errors
/// Returns a storage or validation error if the resulting list cannot be saved.
pub fn import_media_items<S: ListStore>(
    store: &S,
    inputs: &[AddMediaItemInput],
) -> Result<ImportEntriesOutput, CoreError> {
    let entries = inputs
        .iter()
        .cloned()
        .map(ImportEntryInput::MediaItem)
        .collect::<Vec<_>>();
    import_entries(store, &entries)
}

/// Import groups and media items with one load and one save.
///
/// Original IDs are used only as references; new IDs are assigned. A group ID
/// that is already in use is remapped, and child `parent_id` values follow the
/// remap.
///
/// # Errors
/// Returns a storage or validation error if the resulting list cannot be saved.
pub fn import_entries<S: ListStore>(
    store: &S,
    inputs: &[ImportEntryInput],
) -> Result<ImportEntriesOutput, CoreError> {
    let mut list = store.load()?;
    let mut next = next_id(&list)?;
    let timestamp = now();
    let mut imported = Vec::new();
    let mut errors = Vec::new();
    let mut id_map: HashMap<u32, u32> = HashMap::new();
    let mut seen_group_ids = HashSet::new();
    for input in inputs {
        if let ImportEntryInput::Group(group) = input
            && let Some(original_id) = group.id
            && !seen_group_ids.insert(original_id)
        {
            return Err(CoreError::DuplicateImportGroupId { id: original_id });
        }
    }
    let mut ordered = inputs.iter().enumerate().collect::<Vec<_>>();
    ordered.sort_by_key(|(_, input)| !matches!(input, ImportEntryInput::Group(_)));

    for &(index, input) in &ordered {
        let id = next;
        next = next.checked_add(1).ok_or(CoreError::IdExhausted)?;

        match input {
            ImportEntryInput::Group(group) => {
                let entry = Entry::Group(GroupEntry {
                    id,
                    title: group.title.clone(),
                    media_type: group.media_type,
                    note: group.note.clone(),
                    created: timestamp,
                    last_modified: timestamp,
                });
                let item_errors = validate_entry(&entry);
                if item_errors.is_empty() {
                    if let Some(original_id) = group.id {
                        id_map.insert(original_id, id);
                    }
                    let title = group.title.clone();
                    list.entries.push(entry);
                    imported.push((id, title));
                } else {
                    errors.push(ImportEntryError {
                        index,
                        error: CoreError::Validation(item_errors),
                    });
                }
            }
            ImportEntryInput::MediaItem(input) => {
                let parent_id = if let Some(original_parent) = input.parent_id {
                    if let Some(mapped) = id_map.get(&original_parent) {
                        Some(*mapped)
                    } else {
                        errors.push(ImportEntryError {
                            index,
                            error: CoreError::Validation(vec![ValidationError::ParentNotFound {
                                id,
                                parent_id: original_parent,
                            }]),
                        });
                        continue;
                    }
                } else {
                    None
                };

                let completed_date = if input.status == Status::Completed {
                    input.completed_date.or_else(|| Some(timestamp.date()))
                } else {
                    None
                };
                let mut media_item = MediaItem {
                    id,
                    title: input.title.clone(),
                    media_type: input.media_type,
                    status: input.status,
                    release_year: input.release_year,
                    completed_date,
                    scores: input.scores.unwrap_or_default(),
                    specifics: input
                        .specifics
                        .clone()
                        .unwrap_or_else(|| crate::application::empty_specifics(input.media_type)),
                    note: input.note.clone(),
                    tags: Vec::new(),
                    parent_id,
                    created: timestamp,
                    last_modified: timestamp,
                };

                if let Err(error) = crate::application::apply_specific_fields(
                    &mut media_item.specifics,
                    input.episode_runtime,
                    input.runtime,
                    input.playtime,
                    input.total,
                    input.value,
                ) {
                    errors.push(ImportEntryError { index, error });
                    continue;
                }

                media_item.tags = list.tags.resolve_many(&input.tags);
                let mut item_errors = validate_entry(&Entry::MediaItem(media_item.clone()));
                if let Some(provided_parent_id) = parent_id {
                    let parent = list.entries.iter().find(|entry| match entry {
                        Entry::MediaItem(media_item) => media_item.id == provided_parent_id,
                        Entry::Group(group) => group.id == provided_parent_id,
                    });
                    match parent {
                        None => item_errors.push(ValidationError::ParentNotFound {
                            id: media_item.id,
                            parent_id: provided_parent_id,
                        }),
                        Some(Entry::MediaItem(_)) => {
                            item_errors.push(ValidationError::ParentIsMediaItem {
                                id: media_item.id,
                                parent_id: provided_parent_id,
                            });
                        }
                        Some(Entry::Group(group)) if group.media_type != input.media_type => {
                            item_errors.push(ValidationError::MediaTypeMismatch {
                                id: media_item.id,
                                parent_id: provided_parent_id,
                                child_type: input.media_type,
                                parent_type: group.media_type,
                            });
                        }
                        Some(Entry::Group(_)) => {}
                    }
                }
                if item_errors.is_empty() {
                    let title = media_item.title.clone();
                    list.entries.push(Entry::MediaItem(media_item));
                    imported.push((id, title));
                } else {
                    errors.push(ImportEntryError {
                        index,
                        error: CoreError::Validation(item_errors),
                    });
                }
            }
        }
    }

    if !imported.is_empty() {
        commit(store, &list)?;
    }

    Ok(ImportEntriesOutput { imported, errors })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{MediaList, SCHEMA_VERSION, TagRegistry};
    use crate::storage::JsonFileStore;

    fn input(title: &str, parent_id: Option<u32>) -> AddMediaItemInput {
        AddMediaItemInput {
            title: title.to_string(),
            media_type: MediaType::Film,
            status: Status::Planned,
            release_year: None,
            note: None,
            tags: Vec::new(),
            parent_id,
            episode_runtime: None,
            runtime: None,
            playtime: None,
            total: None,
            value: None,
            specifics: None,
            scores: None,
            completed_date: None,
        }
    }

    #[test]
    fn missing_parent_is_reported_without_importing() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        store
            .save(&MediaList {
                schema_version: SCHEMA_VERSION,
                entries: Vec::new(),
                tags: TagRegistry::new(),
            })
            .unwrap();

        let output = import_media_items(&store, &[input("Child", Some(99))]).unwrap();
        assert!(output.imported.is_empty());
        assert_eq!(output.errors.len(), 1);
        assert!(matches!(
            output.errors[0].error,
            CoreError::Validation(ref errors)
                if matches!(errors[0], ValidationError::ParentNotFound { parent_id: 99, .. })
        ));
    }

    #[test]
    fn duplicate_original_group_ids_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        store
            .save(&MediaList {
                schema_version: SCHEMA_VERSION,
                entries: Vec::new(),
                tags: TagRegistry::new(),
            })
            .unwrap();

        let entries = vec![
            ImportEntryInput::Group(GroupImportInput {
                id: Some(10),
                title: "First".to_string(),
                media_type: MediaType::Film,
                note: None,
            }),
            ImportEntryInput::Group(GroupImportInput {
                id: Some(10),
                title: "Second".to_string(),
                media_type: MediaType::Film,
                note: None,
            }),
        ];

        assert!(import_entries(&store, &entries).is_err());
    }

    #[test]
    fn child_before_group_import_still_resolves_parent() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        store
            .save(&MediaList {
                schema_version: SCHEMA_VERSION,
                entries: Vec::new(),
                tags: TagRegistry::new(),
            })
            .unwrap();

        let entries = vec![
            ImportEntryInput::MediaItem(input("Child", Some(10))),
            ImportEntryInput::Group(GroupImportInput {
                id: Some(10),
                title: "Group".to_string(),
                media_type: MediaType::Film,
                note: None,
            }),
        ];
        let output = import_entries(&store, &entries).unwrap();
        assert_eq!(output.imported.len(), 2);
        assert!(output.errors.is_empty());
    }

    #[test]
    fn group_and_child_import_reuses_group_reference() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        store
            .save(&MediaList {
                schema_version: SCHEMA_VERSION,
                entries: Vec::new(),
                tags: TagRegistry::new(),
            })
            .unwrap();

        let entries = vec![
            ImportEntryInput::Group(GroupImportInput {
                id: Some(10),
                title: "Group".to_string(),
                media_type: MediaType::Film,
                note: None,
            }),
            ImportEntryInput::MediaItem(input("Child", Some(10))),
        ];
        let output = import_entries(&store, &entries).unwrap();
        assert_eq!(output.imported.len(), 2);
        assert!(output.errors.is_empty());
    }
}
