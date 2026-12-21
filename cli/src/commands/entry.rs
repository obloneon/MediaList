use super::{app_core_message, app_message};
use crate::AppError;
use crate::adapters::{
    CliConfirm, CliRenderer, get_input, get_media_type, get_optional_input,
    get_optional_input_default, get_optional_media_type, get_optional_status, get_status,
    print_group, resolve_tag_interactively,
};
use crate::cli::{ClearField, CliMediaType, CliStatus};
use crate::editor::{EditorNoteParams, open_editor_for_note};
use crate::{Verbosity, core_error, info_string, storage_error};
use dialoguer::{Confirm, Select};
use media_list_core::application::{
    add_media_item::{AddMediaItemInput, add_media_item as add_media_item_fn},
    delete_media_item::{DeleteMediaItemInput, delete_media_item as delete_media_item_fn},
    find_entry,
    increment::{IncrementProgressInput, increment_progress as increment_progress_fn},
    rate::{RateMediaItemInput, rate_media_item as rate_media_item_fn},
    rebuild_entry::{RebuildEntryInput, rebuild_entry as rebuild_entry_fn},
    update_media_item::{UpdateMediaItemInput, update_media_item as update_media_item_fn},
};
use media_list_core::config::Config;
use media_list_core::domain::types::RatingDisplay;
use media_list_core::domain::{Entry, MediaItem, MediaSpecifics, MediaType, Status};
use media_list_core::error::CoreError;
use media_list_core::media_config::{Criterion, criteria_for, note_template_key_for};
use media_list_core::ports::ListStore;
use media_list_core::query::Filter;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;
use std::io::IsTerminal;

/// Show.
pub fn show(
    store: &JsonFileStore,
    text: &Text,
    lang: &str,
    rating_display: RatingDisplay,
    id: u32,
) -> Result<(), AppError> {
    let list = store.load().map_err(storage_error)?;
    let entry = match find_entry(&list, id) {
        Some(entry) => entry.clone(),
        None => {
            return Err(AppError::Core(CoreError::NotFound { id }));
        }
    };
    let renderer = CliRenderer {
        text: Text::new(lang),
        rating_display,
        show_children: false,
    };
    match entry {
        Entry::MediaItem(item) => renderer.render_media_item(&item),
        Entry::Group(group) => {
            let children: Vec<&MediaItem> = list
                .entries
                .iter()
                .filter_map(|entry| match entry {
                    Entry::MediaItem(item) if item.parent_id == Some(group.id) => Some(item),
                    _ => None,
                })
                .collect();
            print_group(&group, &children, text, RatingDisplay::default());
        }
    }
    Ok(())
}

