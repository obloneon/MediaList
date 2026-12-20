use super::app_message_args;
use crate::AppError;
use crate::cli::{CliMediaType, CliStatus, ExportFormat};
use crate::{Verbosity, core_error, storage_error};
use media_list_core::application::add_media_item::AddMediaItemInput;
use media_list_core::application::import_media_items::{
    GroupImportInput, ImportEntryInput, import_entries as import_entries_fn,
};
use media_list_core::domain::Entry;
use media_list_core::ports::ListStore;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;
use std::io;

/// Import.
pub fn import(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    path: &str,
) -> Result<(), AppError> {
    #[derive(serde::Deserialize)]
    struct ImportLine {
        title: String,
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        id: Option<u32>,
        #[serde(default)]
        media_type: Option<String>,
        #[serde(default)]
        status: Option<String>,
        #[serde(default)]
        release_year: Option<u16>,
        #[serde(default)]
        note: Option<String>,
        #[serde(default, alias = "tags")]
        tag: Vec<String>,
        #[serde(default)]
        parent_id: Option<u32>,
        #[serde(default)]
        specifics: Option<media_list_core::domain::MediaSpecifics>,
        #[serde(default)]
        scores: Option<media_list_core::domain::Scores>,
        #[serde(default)]
        completed_date: Option<time::Date>,
    }

    let content: String = if path == "-" {
        io::read_to_string(&mut io::stdin()).map_err(|error| error.to_string())?
    } else {
        std::fs::read_to_string(path).map_err(|error| error.to_string())?
    };

    let total_lines = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    let progress_bar = if !verbosity.quiet && total_lines > 0 {
        let progress_bar = indicatif::ProgressBar::new(total_lines as u64);
        progress_bar.set_style(
            indicatif::ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}",
                )
                .unwrap()
                .progress_chars("#>-"),
        );
        progress_bar.set_message(text.message("import-progress"));
        Some(progress_bar)
    } else {
        None
    };

    let mut entries: Vec<ImportEntryInput> = Vec::new();
    let mut input_lines = Vec::new();
    let mut error_count = 0u32;

    for (line_number, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(progress_bar) = &progress_bar {
            progress_bar.inc(1);
        }

        let line_number = (line_number + 1) as u32;
        let import_line: ImportLine = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(error) => {
                eprintln!(
                    "{}: line {}: {}",
                    text.message("import-error-json"),
                    line_number,
                    error
                );
                error_count += 1;
                continue;
            }
        };

        let is_group = import_line.kind.as_deref() == Some("group");
        let media_type: CliMediaType = match import_line
            .media_type
            .as_deref()
            .unwrap_or_default()
            .parse()
        {
            Ok(media_type) => media_type,
            Err(error) => {
                eprintln!(
                    "{}: line {}: {}",
                    text.message("import-error-media-type"),
                    line_number,
                    error
                );
                error_count += 1;
                continue;
            }
        };

        if is_group {
            entries.push(ImportEntryInput::Group(GroupImportInput {
                id: import_line.id,
                title: import_line.title,
                media_type: media_type.into(),
                note: import_line.note,
            }));
            input_lines.push(line_number);
            continue;
        }

        let status: CliStatus = match import_line.status.as_deref().unwrap_or_default().parse() {
            Ok(status) => status,
            Err(error) => {
                eprintln!(
                    "{}: line {}: {}",
                    text.message("import-error-status"),
                    line_number,
                    error
                );
                error_count += 1;
                continue;
            }
        };

        entries.push(ImportEntryInput::MediaItem(AddMediaItemInput {
            title: import_line.title,
            media_type: media_type.into(),
            status: status.into(),
            release_year: import_line.release_year,
            note: import_line.note,
            tags: import_line.tag,
            parent_id: import_line.parent_id,
            episode_runtime: None,
            runtime: None,
            playtime: None,
            total: None,
            value: None,
            specifics: import_line.specifics,
            scores: import_line.scores,
            completed_date: import_line.completed_date,
        }));
        input_lines.push(line_number);
    }

    let output = import_entries_fn(store, &entries).map_err(|error| core_error(error, text))?;
    for (id, title) in &output.imported {
        verbosity.info(&format!(
            "{}: {} (ID {})",
            text.message("import-imported"),
            title,
            id
        ));
    }
    for error in output.errors {
        let line_number = input_lines.get(error.index).copied().unwrap_or_default();
        eprintln!(
            "{}: line {}: {}",
            text.message("import-error"),
            line_number,
            core_error(error.error, text)
        );
        error_count += 1;
    }
    let success_count = output.imported.len() as u32;

    if let Some(bar) = progress_bar {
        bar.finish_with_message("Import complete");
    }

    verbosity.info(&format!(
        "{}: {} success, {} failed",
        text.message("import-summary"),
        success_count,
        error_count
    ));

    if error_count > 0 {
        return Err(app_message_args(
            text,
            "import-some-failed",
            &[
                ("success", &success_count.to_string()),
                ("errors", &error_count.to_string()),
            ],
        ));
    }

    Ok(())
}

