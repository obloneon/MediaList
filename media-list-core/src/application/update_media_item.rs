use crate::application::{commit, find_entry_index, now};
use crate::domain::{Entry, MediaSpecifics, MediaType, Status};
use crate::error::CoreError;
use crate::ports::ListStore;

/// Input for the `update_media_item` use case.
pub struct UpdateMediaItemInput {
    /// Id.
    pub id: u32,
    /// Title.
    pub title: Option<String>,
    /// Media type.
    pub media_type: Option<MediaType>,
    /// Status.
    pub status: Option<Status>,
    /// Release year.
    pub release_year: Option<u16>,
    /// Note.
    pub note: Option<String>,
    /// Parent id.
    pub parent_id: Option<u32>,
    /// Explicitly remove the current parent group.
    pub clear_parent: bool,
    /// Explicitly remove the current note.
    pub clear_note: bool,
    /// Explicitly remove the current release year.
    pub clear_release_year: bool,
    /// Episode runtime in minutes (series only).
    pub episode_runtime: Option<u32>,
    /// Film runtime in minutes (film only).
    pub runtime: Option<u32>,
    /// Play time in hours (video/board games only).
    pub playtime: Option<f32>,
    /// Progress value (watched episodes / chapters read).
    pub value: Option<u32>,
    /// Progress total (episodes / chapters).
    pub total: Option<u32>,
}

/// Output from the `update_media_item` use case.
pub struct UpdateMediaItemOutput {
    /// Id.
    pub id: u32,
    /// Set when an explicitly requested status was changed by progress validation.
    pub status_override: Option<StatusOverride>,
}

/// Details about a status value changed by progress validation.
pub struct StatusOverride {
    /// Updated entry title.
    pub title: String,
    /// Status explicitly requested by the caller.
    pub requested: Status,
    /// Status after progress validation.
    pub actual: Status,
    /// Progress value after the update.
    pub progress: u32,
    /// Progress total after the update.
    pub total: Option<u32>,
}

/// Update a media item entry's fields while preserving its ID.
///
/// # Errors
/// Returns `CoreError::NotFound`, `CoreError::NotAMediaItem`, `CoreError::Validation`,
/// or a storage error.
pub fn update_media_item<S: ListStore>(
    store: &S,
    input: UpdateMediaItemInput,
) -> Result<UpdateMediaItemOutput, CoreError> {
    let mut list = store.load()?;
    let index = find_entry_index(&list, input.id).ok_or(CoreError::NotFound { id: input.id })?;

    let Entry::MediaItem(existing) = &list.entries[index] else {
        return Err(CoreError::NotAMediaItem { id: input.id });
    };
    let old_status = existing.status;
    let requested_status = input.status;
    let mut updated = existing.clone();

    if let Some(title) = input.title {
        updated.title = title;
    }
    if input.media_type.is_some() {
        return Err(CoreError::MediaTypeImmutable);
    }
    if let Some(status) = input.status {
        updated.status = status;
        if old_status != status {
            updated.completed_date = if status == Status::Completed {
                Some(now().date())
            } else {
                None
            };
        }
    }
    if let Some(release_year) = input.release_year {
        updated.release_year = Some(release_year);
    }
    if input.clear_release_year {
        updated.release_year = None;
    }
    if input.clear_note {
        updated.note = None;
    } else if let Some(note) = input.note {
        updated.note = Some(note);
    }
    if input.clear_parent {
        updated.parent_id = None;
    } else if let Some(parent_id) = input.parent_id {
        updated.parent_id = Some(parent_id);
    }

    if let Some(minutes) = input.episode_runtime {
        match &mut updated.specifics {
            MediaSpecifics::Series {
                episode_duration_min,
                ..
            } => *episode_duration_min = Some(minutes),
            _ => {
                return Err(CoreError::SpecificFieldMismatch {
                    field: crate::error::SpecificField::EpisodeRuntime,
                    media_type: updated.media_type,
                });
            }
        }
    }

    if let Some(minutes) = input.runtime {
        match &mut updated.specifics {
            MediaSpecifics::Film { duration_min } => *duration_min = minutes,
            _ => {
                return Err(CoreError::SpecificFieldMismatch {
                    field: crate::error::SpecificField::Runtime,
                    media_type: updated.media_type,
                });
            }
        }
    }

    if let Some(playtime) = input.playtime {
        match &mut updated.specifics {
            MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
                *hours = playtime;
            }
            _ => {
                return Err(CoreError::SpecificFieldMismatch {
                    field: crate::error::SpecificField::Playtime,
                    media_type: updated.media_type,
                });
            }
        }
    }

    let mut progress_after = None;
    if input.value.is_some() || input.total.is_some() {
        let (reached_total, below_total, progress, total) = match &mut updated.specifics {
            MediaSpecifics::Series {
                watched,
                total: current_total,
                ..
            }
            | MediaSpecifics::Book {
                read: watched,
                total: current_total,
            }
            | MediaSpecifics::Comic {
                read: watched,
                total: current_total,
            } => {
                if let Some(value) = input.value {
                    *watched = value;
                }
                if input.total.is_some() {
                    *current_total = input.total;
                }
                match *current_total {
                    Some(total) => (
                        *watched >= total,
                        *watched < total,
                        *watched,
                        *current_total,
                    ),
                    None => (false, false, *watched, None),
                }
            }
            _ => {
                return Err(CoreError::ProgressNotSupported {
                    media_type: updated.media_type,
                });
            }
        };
        progress_after = Some((progress, total));

        if reached_total && updated.status != Status::Completed {
            updated.status = Status::Completed;
            updated.completed_date = Some(now().date());
        }
        if below_total && updated.status == Status::Completed {
            updated.status = Status::Started;
            updated.completed_date = None;
        }
    }

    updated.id = input.id;
    updated.last_modified = now();

    let status_override = requested_status.and_then(|requested| {
        (updated.status != requested).then(|| StatusOverride {
            title: updated.title.clone(),
            requested,
            actual: updated.status,
            progress: progress_after.map_or(0, |(progress, _)| progress),
            total: progress_after.and_then(|(_, total)| total),
        })
    });

    list.entries[index] = Entry::MediaItem(updated);
    commit(store, &list)?;

    Ok(UpdateMediaItemOutput {
        id: input.id,
        status_override,
    })
}