/// Rebuild.
pub fn rebuild(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    id: u32,
    media_type: Option<CliMediaType>,
) -> Result<(), AppError> {
    let resolved_media_type = get_media_type(text, media_type)?;
    let out = rebuild_entry_fn(
        store,
        RebuildEntryInput {
            id,
            media_type: resolved_media_type,
        },
    )
    .map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args("rebuilt-entry", &[("id", &out.id.to_string())]));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn rate(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    rating_display: RatingDisplay,
    id: u32,
    concept: Option<String>,
    composition: Option<String>,
    presentation: Option<String>,
    polish: Option<String>,
    personal: Option<String>,
) -> Result<(), AppError> {
    let mode_name = match rating_display {
        RatingDisplay::Stars5 => "stars5",
        RatingDisplay::Stars10 => "stars10",
        RatingDisplay::Decimal10 => "decimal10",
        RatingDisplay::HalfStars => "halfstars",
        RatingDisplay::Percent => "percent",
    };
    let wrap_err = |criterion: &str, _error: String| {
        text.message_with_args(
            "error-rating-outside",
            &[("criterion", criterion), ("mode", mode_name)],
        )
    };

    let interactive = concept.is_none()
        && composition.is_none()
        && presentation.is_none()
        && polish.is_none()
        && personal.is_none();

    let (concept, composition, presentation, polish, personal) = if interactive {
        let entry = {
            let list = store.load().map_err(storage_error)?;
            media_list_core::application::get_media_item(&list, id)
                .map_err(|error| app_core_message(error, text))?
                .clone()
        };
        let criteria = criteria_for(entry.media_type);
        let mut concept_val: Option<String> = None;
        let mut composition_val: Option<String> = None;
        let mut presentation_val: Option<String> = None;
        let mut polish_val: Option<String> = None;
        let mut personal_val: Option<String> = None;
        for (criterion, _) in criteria {
            match criterion {
                Criterion::Concept => {
                    concept_val =
                        get_optional_input::<String>(text, "prompt-rating-concept", None)?;
                }
                Criterion::Composition => {
                    composition_val =
                        get_optional_input::<String>(text, "prompt-rating-composition", None)?;
                }
                Criterion::Presentation => {
                    presentation_val =
                        get_optional_input::<String>(text, "prompt-rating-presentation", None)?;
                }
                Criterion::Polish => {
                    polish_val = get_optional_input::<String>(text, "prompt-rating-polish", None)?;
                }
                Criterion::Personal => {
                    personal_val =
                        get_optional_input::<String>(text, "prompt-rating-personal", None)?;
                }
            }
        }
        (
            concept_val,
            composition_val,
            presentation_val,
            polish_val,
            personal_val,
        )
    } else {
        (concept, composition, presentation, polish, personal)
    };
    let input = RateMediaItemInput {
        id,
        concept: concept
            .map(|value| {
                rating_display
                    .to_storage(&value)
                    .map_err(|error| wrap_err("Concept", error))
            })
            .transpose()?,
        composition: composition
            .map(|value| {
                rating_display
                    .to_storage(&value)
                    .map_err(|error| wrap_err("Composition", error))
            })
            .transpose()?,
        presentation: presentation
            .map(|value| {
                rating_display
                    .to_storage(&value)
                    .map_err(|error| wrap_err("Presentation", error))
            })
            .transpose()?,
        polish: polish
            .map(|value| {
                rating_display
                    .to_storage(&value)
                    .map_err(|error| wrap_err("Polish", error))
            })
            .transpose()?,
        personal: personal
            .map(|value| {
                rating_display
                    .to_storage(&value)
                    .map_err(|error| wrap_err("Personal", error))
            })
            .transpose()?,
    };
    rate_media_item_fn(store, &input).map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args("updated-ratings", &[("id", &id.to_string())]));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    store: &JsonFileStore,
    text: &Text,
    lang: &str,
    verbosity: &Verbosity,
    id: u32,
    title: Option<String>,
    media_type: Option<CliMediaType>,
    status: Option<CliStatus>,
    release_year: Option<u16>,
    episode_runtime: Option<u32>,
    runtime: Option<u32>,
    playtime: Option<f32>,
    progress: Option<u32>,
    progress_total: Option<u32>,
    note: Option<&String>,
    editor: bool,
    editor_command: Option<String>,
    skip_confirm: bool,
    parent_id: Option<u32>,
    clear: &[ClearField],
) -> Result<(), AppError> {
    let value = progress;
    let total = progress_total;
    let clear_note = clear.contains(&ClearField::Note);
    let clear_release_year = clear.contains(&ClearField::ReleaseYear);
    let clear_parent_flag = clear.contains(&ClearField::Parent);
    let entry = {
        let list = store.load().map_err(storage_error)?;
        media_list_core::application::get_media_item(&list, id)
            .map_err(|error| app_core_message(error, text))?
            .clone()
    };

    let current_title = entry.title.clone();
    let current_note = entry.note.clone();

    let interactive = title.is_none()
        && media_type.is_none()
        && status.is_none()
        && release_year.is_none()
        && episode_runtime.is_none()
        && runtime.is_none()
        && playtime.is_none()
        && value.is_none()
        && total.is_none()
        && note.is_none()
        && !editor
        && editor_command.is_none()
        && parent_id.is_none()
        && clear.is_empty();

    let current_episode_runtime = match &entry.specifics {
        MediaSpecifics::Series {
            episode_duration_min,
            ..
        } => *episode_duration_min,
        _ => None,
    };
    let current_runtime = match &entry.specifics {
        MediaSpecifics::Film { duration_min } => Some(*duration_min),
        _ => None,
    };
    let current_playtime = match &entry.specifics {
        MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => Some(*hours),
        _ => None,
    };
    let (current_progress, current_total) = match &entry.specifics {
        MediaSpecifics::Series { watched, total, .. }
        | MediaSpecifics::Book {
            read: watched,
            total,
        }
        | MediaSpecifics::Comic {
            read: watched,
            total,
        } => (Some(*watched), *total),
        _ => (None, None),
    };

    let resolved_title = title.or(Some(current_title));

    let resolved_media_type = get_optional_media_type(media_type);
    let target_media_type = resolved_media_type.unwrap_or(entry.media_type);
    if episode_runtime.is_some() && target_media_type != MediaType::Series {
        return Err(app_message(text, "error-episode-runtime-series"));
    }
    if runtime.is_some() && target_media_type != MediaType::Film {
        return Err(app_message(text, "error-runtime-film"));
    }
    if playtime.is_some()
        && !matches!(
            target_media_type,
            MediaType::VideoGame | MediaType::BoardGame
        )
    {
        return Err(app_message(text, "error-playtime-game"));
    }
    if (value.is_some() || total.is_some())
        && !matches!(
            target_media_type,
            MediaType::Series | MediaType::Book | MediaType::Comic
        )
    {
        return Err(app_message(text, "error-progress-type"));
    }

    let episode_runtime = if interactive
        && target_media_type == MediaType::Series
        && episode_runtime.is_none()
        && current_episode_runtime.is_none()
    {
        get_optional_input::<u32>(text, "prompt-episode-runtime", None)?
    } else {
        episode_runtime
    };
    let runtime = if interactive
        && target_media_type == MediaType::Film
        && runtime.is_none()
        && current_runtime.is_none()
    {
        get_optional_input::<u32>(text, "prompt-runtime", None)?
    } else {
        runtime
    };
    let playtime = if interactive
        && matches!(
            target_media_type,
            MediaType::VideoGame | MediaType::BoardGame
        )
        && playtime.is_none()
    {
        get_optional_input_default::<f32>(
            text,
            "prompt-playtime",
            None,
            &current_playtime.unwrap_or(0.0),
        )?
    } else {
        playtime
    };
    let (value, total) = if interactive
        && matches!(
            target_media_type,
            MediaType::Series | MediaType::Book | MediaType::Comic
        ) {
        let value = get_optional_input_default::<u32>(
            text,
            "prompt-progress-value",
            value,
            &current_progress.unwrap_or(0),
        )?;
        let total = if let Some(current_total_value) = current_total {
            get_optional_input_default::<u32>(
                text,
                "prompt-progress-total",
                total,
                &current_total_value,
            )?
        } else {
            get_optional_input::<u32>(text, "prompt-progress-total", total)?
        };
        (value, total)
    } else {
        (value, total)
    };

    let resolved_status = if interactive {
        get_optional_status(text, status, entry.status)?
    } else {
        status.map(Into::into)
    };
    let resolved_release_year = if clear_release_year {
        None
    } else if interactive {
        get_optional_input::<u16>(
            text,
            "prompt-release-year",
            release_year.or(entry.release_year),
        )?
    } else {
        release_year.or(entry.release_year)
    };
    let resolved_parent_id = if clear_parent_flag {
        None
    } else if interactive {
        get_optional_input::<u32>(text, "prompt-parent-id", parent_id.or(entry.parent_id))?
    } else {
        parent_id.or(entry.parent_id)
    };
    let (resolved_parent_id, clear_parent) = if clear_parent_flag {
        (None, true)
    } else {
        match resolved_parent_id {
            Some(0) => (None, true),
            other => (other, false),
        }
    };

    let note_template = text.message(note_template_key_for(
        resolved_media_type.unwrap_or(entry.media_type),
    ));
    let media_type_str = text.message(crate::media_type_key(
        resolved_media_type.unwrap_or(entry.media_type),
    ));
    let status_str = text.message(crate::status_key(resolved_status.unwrap_or(entry.status)));

    let resolved_note = if clear_note {
        None
    } else if let Some(note_value) = note.filter(|note| !note.is_empty()) {
        Some(note_value.clone())
    } else if editor || editor_command.is_some() {
        let title_str = resolved_title
            .clone()
            .unwrap_or_else(|| entry.title.clone());
        let result: Result<Option<String>, String> = open_editor_for_note(EditorNoteParams {
            title: title_str,
            media_type: media_type_str,
            status: status_str,
            template: note_template,
            existing_note: current_note.clone(),
            editor_command,
            text: Text::new(lang),
        });
        if let Ok(note) = result {
            note
        } else {
            verbosity.info(&text.message("warning-editor-unavailable"));
            current_note
        }
    } else if interactive {
        get_optional_input(text, "prompt-note", current_note)?
    } else {
        None
    };

    let mut changes: Vec<(String, String, String)> = Vec::new();
    if resolved_title.as_deref() != Some(entry.title.as_str()) {
        changes.push((
            text.message("field-title"),
            entry.title.clone(),
            resolved_title.clone().unwrap_or_default(),
        ));
    }
    if let Some(media_type) = resolved_media_type
        && media_type != entry.media_type
    {
        changes.push((
            text.message("field-type"),
            text.message(crate::media_type_key(entry.media_type)),
            text.message(crate::media_type_key(media_type)),
        ));
    }
    if let Some(status) = resolved_status
        && status != entry.status
    {
        changes.push((
            text.message("field-status"),
            text.message(crate::status_key(entry.status)),
            text.message(crate::status_key(status)),
        ));
    }
    if (resolved_release_year.is_some() || clear_release_year)
        && resolved_release_year != entry.release_year
    {
        changes.push((
            text.message("field-year"),
            entry.release_year.map_or_default(|year| year.to_string()),
            resolved_release_year.map_or_default(|year| year.to_string()),
        ));
    }
    if (resolved_note.is_some() || clear_note) && resolved_note != entry.note {
        changes.push((
            text.message("field-note"),
            entry.note.clone().unwrap_or_default(),
            resolved_note.clone().unwrap_or_default(),
        ));
    }
    if (resolved_parent_id.is_some() || clear_parent) && resolved_parent_id != entry.parent_id {
        changes.push((
            text.message("field-parent"),
            entry.parent_id.map_or_default(|parent| parent.to_string()),
            resolved_parent_id.map_or_default(|parent| parent.to_string()),
        ));
    }
    if let Some(runtime_value) = runtime
        && Some(runtime_value) != current_runtime
    {
        changes.push((
            text.message("field-runtime-minutes"),
            current_runtime.map_or_default(|value| value.to_string()),
            runtime_value.to_string(),
        ));
    }
    if let Some(playtime_value) = playtime
        && Some(playtime_value) != current_playtime
    {
        changes.push((
            text.message("field-hours-played"),
            current_playtime.map_or_default(|value| value.to_string()),
            playtime_value.to_string(),
        ));
    }
    if let Some(progress_value) = value
        && Some(progress_value) != current_progress
    {
        changes.push((
            text.message("field-progress"),
            current_progress.map_or_default(|value| value.to_string()),
            progress_value.to_string(),
        ));
    }
    if let Some(total_value) = total
        && Some(total_value) != current_total
    {
        changes.push((
            text.message("field-total"),
            current_total.map_or_default(|value| value.to_string()),
            total_value.to_string(),
        ));
    }

    if !changes.is_empty()
        && !skip_confirm
        && std::io::stdin().is_terminal()
        && std::io::stdout().is_terminal()
    {
        verbosity
            .info(&text.message_with_args("update-preview-header", &[("id", &id.to_string())]));
        for (field, old_value, new_value) in &changes {
            verbosity.info(&format!("  {field}: {old_value} -> {new_value}"));
        }
        let confirmed = Confirm::new()
            .with_prompt(text.message("update-confirm-prompt"))
            .default(false)
            .interact()
            .map_err(|error| error.to_string())?;
        if !confirmed {
            verbosity.info(&text.message("update-cancelled"));
            return Ok(());
        }
    }

    let input = UpdateMediaItemInput {
        id,
        title: resolved_title,
        media_type: resolved_media_type,
        status: resolved_status,
        release_year: resolved_release_year,
        note: resolved_note,
        parent_id: resolved_parent_id,
        clear_parent,
        clear_note,
        clear_release_year,
        episode_runtime,
        runtime,
        playtime,
        value,
        total,
    };
    let output = update_media_item_fn(store, input).map_err(|error| core_error(error, text))?;
    if let Some(override_info) = output.status_override {
        let total = override_info
            .total
            .map_or_else(|| "?".to_string(), |total| total.to_string());
        verbosity.info(&text.message_with_args(
            "status-overridden",
            &[
                ("title", &override_info.title),
                (
                    "requested",
                    &text.message(crate::status_key(override_info.requested)),
                ),
                (
                    "actual",
                    &text.message(crate::status_key(override_info.actual)),
                ),
                ("progress", &override_info.progress.to_string()),
                ("total", &total),
            ],
        ));
    }
    verbosity.info(&text.message_with_args("updated-entry", &[("id", &id.to_string())]));
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn add(
    store: &JsonFileStore,
    text: &Text,
    lang: &str,
    verbosity: &Verbosity,
    title: Option<String>,
    media_type: Option<CliMediaType>,
    status: Option<CliStatus>,
    release_year: Option<u16>,
    episode_runtime: Option<u32>,
    runtime: Option<u32>,
    playtime: Option<f32>,
    total: Option<u32>,
    value: Option<u32>,
    parent_id: Option<u32>,
    note: Option<&String>,
    editor: bool,
    editor_command: Option<String>,
    tag: &[String],
) -> Result<(), AppError> {
    let resolved_tags: Vec<String> = tag
        .iter()
        .map(|tag| resolve_tag_interactively(store, tag, text))
        .collect::<Result<Vec<_>, _>>()?;

    let resolved_title = get_input(text, "prompt-title", title)?;
    let resolved_media_type = get_media_type(text, media_type)?;
    let resolved_status = get_status(text, status)?;
    if episode_runtime.is_some() && resolved_media_type != MediaType::Series {
        return Err(app_message(text, "error-episode-runtime-series"));
    }
    if runtime.is_some() && resolved_media_type != MediaType::Film {
        return Err(app_message(text, "error-runtime-film"));
    }
    if playtime.is_some()
        && !matches!(
            resolved_media_type,
            MediaType::VideoGame | MediaType::BoardGame
        )
    {
        return Err(app_message(text, "error-playtime-game"));
    }
    if (total.is_some() || value.is_some())
        && !matches!(
            resolved_media_type,
            MediaType::Series | MediaType::Book | MediaType::Comic
        )
    {
        return Err(app_message(text, "error-progress-type"));
    }
    let episode_runtime = if resolved_media_type == MediaType::Series && episode_runtime.is_none() {
        get_optional_input::<u32>(text, "prompt-episode-runtime", None)?
    } else {
        episode_runtime
    };
    let runtime = if resolved_media_type == MediaType::Film && runtime.is_none() {
        get_optional_input::<u32>(text, "prompt-runtime", None)?
    } else {
        runtime
    };
    let playtime = if matches!(
        resolved_media_type,
        MediaType::VideoGame | MediaType::BoardGame
    ) && playtime.is_none()
    {
        get_optional_input_default::<f32>(text, "prompt-playtime", None, &0.0)?
    } else {
        playtime
    };
    let total = if matches!(
        resolved_media_type,
        MediaType::Series | MediaType::Book | MediaType::Comic
    ) && total.is_none()
    {
        get_optional_input::<u32>(text, "prompt-total", None)?
    } else {
        total
    };
    let value = if matches!(
        resolved_media_type,
        MediaType::Series | MediaType::Book | MediaType::Comic
    ) && value.is_none()
    {
        get_optional_input::<u32>(text, "prompt-progress-value", None)?
    } else {
        value
    };
    let resolved_release_year =
        get_optional_input::<u16>(text, "prompt-release-year", release_year)?;
    let resolved_parent_id = get_optional_input::<u32>(text, "prompt-parent-id", parent_id)?;
    let resolved_parent_id = resolved_parent_id.filter(|id| *id != 0);

    let note_template = text.message(note_template_key_for(resolved_media_type));
    let media_type_str = text.message(crate::media_type_key(resolved_media_type));
    let status_str = text.message(crate::status_key(resolved_status));

    let resolved_note = if let Some(note_value) = note.filter(|note| !note.is_empty()) {
        Some(note_value.clone())
    } else if editor || editor_command.is_some() {
        let result: Result<Option<String>, String> = open_editor_for_note(EditorNoteParams {
            title: resolved_title.clone(),
            media_type: media_type_str,
            status: status_str,
            template: note_template,
            existing_note: None,
            editor_command,
            text: Text::new(lang),
        });
        if let Ok(note) = result {
            note
        } else {
            verbosity.info(&text.message("warning-editor-unavailable"));
            None
        }
    } else {
        get_optional_input(text, "prompt-note", None)?
    };

    let input = AddMediaItemInput {
        title: resolved_title,
        media_type: resolved_media_type,
        status: resolved_status,
        release_year: resolved_release_year,
        episode_runtime,
        runtime,
        playtime,
        total,
        value,
        note: resolved_note,
        tags: resolved_tags,
        parent_id: resolved_parent_id,
        specifics: None,
        scores: None,
        completed_date: None,
    };
    let out = add_media_item_fn(store, input).map_err(|error| core_error(error, text))?;
    verbosity.info(&text.message_with_args("added-entry", &[("id", &out.id.to_string())]));
    Ok(())
}

/// Delete.
pub fn delete(
    store: &JsonFileStore,
    confirmer: &CliConfirm,
    text: &Text,
    verbosity: &Verbosity,
    id: u32,
    skip_confirm: bool,
) -> Result<(), AppError> {
    let delete_input = DeleteMediaItemInput { id, skip_confirm };
    match delete_media_item_fn(store, confirmer, &delete_input) {
        Ok(()) => {
            verbosity.info(&text.message_with_args("deleted-entry", &[("id", &id.to_string())]));
            Ok(())
        }
        Err(CoreError::DeleteDeclined { .. }) => {
            verbosity.info(&text.message("delete-declined"));
            Ok(())
        }
        Err(error) => Err(app_core_message(error, text)),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn increment(
    store: &JsonFileStore,
    config: &Config,
    text: &Text,
    verbosity: &Verbosity,
    status: Option<CliStatus>,
    media_type: Option<CliMediaType>,
    tag: Vec<String>,
    id: Option<u32>,
    amount: i32,
    first_match: bool,
) -> Result<(), AppError> {
    let target_id = if let Some(requested_id) = id {
        requested_id
    } else {
        let filter = Filter {
            media_type: media_type.map(std::convert::Into::into),
            status: status.map(std::convert::Into::into),
            search_text: None,
            tags: if tag.is_empty() { None } else { Some(tag) },
        };

        let list = store.load().map_err(storage_error)?;
        let results = media_list_core::query::query(
            &list,
            &filter,
            media_list_core::query::ListDisplayMode::Flat,
            media_list_core::query::SortKey::LastModified,
        );

        let works: Vec<_> = results
            .into_iter()
            .filter(|result| matches!(&result.entry, Entry::MediaItem(_)))
            .take(config.active_shortlist_size)
            .collect();

        if works.is_empty() {
            return Err(app_message(text, "no-recent-entries"));
        }

        if works.len() == 1 || first_match {
            match &works[0].entry {
                Entry::MediaItem(item) => item.id,
                Entry::Group(_) => return Err(app_message(text, "no-recent-entries")),
            }
        } else if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return Err(app_message(text, "error-noninteractive-selection"));
        } else {
            let labels: Vec<String> = works
                .iter()
                .map(|result| match &result.entry {
                    Entry::MediaItem(item) => {
                        let progress = info_string(item, text);
                        let type_str = text.message(crate::media_type_key(item.media_type));
                        format!("{} [{}] {}", item.title, type_str, progress)
                    }
                    Entry::Group(group) => {
                        let type_str = text.message(crate::media_type_key(group.media_type));
                        format!("{} [{}] (group)", group.title, type_str)
                    }
                })
                .collect();

            let selection = Select::new()
                .with_prompt(text.message("increment-prompt"))
                .items(&labels)
                .default(0)
                .interact()
                .map_err(|error| error.to_string())?;

            match &works[selection].entry {
                Entry::MediaItem(item) => item.id,
                Entry::Group(_) => return Err(app_message(text, "no-recent-entries")),
            }
        }
    };

    let previous = {
        let list = store.load().map_err(storage_error)?;
        media_list_core::application::get_media_item(&list, target_id)
            .map_err(|error| app_core_message(error, text))?
            .clone()
    };

    let input = IncrementProgressInput {
        id: Some(target_id),
        amount,
    };
    increment_progress_fn(store, &input).map_err(|error| core_error(error, text))?;

    let entry = {
        let list = store.load().map_err(storage_error)?;
        media_list_core::application::get_media_item(&list, target_id)
            .map_err(|error| app_core_message(error, text))?
            .clone()
    };

    let before_progress = info_string(&previous, text);
    let after_progress = info_string(&entry, text);
    let changed = previous.status != entry.status
        || previous.completed_date != entry.completed_date
        || previous.specifics != entry.specifics;

    if !changed {
        let (at_max, at_zero) = match &previous.specifics {
            MediaSpecifics::Series {
                watched,
                total: Some(total_value),
                ..
            } => (*watched == *total_value, false),
            MediaSpecifics::Book {
                read,
                total: Some(total_value),
            }
            | MediaSpecifics::Comic {
                read,
                total: Some(total_value),
            } => (*read == *total_value, false),
            MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
                (false, *hours <= 0.0)
            }
            _ => (false, false),
        };
        let key = if amount == 0 {
            "increment-noop-zero"
        } else if entry.media_type == MediaType::Film {
            if previous.status == Status::Completed {
                "increment-noop-film-completed"
            } else {
                "increment-noop-film-not-completed"
            }
        } else if at_max {
            "increment-noop-at-max"
        } else if at_zero {
            "increment-noop-at-zero"
        } else {
            "increment-noop"
        };
        verbosity.info(&text.message_with_args(
            key,
            &[("title", &entry.title), ("progress", &before_progress)],
        ));
    } else if entry.media_type == MediaType::Film {
        if entry.status == Status::Completed {
            let date = entry
                .completed_date
                .map_or_else(String::new, |date| date.to_string());
            verbosity.info(&text.message_with_args(
                "increment-film-completed",
                &[("title", &entry.title), ("date", &date)],
            ));
        } else {
            verbosity.info(&text.message_with_args(
                "increment-film-returned-planned",
                &[("title", &entry.title)],
            ));
        }
    } else {
        verbosity.info(&text.message_with_args(
            "increment-change",
            &[
                ("title", &entry.title),
                ("before", &before_progress),
                ("after", &after_progress),
            ],
        ));
    }

    if previous.status != entry.status {
        if entry.media_type != MediaType::Film {
            verbosity.info(&text.message_with_args(
                "increment-status-changed",
                &[
                    ("title", &entry.title),
                    ("from", &text.message(crate::status_key(previous.status))),
                    ("to", &text.message(crate::status_key(entry.status))),
                ],
            ));
        }
        if let Some(date) = entry.completed_date {
            verbosity.verbose(&text.message_with_args(
                "increment-completed-date",
                &[("title", &entry.title), ("date", &date.to_string())],
            ));
        }
    }
    Ok(())
}
