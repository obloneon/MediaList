use comfy_table::{Cell, CellAlignment, Table};
use dialoguer::{Confirm, Input, Select};
use media_list_core::domain::TagResolution;
use media_list_core::domain::types::RatingDisplay;
use media_list_core::domain::{Entry, GroupEntry, MediaItem, MediaSpecifics, MediaType, Status};
use media_list_core::media_config::Criterion;
use media_list_core::ports::Confirmer;
use media_list_core::query::QueryResult;
use media_list_core::text::Text;
use std::io::IsTerminal;

/// Cli confirm.
pub struct CliConfirm {
    /// Lang.
    pub lang: String,
}

impl Confirmer for CliConfirm {
    fn confirm_delete(&self, entry: &Entry) -> Result<bool, String> {
        let text = Text::new(&self.lang);
        let title = match entry {
            Entry::MediaItem(item) => item.title.clone(),
            Entry::Group(group) => group.title.clone(),
        };
        let confirmed = Confirm::new()
            .with_prompt(text.message_with_args("confirm-delete", &[("title", &title)]))
            .default(true)
            .interact()
            .map_err(|error| error.to_string())?;
        Ok(confirmed)
    }
}

/// Cli renderer.
pub struct CliRenderer {
    /// Text.
    pub text: Text,
    /// Rating display mode.
    pub rating_display: RatingDisplay,
    /// Show children.
    pub show_children: bool,
}

impl CliRenderer {
    /// Render media item.
    pub fn render_media_item(&self, media_item: &MediaItem) {
        print_entry(media_item, &self.text, self.rating_display);
    }

    /// Render list.
    pub fn render_list(&self, results: &[QueryResult]) {
        print_results(results, &self.text, self.rating_display, self.show_children);
    }
}

/// Render a table of query results.
pub fn print_results(
    results: &[QueryResult],
    text: &Text,
    rating_display: RatingDisplay,
    show_children: bool,
) {
    let mut table = Table::new();
    table.set_header(vec![
        Cell::new(text.message("table-id")).set_alignment(CellAlignment::Center),
        Cell::new(text.message("table-title")),
        Cell::new(text.message("table-type")).set_alignment(CellAlignment::Center),
        Cell::new(text.message("table-status")).set_alignment(CellAlignment::Center),
        Cell::new(text.message("table-info")).set_alignment(CellAlignment::Center),
        Cell::new(text.message("table-score")).set_alignment(CellAlignment::Center),
    ]);

    for result in results {
        let child_refs: Vec<&MediaItem> = result.children.iter().collect();
        add_result_row(
            &mut table,
            &result.entry,
            text,
            0,
            &child_refs,
            rating_display,
            show_children,
        );
        if show_children {
            for child in &result.children {
                add_result_row(
                    &mut table,
                    &Entry::MediaItem(child.clone()),
                    text,
                    1,
                    &[],
                    rating_display,
                    show_children,
                );
            }
        }
    }

    println!("{table}");
}

fn add_result_row(
    table: &mut Table,
    entry: &Entry,
    text: &Text,
    indent: usize,
    children: &[&MediaItem],
    rating_display: RatingDisplay,
    show_children: bool,
) {
    let (id, media_type, status_str, title, release_year, info_str, score_str) = match entry {
        Entry::MediaItem(item) => {
            let info = info_string(item, text);
            let score = score_string(item, rating_display);
            let status_str = text.message(status_key(item.status));
            (
                item.id,
                item.media_type,
                status_str,
                item.title.clone(),
                item.release_year,
                info,
                score,
            )
        }
        Entry::Group(group) => {
            let info = group_info_string(group, children, text, show_children);
            let score = group_score_string(group, children, rating_display);
            let status_str = text.message("group-type");
            (
                group.id,
                group.media_type,
                status_str,
                group.title.clone(),
                None,
                info,
                score,
            )
        }
    };

    let indent_str = if indent > 0 {
        "  ".repeat(indent)
    } else {
        String::new()
    };
    let type_str = text.message(media_type_key(media_type));

    table.add_row(vec![
        Cell::new(id.to_string()).set_alignment(CellAlignment::Center),
        Cell::new(format!(
            "{indent_str}{title}{}",
            release_year_suffix(release_year)
        )),
        Cell::new(type_str).set_alignment(CellAlignment::Center),
        Cell::new(status_str).set_alignment(CellAlignment::Center),
        Cell::new(info_str).set_alignment(CellAlignment::Center),
        Cell::new(score_str).set_alignment(CellAlignment::Center),
    ]);
}

