use crate::AppError;
use crate::adapters::{get_input, resolve_tag_interactively};
use crate::{Verbosity, core_error, storage_error};
use dialoguer::Select;
use media_list_core::application::get_media_item;
use media_list_core::application::tags::{
    TagInput, add_tags as add_tags_fn, list_all_tags as list_all_tags_fn,
    remove_tags as remove_tags_fn, set_tags as set_tags_fn,
};
use media_list_core::ports::ListStore;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;

/// Tag.
pub fn tag(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    id: u32,
    add: &[String],
    remove: &[String],
    set: &[String],
) -> Result<(), AppError> {
    let interactive = add.is_empty() && remove.is_empty() && set.is_empty();

    if interactive {
        let list = store.load().map_err(storage_error)?;
        let entry = get_media_item(&list, id).map_err(|error| {
            crate::commands::app_core_message(error, text)
        })?;

        let current_tags = &entry.tags;

        verbosity.info(&text.message_with_args(
            "tag-current-tags",
            &[("id", &id.to_string())],
        ));
        if current_tags.is_empty() {
            verbosity.info(&text.message("tag-no-tags"));
        } else {
            for tag in current_tags {
                println!("  {tag}");
            }
        }

        let action = Select::new()
            .with_prompt(text.message("prompt-tag-action"))
            .items(&[
                text.message("tag-action-add"),
                text.message("tag-action-remove"),
                text.message("tag-action-set"),
            ])
            .default(0)
            .interact()
            .map_err(|error| error.to_string())?;

        let tag_input = get_input(text, "prompt-tag-names", None)?;
        let tag_names: Vec<String> = tag_input
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let resolved: Vec<String> = tag_names
            .iter()
            .map(|tag| resolve_tag_interactively(store, tag, text))
            .collect::<Result<Vec<_>, _>>()?;

        match action {
            0 => {
                let input = TagInput { id, tags: resolved };
                add_tags_fn(store, &input).map_err(|error| core_error(error, text))?;
                verbosity.info(&text.message("tag-added"));
            }
            1 => {
                remove_tags_fn(store, id, &resolved).map_err(|error| core_error(error, text))?;
                verbosity.info(&text.message("tag-removed"));
            }
            2 => {
                let input = TagInput { id, tags: resolved };
                set_tags_fn(store, &input).map_err(|error| core_error(error, text))?;
                verbosity.info(&text.message("tag-set"));
            }
            _ => unreachable!(),
        }
    } else {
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
