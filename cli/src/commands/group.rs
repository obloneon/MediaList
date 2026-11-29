use super::{app_core_message, app_message_args};
use crate::AppError;
use crate::adapters::{get_input, get_media_type};
use crate::cli::CliMediaType;
use crate::{Verbosity, core_error, storage_error};
use media_list_core::application::{commit, next_id, now};
use media_list_core::domain::{Entry, GroupEntry};
use media_list_core::error::CoreError;
use media_list_core::ports::ListStore;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;

/// New group.
pub fn new_group(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    title: Option<String>,
    media_type: Option<CliMediaType>,
    note: Option<String>,
    children: &[u32],
) -> Result<(), AppError> {
    let resolved_title = get_input(text, "prompt-title", title)?;
    let resolved_media_type = get_media_type(text, media_type)?;

    let mut list = store.load().map_err(storage_error)?;
    let id = next_id(&list).map_err(|error| error.to_string())?;
    let timestamp = now();
    let group = GroupEntry {
        id,
        title: resolved_title,
        media_type: resolved_media_type,
        note,
        created: timestamp,
        last_modified: timestamp,
    };
    list.entries.push(Entry::Group(group));

    for child_id in children {
        let child_index = list
            .entries
            .iter()
            .position(|entry| match entry {
                Entry::MediaItem(item) => item.id == *child_id,
                Entry::Group(_) => false,
            })
            .ok_or(CoreError::NotFound { id: *child_id })
            .map_err(|error| core_error(error, text))?;

        match &mut list.entries[child_index] {
            Entry::MediaItem(item) => {
                if item.parent_id.is_some() {
                    return Err(app_message_args(
                        text,
                        "error-entry-has-parent",
                        &[("id", &child_id.to_string())],
                    ));
                }
                if item.media_type != resolved_media_type {
                    return Err(app_message_args(
                        text,
                        "error-group-media-type-mismatch",
                        &[("id", &child_id.to_string())],
                    ));
                }
                item.parent_id = Some(id);
            }
            Entry::Group(_) => {
                return Err(app_core_message(
                    CoreError::NotAMediaItem { id: *child_id },
                    text,
                ));
            }
        }
    }

    commit(store, &list).map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args("added-group", &[("id", &id.to_string())]));
    Ok(())
}

/// Join group.
pub fn join_group(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    id: u32,
    group_id: u32,
) -> Result<(), AppError> {
    let mut list = store.load().map_err(storage_error)?;

    let group_media_type = list
        .entries
        .iter()
        .find_map(|entry| match entry {
            Entry::Group(group) if group.id == group_id => Some(group.media_type),
            _ => None,
        })
        .ok_or(CoreError::NotFound { id: group_id })
        .map_err(|error| core_error(error, text))?;

    let entry_index = list
        .entries
        .iter()
        .position(|entry| match entry {
            Entry::MediaItem(item) => item.id == id,
            Entry::Group(_) => false,
        })
        .ok_or(CoreError::NotFound { id })
        .map_err(|error| core_error(error, text))?;

    match &list.entries[entry_index] {
        Entry::MediaItem(item) => {
            if item.parent_id.is_some() {
                return Err(app_message_args(
                    text,
                    "error-entry-has-parent",
                    &[("id", &id.to_string())],
                ));
            }
            if item.media_type != group_media_type {
                return Err(app_message_args(
                    text,
                    "error-group-media-type-mismatch",
                    &[("id", &id.to_string())],
                ));
            }
        }
        Entry::Group(_) => {
            return Err(app_core_message(CoreError::NotAMediaItem { id }, text));
        }
    }

    if let Entry::MediaItem(item) = &mut list.entries[entry_index] {
        item.parent_id = Some(group_id);
    }

    commit(store, &list).map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args(
        "entry-added-to-group",
        &[("id", &id.to_string()), ("group_id", &group_id.to_string())],
    ));
    Ok(())
}

/// Leave group.
pub fn leave_group(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    id: u32,
) -> Result<(), AppError> {
    let mut list = store.load().map_err(storage_error)?;

    let entry_index = list
        .entries
        .iter()
        .position(|entry| match entry {
            Entry::MediaItem(item) => item.id == id,
            Entry::Group(_) => false,
        })
        .ok_or(CoreError::NotFound { id })
        .map_err(|error| core_error(error, text))?;

    match &mut list.entries[entry_index] {
        Entry::MediaItem(item) => {
            if item.parent_id.is_none() {
                return Err(app_message_args(
                    text,
                    "error-entry-not-in-group",
                    &[("id", &id.to_string())],
                ));
            }
            item.parent_id = None;
        }
        Entry::Group(_) => {
            return Err(app_core_message(CoreError::NotAMediaItem { id }, text));
        }
    }

    commit(store, &list).map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args("entry-left-group", &[("id", &id.to_string())]));
    Ok(())
}