fn group_contains(count: usize, text: &Text) -> String {
    text.message_with_args("group-contains", &[("count", &count.to_string())])
}

fn group_info_string(
    group: &GroupEntry,
    children: &[&MediaItem],
    text: &Text,
    show_children: bool,
) -> String {
    if !show_children {
        return group_contains(children.len(), text);
    }
    match group.media_type {
        MediaType::Series => {
            let total_watched: u32 = children
                .iter()
                .filter_map(|item| match &item.specifics {
                    MediaSpecifics::Series { watched, .. } => Some(*watched),
                    _ => None,
                })
                .sum();
            let total_episodes: u32 = children
                .iter()
                .filter_map(|item: &&MediaItem| match &item.specifics {
                    MediaSpecifics::Series { total, .. } => *total,
                    _ => None,
                })
                .sum();
            if total_episodes > 0 {
                format!("{total_watched}/{total_episodes}")
            } else if total_watched > 0 {
                format!("{total_watched}/?")
            } else {
                String::new()
            }
        }
        MediaType::Book | MediaType::Comic => {
            let total_read: u32 = children
                .iter()
                .filter_map(|item| match &item.specifics {
                    MediaSpecifics::Book { read, .. } | MediaSpecifics::Comic { read, .. } => {
                        Some(*read)
                    }
                    _ => None,
                })
                .sum();
            let total_chapters: u32 = children
                .iter()
                .filter_map(|item: &&MediaItem| match &item.specifics {
                    MediaSpecifics::Book { total, .. } | MediaSpecifics::Comic { total, .. } => {
                        *total
                    }
                    _ => None,
                })
                .sum();
            if total_chapters > 0 {
                format!("{total_read}/{total_chapters}")
            } else if total_read > 0 {
                format!("{total_read}/?")
            } else {
                String::new()
            }
        }
        MediaType::Film => {
            let total_duration: u32 = children
                .iter()
                .filter_map(|item| match &item.specifics {
                    MediaSpecifics::Film { duration_min } => Some(*duration_min),
                    _ => None,
                })
                .sum();
            if total_duration > 0 {
                format!("{total_duration}min")
            } else {
                String::new()
            }
        }
        MediaType::VideoGame | MediaType::BoardGame => {
            let total_hours: f32 = children
                .iter()
                .filter_map(|item: &&MediaItem| match &item.specifics {
                    MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
                        Some(*hours)
                    }
                    _ => None,
                })
                .sum();
            if total_hours > 0.0 {
                format!("{total_hours:.1}{}", text.message("unit-hours"))
            } else {
                String::new()
            }
        }
    }
}

fn info_string(media_item: &MediaItem, text: &Text) -> String {
    match &media_item.specifics {
        MediaSpecifics::Series { watched, total, .. } => {
            if let Some(total_episodes) = total {
                format!("{watched}/{total_episodes}")
            } else {
                format!("{}/{}", watched, text.message("unit-unknown"))
            }
        }
        MediaSpecifics::Book { read, total } | MediaSpecifics::Comic { read, total } => {
            if let Some(total_chapters) = total {
                format!("{read}/{total_chapters}")
            } else {
                format!("{}/{}", read, text.message("unit-unknown"))
            }
        }
        MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
            format!("{}{}", hours, text.message("unit-hours"))
        }
        MediaSpecifics::Film { duration_min } => {
            format!("{}{}", duration_min, text.message("unit-minutes"))
        }
    }
}

/// Format a total score (0-100) for display.
/// Stars5 and Stars10 show one decimal for finer granularity in rankings.
fn format_total_score(score: f64, rating_display: RatingDisplay) -> String {
    if rating_display == RatingDisplay::Stars5 {
        format!("{:.1}/5", score / 20.0)
    } else {
        let rating = media_list_core::domain::Rating::new(score.round() as u8);
        rating.display(rating_display)
    }
}

fn score_string(media_item: &MediaItem, rating_display: RatingDisplay) -> String {
    media_list_core::scoring::total_score(&media_item.scores, media_item.media_type)
        .map_or_default(|score: f64| format_total_score(score, rating_display))
}

fn group_total_score(group: &GroupEntry, children: &[&MediaItem]) -> Option<f64> {
    if children.is_empty() {
        return None;
    }
    let scores = media_list_core::scoring::group_scores(
        &children
            .iter()
            .copied()
            .cloned()
            .collect::<Vec<MediaItem>>(),
    );
    media_list_core::scoring::total_score(&scores, group.media_type)
}

fn group_score_string(
    group: &GroupEntry,
    children: &[&MediaItem],
    rating_display: RatingDisplay,
) -> String {
    group_total_score(group, children)
        .map_or_default(|score| format_total_score(score, rating_display))
}