/// Export.
pub fn export(
    store: &JsonFileStore,
    text: &Text,
    verbosity: &Verbosity,
    format: ExportFormat,
    output: Option<String>,
    completed_only: bool,
) -> Result<(), AppError> {
    let list = store.load().map_err(storage_error)?;
    let entries: Vec<&Entry> = list
        .entries
        .iter()
        .filter(|entry| {
            if !completed_only {
                return true;
            }
            match entry {
                Entry::MediaItem(media_item) => {
                    media_item.status == media_list_core::domain::Status::Completed
                }
                Entry::Group(group) => list.entries.iter().any(|candidate| {
                    matches!(
                        candidate,
                        Entry::MediaItem(media_item)
                            if media_item.parent_id == Some(group.id)
                                && media_item.status
                                    == media_list_core::domain::Status::Completed
                    )
                }),
            }
        })
        .collect();
    let mut buffer = String::new();
    match format {
        ExportFormat::Jsonl => {
            for entry in &entries {
                if let Entry::Group(group) = entry {
                    let value = serde_json::json!({
                        "kind": "group",
                        "id": group.id,
                        "title": group.title,
                        "media_type": group.media_type,
                        "note": group.note,
                    });
                    buffer.push_str(
                        &serde_json::to_string(&value).map_err(|error| error.to_string())?,
                    );
                    buffer.push('\n');
                }
            }
            for entry in &entries {
                if let Entry::MediaItem(media_item) = entry {
                    let mut value =
                        serde_json::to_value(media_item).map_err(|error| error.to_string())?;
                    value["kind"] = serde_json::Value::String("item".to_string());
                    value["id"] = serde_json::Value::from(media_item.id);
                    buffer.push_str(
                        &serde_json::to_string(&value).map_err(|error| error.to_string())?,
                    );
                    buffer.push('\n');
                }
            }
        }
        ExportFormat::Csv => {
            buffer.push_str("id,title,media_type,status,score\n");
            for entry in &entries {
                if let Entry::MediaItem(media_item) = entry {
                    let score = media_list_core::scoring::total_score(
                        &media_item.scores,
                        media_item.media_type,
                    )
                    .map_or_default(|score| format!("{score:.1}"));
                    buffer.push_str(&format!(
                        "{},{},{},{},{}\n",
                        media_item.id,
                        csv_escape(&media_item.title),
                        format!("{:?}", media_item.media_type),
                        format!("{:?}", media_item.status),
                        score
                    ));
                }
            }
        }
        ExportFormat::Markdown => {
            buffer.push_str("# List\n\n");
            buffer.push_str("| ID | Title | Type | Status | Score |\n");
            buffer.push_str("|---|---|---|---|---|\n");
            for entry in &entries {
                if let Entry::MediaItem(media_item) = entry {
                    let score = media_list_core::scoring::total_score(
                        &media_item.scores,
                        media_item.media_type,
                    )
                    .map_or_default(|score| format!("{score:.1}"));
                    buffer.push_str(&format!(
                        "| {} | {} | {} | {} | {} |\n",
                        media_item.id,
                        markdown_escape(&media_item.title),
                        format!("{:?}", media_item.media_type),
                        format!("{:?}", media_item.status),
                        score
                    ));
                }
            }
            buffer.push_str("\n# Details\n\n");
            for entry in &entries {
                if let Entry::MediaItem(media_item) = entry {
                    buffer.push_str(&format!("## {}\n\n", markdown_escape(&media_item.title)));
                    buffer.push_str("| Field | Value |\n");
                    buffer.push_str("|---|---|\n");
                    buffer.push_str(&format!("| Status | {:?} |\n", media_item.status));
                    if let Some(date) = media_item.completed_date {
                        buffer.push_str(&format!("| Completed Date | {date} |\n"));
                    }
                    if let Some(year) = media_item.release_year {
                        buffer.push_str(&format!("| Release Year | {year} |\n"));
                    }
                    buffer.push_str(&format!(
                        "| Progress | {} |\n",
                        match &media_item.specifics {
                            media_list_core::domain::MediaSpecifics::Film { duration_min } =>
                                format!("{duration_min} min"),
                            media_list_core::domain::MediaSpecifics::Series {
                                watched,
                                total,
                                ..
                            } => {
                                if let Some(total_value) = total {
                                    format!("{watched}/{total_value}")
                                } else {
                                    format!("{watched}/?")
                                }
                            }
                            media_list_core::domain::MediaSpecifics::Book { read, total }
                            | media_list_core::domain::MediaSpecifics::Comic { read, total } => {
                                if let Some(total_value) = total {
                                    format!("{read}/{total_value}")
                                } else {
                                    format!("{read}/?")
                                }
                            }
                            media_list_core::domain::MediaSpecifics::VideoGame { hours }
                            | media_list_core::domain::MediaSpecifics::BoardGame { hours } => {
                                format!("{hours:.1} h")
                            }
                        }
                    ));
                    if let Some(parent_id) = media_item.parent_id {
                        buffer.push_str(&format!("| Parent ID | {parent_id} |\n"));
                    }
                    if let Some(total) = media_list_core::scoring::total_score(
                        &media_item.scores,
                        media_item.media_type,
                    ) {
                        buffer.push_str(&format!("| Total Score | {total:.1} |\n"));
                    }
                    if let Some(concept) = media_item.scores.concept {
                        buffer.push_str(&format!("| Concept | {} |\n", concept.value()));
                    }
                    if let Some(composition) = media_item.scores.composition {
                        buffer.push_str(&format!("| Composition | {} |\n", composition.value()));
                    }
                    if let Some(presentation) = media_item.scores.presentation {
                        buffer.push_str(&format!("| Presentation | {} |\n", presentation.value()));
                    }
                    if let Some(personal) = media_item.scores.personal {
                        buffer.push_str(&format!("| Personal | {} |\n", personal.value()));
                    }
                    if !media_item.tags.is_empty() {
                        buffer.push_str(&format!("| Tags | {} |\n", media_item.tags.join(", ")));
                    }
                    buffer.push('\n');
                    if let Some(note) = &media_item.note {
                        buffer.push_str("### Note\n\n");
                        buffer.push_str(note);
                        buffer.push_str("\n\n");
                    }
                }
            }
        }
    }
    if let Some(path) = output {
        std::fs::write(&path, &buffer).map_err(|error| error.to_string())?;
        let message = text.message_with_args("exported-to", &[("path", &path)]);
        verbosity.info(&message);
    } else {
        print!("{buffer}");
    }
    Ok(())
}

fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn markdown_escape(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', "<br>")
}
