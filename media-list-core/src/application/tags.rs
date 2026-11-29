use crate::application::{commit, find_entry_index};
use crate::domain::{Entry, TagResolution};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for tag management operations.
pub struct TagInput {
    /// Id.
    pub id: u32,
    /// Tags.
    pub tags: Vec<String>,
}

/// Replace all tags on a media item.
///
/// # Errors
/// Returns `CoreError::NotFound` if the item is missing, or a storage error.
pub fn set_tags<S: ListStore>(store: &S, input: &TagInput) -> Result<(), CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;

    match &mut list.entries[index] {
        Entry::MediaItem(media_item) => {
            let resolved = list.tags.resolve_many(&input.tags);
            let mut unique: Vec<String> = Vec::new();
            for tag in resolved {
                if !unique
                    .iter()
                    .any(|existing| existing.to_lowercase() == tag.to_lowercase())
                {
                    unique.push(tag);
                }
            }
            media_item.tags = unique;
        }
        Entry::Group(_) => return Err(CoreError::NotAMediaItem { id: input.id }),
    }

    commit(store, &list)?;
    Ok(())
}

/// Add tags to a media item, avoiding duplicates.
///
/// # Errors
/// Returns `CoreError::NotFound` if the item is missing, or a storage error.
pub fn add_tags<S: ListStore>(store: &S, input: &TagInput) -> Result<(), CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;

    match &mut list.entries[index] {
        Entry::MediaItem(media_item) => {
            let resolved = list.tags.resolve_many(&input.tags);
            for tag in resolved {
                if !media_item
                    .tags
                    .iter()
                    .any(|candidate| candidate.to_lowercase() == tag.to_lowercase())
                {
                    media_item.tags.push(tag);
                }
            }
        }
        Entry::Group(_) => return Err(CoreError::NotAMediaItem { id: input.id }),
    }

    commit(store, &list)?;
    Ok(())
}

/// Remove tags from a media item by case-insensitive name match.
///
/// # Errors
/// Returns `CoreError::NotFound` if the item is missing, or a storage error.
pub fn remove_tags<S: ListStore>(store: &S, id: u32, tags: &[String]) -> Result<(), CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, id).ok_or(CoreError::NotFound { id })?;

    match &mut list.entries[index] {
        Entry::MediaItem(media_item) => {
            let lowers: Vec<String> = tags.iter().map(|tag| tag.to_lowercase()).collect();
            media_item
                .tags
                .retain(|tag| !lowers.contains(&tag.to_lowercase()));
        }
        Entry::Group(_) => return Err(CoreError::NotAMediaItem { id }),
    }

    commit(store, &list)?;
    Ok(())
}

/// Return all canonical tag names in the registry.
///
/// # Errors
/// Returns a storage error if the list cannot be loaded.
pub fn list_all_tags<S: ListStore>(store: &S) -> Result<Vec<String>, CoreError> {
    let list = store.load()?;
    Ok(list.tags.tags.iter().map(|tag| tag.name.clone()).collect())
}

/// Resolve a user-supplied tag string against the registry.
///
/// # Errors
/// Returns a storage error if the list cannot be loaded.
pub fn resolve_tag<S: ListStore>(store: &S, input: &str) -> Result<TagResolution, CoreError> {
    let list = store.load()?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(TagResolution::New(String::new()));
    }
    let lower = trimmed.to_lowercase();

    if let Some(tag) = list
        .tags
        .tags
        .iter()
        .find(|tag| tag.name.to_lowercase() == lower)
    {
        return Ok(TagResolution::Exact(tag.name.clone()));
    }

    let close: Vec<&crate::domain::Tag> = list
        .tags
        .tags
        .iter()
        .filter(|tag| {
            tag.name.to_lowercase().starts_with(&lower) && tag.name.to_lowercase() != lower
        })
        .collect();

    match close.len() {
        1 => Ok(TagResolution::CloseMatch(close[0].name.clone())),
        _ => Ok(TagResolution::New(trimmed.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::{
        Entry, MediaItem, MediaList, MediaSpecifics, MediaType, SCHEMA_VERSION, Scores, Status,
    };
    use crate::storage::JsonFileStore;
    use time::OffsetDateTime;

    fn timestamp() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(0).unwrap()
    }

    fn store_with_item() -> (tempfile::TempDir, JsonFileStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonFileStore::with_path(dir.path().join("media_list.json"));
        let item = MediaItem {
            id: 1,
            title: "Item".to_string(),
            media_type: MediaType::Film,
            status: Status::Planned,
            release_year: None,
            completed_date: None,
            scores: Scores::default(),
            specifics: MediaSpecifics::Film { duration_min: 0 },
            note: None,
            parent_id: None,
            tags: Vec::new(),
            created: timestamp(),
            last_modified: timestamp(),
        };
        let list = MediaList {
            schema_version: SCHEMA_VERSION,
            entries: vec![Entry::MediaItem(item)],
            tags: TagRegistry::new(),
        };
        store.save(&list).unwrap();
        (dir, store)
    }

    fn tags_of(store: &JsonFileStore) -> Vec<String> {
        let list = store.load().unwrap();
        let Entry::MediaItem(item) = &list.entries[0] else {
            panic!("expected media item");
        };
        item.tags.clone()
    }

    #[test]
    fn add_tags_is_case_insensitive_and_deduplicates() {
        let (_dir, store) = store_with_item();
        add_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["SciFi".to_string()],
            },
        )
        .unwrap();
        add_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["scifi".to_string(), "drama".to_string()],
            },
        )
        .unwrap();

        assert_eq!(
            tags_of(&store),
            vec!["SciFi".to_string(), "drama".to_string()]
        );
    }

    #[test]
    fn set_tags_replaces_existing() {
        let (_dir, store) = store_with_item();
        add_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["old".to_string()],
            },
        )
        .unwrap();
        set_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["new".to_string()],
            },
        )
        .unwrap();

        assert_eq!(tags_of(&store), vec!["new".to_string()]);
    }

    #[test]
    fn set_tags_deduplicates_case_insensitively() {
        let (_dir, store) = store_with_item();
        set_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["SciFi".to_string(), "scifi".to_string()],
            },
        )
        .unwrap();

        assert_eq!(tags_of(&store), vec!["SciFi".to_string()]);
    }

    #[test]
    fn remove_tags_matches_case_insensitively() {
        let (_dir, store) = store_with_item();
        add_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["SciFi".to_string(), "drama".to_string()],
            },
        )
        .unwrap();
        remove_tags(&store, 1, &["scifi".to_string()]).unwrap();

        assert_eq!(tags_of(&store), vec!["drama".to_string()]);
    }

    #[test]
    fn list_all_tags_returns_registered_names() {
        let (_dir, store) = store_with_item();
        add_tags(
            &store,
            &TagInput {
                id: 1,
                tags: vec!["alpha".to_string(), "beta".to_string()],
            },
        )
        .unwrap();

        assert_eq!(
            list_all_tags(&store).unwrap(),
            vec!["alpha".to_string(), "beta".to_string()]
        );
    }
}
