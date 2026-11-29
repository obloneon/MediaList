use crate::AppError;
use crate::adapters::resolve_tag_interactively;
use crate::{Verbosity, core_error};
use media_list_core::application::tags::{
    TagInput, add_tags as add_tags_fn, list_all_tags as list_all_tags_fn,
    remove_tags as remove_tags_fn, set_tags as set_tags_fn,
};
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;

/// Tag.
pub fn tag(
    store: &JsonFileStore,
    text: &Text,
    id: u32,
    add: &[String],
    remove: &[String],
    set: &[String],
) -> Result<(), AppError> {
    if !set.is_empty() && (!add.is_empty() || !remove.is_empty()) {
        return Err(crate::commands::app_message(
            text,
            "error-tag-set-exclusive",
        ));
    }
    if set.is_empty() {
        if !add.is_empty() {
            let resolved: Vec<String> = add
                .iter()
                .map(|tag| resolve_tag_interactively(store, tag, text))
                .collect::<Result<Vec<_>, _>>()?;
            let input = TagInput { id, tags: resolved };
            add_tags_fn(store, &input).map_err(|error| core_error(error, text))?;
        }
        if !remove.is_empty() {
            remove_tags_fn(store, id, remove).map_err(|error| core_error(error, text))?;
        }
    } else {
        let resolved: Vec<String> = set
            .iter()
            .map(|tag| resolve_tag_interactively(store, tag, text))
            .collect::<Result<Vec<_>, _>>()?;
        let input = TagInput { id, tags: resolved };
        set_tags_fn(store, &input).map_err(|error| core_error(error, text))?;
    }
    Ok(())
}

/// Tags.
pub fn tags(store: &JsonFileStore, text: &Text, verbosity: &Verbosity) -> Result<(), AppError> {
    let tag_names = list_all_tags_fn(store).map_err(|error| core_error(error, text))?;
    if tag_names.is_empty() {
        verbosity.info(&text.message("no-tags"));
    } else {
        for tag in tag_names {
            println!("{tag}");
        }
    }
    Ok(())
}
