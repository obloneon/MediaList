use crate::application::{commit, find_entry_index};
use crate::domain::Entry;
use crate::error::CoreError;
use crate::ports::{Confirmer, ListStore};

/// Input for the `delete_media_item` use case.
pub struct DeleteMediaItemInput {
    /// Id.
    pub id: u32,
    /// Skip confirm.
    pub skip_confirm: bool,
}

/// Delete an entry from the list.
///
/// # Errors
/// Returns `CoreError::NotFound`, `CoreError::GroupHasChildren`, or a confirmation/storage error.
pub fn delete_media_item<S: ListStore, C: Confirmer>(
    store: &S,
    confirmer: &C,
    input: &DeleteMediaItemInput,
) -> Result<(), CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;
    let entry = list.entries[index].clone();

    // Check if group has children
    if matches!(&entry, Entry::Group(_))
        && list.entries.iter().any(|candidate| {
            matches!(
                candidate,
                Entry::MediaItem(media_item) if media_item.parent_id == Some(input.id)
            )
        })
    {
        return Err(CoreError::GroupHasChildren { id: input.id });
    }

    if !input.skip_confirm {
        let confirmed = confirmer
            .confirm_delete(&entry)
            .map_err(CoreError::Confirmation)?;
        if !confirmed {
            return Err(CoreError::DeleteDeclined { id: input.id });
        }
    }

    list.entries.remove(index);
    commit(store, &list)?;
    Ok(())
}