const DIVIDER_LEN: usize = 31;

fn divider() -> String {
    "-".repeat(DIVIDER_LEN)
}

fn title_divider() -> String {
    "=".repeat(DIVIDER_LEN)
}

fn format_progress(media_item: &MediaItem, text: &Text) -> String {
    match &media_item.specifics {
        MediaSpecifics::Film { duration_min } => {
            format!("{} {}", duration_min, text.message("unit-minutes"))
        }
        MediaSpecifics::Series { watched, total, .. } => {
            if let Some(total_episodes) = total {
                format!("{watched}/{total_episodes}")
            } else {
                format!("{}/{}", watched, text.message("unit-unknown"))
            }
        }
        MediaSpecifics::Book { read, total } | MediaSpecifics::Comic { read, total } => {
            if let Some(total_chapters) = total {
                format!("{read}/{total_chapters}")
            } else {
                format!("{}/{}", read, text.message("unit-unknown"))
            }
        }
        MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
            format!("{} {}", hours, text.message("unit-hours"))
        }
    }
}

fn release_year_suffix(release_year: Option<u16>) -> String {
    match release_year {
        Some(year) => format!(" ({year})"),
        None => String::new(),
    }
}

/// Print entry.
pub fn print_entry(media_item: &MediaItem, text: &Text, rating_display: RatingDisplay) {
    println!(
        "{}{}",
        media_item.title,
        release_year_suffix(media_item.release_year)
    );
    println!("{}", title_divider());

    let mut fields: Vec<(String, String)> = Vec::new();
    fields.push((
        text.message("field-type"),
        text.message(media_type_key(media_item.media_type)),
    ));
    fields.push((
        text.message("field-status"),
        text.message(status_key(media_item.status)),
    ));
    if let Some(date) = media_item.completed_date {
        fields.push((text.message("field-completed-date"), date.to_string()));
    }
    match media_item.media_type {
        MediaType::Film => {
            fields.push((
                text.message("field-runtime-minutes"),
                format_progress(media_item, text),
            ));
        }
        _ => {
            fields.push((
                text.message("field-progress"),
                format_progress(media_item, text),
            ));
        }
    }
    if let MediaSpecifics::Series {
        episode_duration_min: Some(minutes),
        ..
    } = &media_item.specifics
    {
        fields.push((
            text.message("field-episode-runtime-minutes"),
            format!("{minutes} {}", text.message("unit-minutes")),
        ));
    }
    if let Some(parent_id) = media_item.parent_id {
        fields.push((text.message("field-parent"), parent_id.to_string()));
    }

    let max_label = fields
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0);
    for (label, value) in &fields {
        println!(
            "{}:{}{}",
            label,
            " ".repeat(max_label - label.chars().count() + 1),
            value
        );
    }

    println!();

    println!("{}:", text.message("field-scores"));
    let mut score_fields: Vec<(String, String)> = Vec::new();
    if let Some(total) =
        media_list_core::scoring::total_score(&media_item.scores, media_item.media_type)
    {
        score_fields.push((
            text.message("field-total"),
            format_total_score(total, rating_display),
        ));
    }
    let criteria = [
        (Criterion::Concept, media_item.scores.concept),
        (Criterion::Composition, media_item.scores.composition),
        (Criterion::Presentation, media_item.scores.presentation),
        (Criterion::Polish, media_item.scores.polish),
        (Criterion::Personal, media_item.scores.personal),
    ];
    for (criterion, rating) in &criteria {
        if let Some(rating_value) = rating {
            score_fields.push((
                text.message(criterion.translation_key()),
                rating_value.display(rating_display),
            ));
        }
    }

    if score_fields.is_empty() {
        println!();
    } else {
        let max_score_label = score_fields
            .iter()
            .map(|(label, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        for (label, value) in &score_fields {
            println!(
                "  {}:{}{}",
                label,
                " ".repeat(max_score_label - label.chars().count() + 1),
                value
            );
        }
    }

    println!();

    if !media_item.tags.is_empty() {
        println!(
            "{}:  {}",
            text.message("field-tags"),
            media_item.tags.join(", ")
        );
    }

    if let Some(note) = &media_item.note {
        println!("{}:", text.message("field-note"));
        for line in note.lines() {
            println!("   {line}");
        }
    }
}

/// Print group.
pub fn print_group(
    group: &GroupEntry,
    children: &[&MediaItem],
    text: &Text,
    rating_display: RatingDisplay,
) {
    println!("{}", group.title);
    println!("{}", title_divider());

    let mut fields: Vec<(String, String)> = Vec::new();
    fields.push((
        text.message("field-type"),
        text.message(media_type_key(group.media_type)),
    ));
    fields.push((text.message("group-entries"), children.len().to_string()));

    let completed_count = children
        .iter()
        .filter(|item| item.status == Status::Completed)
        .count();

    if children.is_empty() {
        fields.push((text.message("field-progress"), "0/0".to_string()));
    } else {
        fields.push((
            text.message("field-progress"),
            format!("{}/{}", completed_count, children.len()),
        ));
    }

    if let Some(total_score) = group_total_score(group, children) {
        fields.push((
            text.message("group-total-score"),
            format_total_score(total_score, rating_display),
        ));
    }

    let max_label = fields
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0);
    for (label, value) in &fields {
        println!(
            "{}:{}{}",
            label,
            " ".repeat(max_label - label.chars().count() + 1),
            value
        );
    }

    println!();

    if children.is_empty() {
        return;
    }

    println!("{}", divider());

    for (index, child) in children.iter().enumerate() {
        if index > 0 {
            println!();
            println!("{}", divider());
        }

        println!(
            "> {}{}",
            child.title,
            release_year_suffix(child.release_year)
        );

        let mut fields: Vec<(String, String)> = Vec::new();
        fields.push((
            text.message("field-status"),
            text.message(status_key(child.status)),
        ));
        if let Some(date) = child.completed_date {
            fields.push((text.message("field-completed-date"), date.to_string()));
        }
        match child.media_type {
            MediaType::Film => {
                fields.push((
                    text.message("field-runtime-minutes"),
                    format_progress(child, text),
                ));
            }
            _ => {
                fields.push((text.message("field-progress"), format_progress(child, text)));
            }
        }

        let max_label = fields
            .iter()
            .map(|(label, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        for (label, value) in &fields {
            println!(
                "{}:{}{}",
                label,
                " ".repeat(max_label - label.chars().count() + 1),
                value
            );
        }

        println!();

        let mut score_fields: Vec<(String, String)> = Vec::new();
        if let Some(total) = media_list_core::scoring::total_score(&child.scores, child.media_type)
        {
            let rating = media_list_core::domain::Rating::new(total.round() as u8);
            score_fields.push((text.message("field-total"), rating.display(rating_display)));
        }
        let criteria = [
            (Criterion::Concept, child.scores.concept),
            (Criterion::Composition, child.scores.composition),
            (Criterion::Presentation, child.scores.presentation),
            (Criterion::Polish, child.scores.polish),
            (Criterion::Personal, child.scores.personal),
        ];
        for (criterion, rating) in &criteria {
            if let Some(rating_value) = rating {
                score_fields.push((
                    text.message(criterion.translation_key()),
                    rating_value.display(rating_display),
                ));
            }
        }

        if score_fields.is_empty() {
            println!();
        } else {
            let max_score_label = score_fields
                .iter()
                .map(|(label, _)| label.chars().count())
                .max()
                .unwrap_or(0);
            for (label, value) in &score_fields {
                println!(
                    "  {}:{}{}",
                    label,
                    " ".repeat(max_score_label - label.chars().count() + 1),
                    value
                );
            }
        }

        println!();

        if !child.tags.is_empty() {
            println!("{}:  {}", text.message("field-tags"), child.tags.join(", "));
        }
    }
}

const fn media_type_key(media_type: MediaType) -> &'static str {
    match media_type {
        MediaType::Film => "media-film",
        MediaType::Series => "media-series",
        MediaType::Book => "media-book",
        MediaType::Comic => "media-comic",
        MediaType::VideoGame => "media-video-game",
        MediaType::BoardGame => "media-board-game",
    }
}

const fn status_key(status: Status) -> &'static str {
    match status {
        Status::Started => "status-started",
        Status::Completed => "status-completed",
        Status::Dropped => "status-dropped",
        Status::Planned => "status-planned",
    }
}

