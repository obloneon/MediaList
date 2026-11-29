use crate::AppError;
use crate::Verbosity;
use crate::adapters::{CliRenderer, print_group};
use crate::cli::{CliMediaType, CliStatus, ListDisplayMode, OutputFormat, SortKey};
use crate::storage_error;
use dialoguer::Select;
use media_list_core::application::search::search as search_fn;
use media_list_core::domain::Entry;
use media_list_core::domain::types::RatingDisplay;
use media_list_core::ports::ListStore;
use media_list_core::query::Filter;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;
use std::io::{IsTerminal, Write};

#[allow(clippy::too_many_arguments)]
pub fn list(
    store: &JsonFileStore,
    config: &media_list_core::config::Config,
    text: &Text,
    lang: &str,
    rating_display: RatingDisplay,
    verbosity: &Verbosity,
    media_type: Option<CliMediaType>,
    status: Option<CliStatus>,
    search: Option<String>,
    tag: Vec<String>,
    list_display_mode: Option<ListDisplayMode>,
    sort: SortKey,
    format: Option<OutputFormat>,
    all: bool,
    first: Option<usize>,
) -> Result<(), AppError> {
    let list_display_mode: media_list_core::query::ListDisplayMode =
        list_display_mode.map_or_else(|| config.list_display_mode(), std::convert::Into::into);
    let filter = Filter {
        media_type: media_type.map(std::convert::Into::into),
        status: status.map(std::convert::Into::into),
        search_text: search,
        tags: if tag.is_empty() { None } else { Some(tag) },
    };

    let list = store.load().map_err(storage_error)?;
    let mut results = media_list_core::query::query(&list, &filter, list_display_mode, sort.into());

    if let Some(limit) = first {
        results.truncate(limit);
    }

    verbosity.verbose(&format!(
        "Loaded {} entries, {} match filters",
        list.entries.len(),
        results.len()
    ));

    if matches!(format, Some(OutputFormat::Json)) {
        if !matches!(
            list_display_mode,
            media_list_core::query::ListDisplayMode::All
        ) {
            for result in &mut results {
                result.children.clear();
            }
        }
        let json = serde_json::to_string_pretty(&results).map_err(|error| error.to_string())?;
        println!("{json}");
    } else {
        let page_size = config.list_page_size();
        let renderer = CliRenderer {
            text: Text::new(lang),
            rating_display,
            show_children: matches!(
                list_display_mode,
                media_list_core::query::ListDisplayMode::All
            ),
        };
        if all || !std::io::stdin().is_terminal() || results.len() <= page_size {
            renderer.render_list(&results);
        } else {
            let mut shown = 0;
            loop {
                let end = (shown + page_size).min(results.len());
                renderer.render_list(&results[shown..end]);
                shown = end;
                if shown >= results.len() {
                    break;
                }
                print!("{}", text.message("prompt-show-more"));
                std::io::stdout().flush().ok();
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).ok();
                if !input.trim().eq_ignore_ascii_case("y") {
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Search.
pub fn search(
    store: &JsonFileStore,
    text: &Text,
    lang: &str,
    rating_display: RatingDisplay,
    verbosity: &Verbosity,
    query: &str,
    first_match: bool,
) -> Result<(), AppError> {
    let list = store.load().map_err(storage_error)?;
    let output = search_fn(&list, query);

    match output.entries.len() {
        0 => {
            verbosity.info(&text.message("search-no-matches"));
        }
        1 => {
            let result = &output.entries[0];
            match &result.entry {
                Entry::MediaItem(item) => {
                    let renderer = CliRenderer {
                        text: Text::new(lang),
                        rating_display,
                        show_children: false,
                    };
                    renderer.render_media_item(item);
                }
                Entry::Group(group) => {
                    let children = result
                        .children
                        .iter()
                        .collect::<Vec<&media_list_core::domain::MediaItem>>();
                    print_group(group, &children, text, rating_display);
                }
            }
        }
        _ => {
            let labels: Vec<String> = output
                .entries
                .iter()
                .map(|result| match &result.entry {
                    Entry::MediaItem(item) => {
                        let type_str = text.message(crate::media_type_key(item.media_type));
                        format!("{} [{}]", item.title, type_str)
                    }
                    Entry::Group(group) => {
                        let type_str = text.message(crate::media_type_key(group.media_type));
                        format!("{} [{}] (group)", group.title, type_str)
                    }
                })
                .collect();

            let selection = if first_match {
                0
            } else if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                return Err(crate::commands::app_message(
                    text,
                    "error-noninteractive-selection",
                ));
            } else {
                Select::new()
                    .with_prompt(text.message("search-prompt"))
                    .items(&labels)
                    .default(0)
                    .interact()
                    .map_err(|error| error.to_string())?
            };

            let result = &output.entries[selection];
            match &result.entry {
                Entry::MediaItem(item) => {
                    let renderer = CliRenderer {
                        text: Text::new(lang),
                        rating_display,
                        show_children: false,
                    };
                    renderer.render_media_item(item);
                }
                Entry::Group(group) => {
                    let children = result
                        .children
                        .iter()
                        .collect::<Vec<&media_list_core::domain::MediaItem>>();
                    print_group(group, &children, text, rating_display);
                }
            }
        }
    }
    Ok(())
}