/// Resolve a user-supplied tag string interactively against the registry.
pub fn resolve_tag_interactively(
    store: &impl media_list_core::ports::ListStore,
    input: &str,
    text: &Text,
) -> Result<String, String> {
    match media_list_core::application::resolve_tag(store, input)
        .map_err(|error| error.to_string())?
    {
        TagResolution::Exact(name) | TagResolution::New(name) => Ok(name),
        TagResolution::CloseMatch(suggested) => {
            let confirmed = Confirm::new()
                .with_prompt(text.message_with_args("did-you-mean", &[("name", &suggested)]))
                .default(true)
                .interact()
                .map_err(|error| error.to_string())?;
            if confirmed {
                Ok(suggested)
            } else {
                Ok(input.to_string())
            }
        }
    }
}

/// Get input from user interactively or return provided value.
pub fn get_input(text: &Text, key: &str, provided: Option<String>) -> Result<String, String> {
    if let Some(value) = provided
        && !value.trim().is_empty()
    {
        return Ok(value);
    }
    let input: String = Input::new()
        .with_prompt(text.message(key))
        .interact_text()
        .map_err(|error| error.to_string())?;
    if input.trim().is_empty() {
        return Err(text.message("error-empty-input"));
    }
    Ok(input)
}

/// Get optional input from user interactively or return provided value.
pub fn get_optional_input<T: std::str::FromStr>(
    text: &Text,
    key: &str,
    provided: Option<T>,
) -> Result<Option<T>, String> {
    if let Some(value) = provided {
        return Ok(Some(value));
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(None);
    }
    let input: String = Input::new()
        .with_prompt(text.message(key))
        .allow_empty(true)
        .interact_text()
        .map_err(|error| error.to_string())?;
    if input.trim().is_empty() {
        return Ok(None);
    }
    input
        .parse::<T>()
        .map(Some)
        .map_err(|_| text.message("error-invalid-input"))
}

/// Get optional input with a displayed default. An empty value returns the
/// default as `Some(default)`; `None` is only returned when no default applies.
pub fn get_optional_input_default<T: std::str::FromStr + ToString>(
    text: &Text,
    key: &str,
    provided: Option<T>,
    default: &T,
) -> Result<Option<T>, String> {
    if let Some(value) = provided {
        return Ok(Some(value));
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(None);
    }
    let input: String = Input::new()
        .with_prompt(text.message(key))
        .default(default.to_string())
        .allow_empty(true)
        .interact_text()
        .map_err(|error| error.to_string())?;
    if input.trim().is_empty() {
        return Ok(None);
    }
    input
        .parse::<T>()
        .map(Some)
        .map_err(|_| text.message("error-invalid-input"))
}

/// Get media type interactively or return provided value.
pub fn get_media_type(
    text: &Text,
    provided: Option<crate::cli::CliMediaType>,
) -> Result<MediaType, String> {
    if let Some(media_type) = provided {
        return Ok(media_type.into());
    }
    let options = [
        text.message("media-film"),
        text.message("media-series"),
        text.message("media-book"),
        text.message("media-comic"),
        text.message("media-video-game"),
        text.message("media-board-game"),
    ];
    let selection = Select::new()
        .with_prompt(text.message("prompt-media-type"))
        .items(&options)
        .default(0)
        .interact()
        .map_err(|error| error.to_string())?;
    Ok(match selection {
        0 => MediaType::Film,
        1 => MediaType::Series,
        2 => MediaType::Book,
        3 => MediaType::Comic,
        4 => MediaType::VideoGame,
        _ => MediaType::BoardGame,
    })
}

/// Get an optional media type without prompting; `None` means "keep current".
pub fn get_optional_media_type(provided: Option<crate::cli::CliMediaType>) -> Option<MediaType> {
    provided.map(Into::into)
}

/// Get status interactively or return provided value.
pub fn get_status(text: &Text, provided: Option<crate::cli::CliStatus>) -> Result<Status, String> {
    if let Some(status) = provided {
        return Ok(status.into());
    }
    let options = [
        text.message("status-started"),
        text.message("status-completed"),
        text.message("status-dropped"),
        text.message("status-planned"),
    ];
    let selection = Select::new()
        .with_prompt(text.message("prompt-status"))
        .items(&options)
        .default(0)
        .interact()
        .map_err(|error| error.to_string())?;
    Ok(match selection {
        0 => Status::Started,
        1 => Status::Completed,
        2 => Status::Dropped,
        _ => Status::Planned,
    })
}

/// Get optional status interactively.
pub fn get_optional_status(
    text: &Text,
    provided: Option<crate::cli::CliStatus>,
    current: Status,
) -> Result<Option<Status>, String> {
    if let Some(status) = provided {
        return Ok(Some(status.into()));
    }
    let input: String = Input::new()
        .with_prompt(text.message_with_args(
            "prompt-status-optional",
            &[("current", &text.message(status_key(current)))],
        ))
        .allow_empty(true)
        .interact_text()
        .map_err(|error| error.to_string())?;
    if input.trim().is_empty() {
        return Ok(None);
    }
    let status: crate::cli::CliStatus = input
        .parse()
        .map_err(|_| text.message("error-invalid-status"))?;
    Ok(Some(status.into()))
}
