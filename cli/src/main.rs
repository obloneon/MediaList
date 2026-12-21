// Accepted pedantic/nursery lints (documented, intentional):
// - option_if_let_else, similar_names: subjective style.
// - format_push_string, format_in_format_args: string-building style.
// - cast_*: display/aggregation math uses small, clamped values, so casts are intentional.
// - too_many_lines: the command dispatch is intentionally a single match; splitting is a separate refactor.
//! Command-line frontend for `MediaList`.

#![allow(
    clippy::option_if_let_else,
    clippy::similar_names,
    clippy::enum_variant_names,
    clippy::format_push_string,
    clippy::format_in_format_args,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::too_many_lines
)]

fn stdout_write(result: std::io::Result<()>) {
    if let Err(error) = result {
        if error.kind() == std::io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
        panic!("failed writing to stdout: {error}");
    }
}

macro_rules! print {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut output = stdout.lock();
        crate::stdout_write(write!(output, $($arg)*).and_then(|()| output.flush()));
    }};
}

macro_rules! println {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut output = stdout.lock();
        crate::stdout_write(writeln!(output, $($arg)*).and_then(|()| output.flush()));
    }};
}

mod adapters;
mod cli;
mod commands;
mod editor;

use clap::Parser;

use dialoguer::{Input, Select};

use media_list_core::config::Config;
use media_list_core::domain::types::RatingDisplay;
use media_list_core::domain::{MediaItem, MediaSpecifics};
use media_list_core::error::CoreError;

use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;
use std::io::IsTerminal;
use std::path::PathBuf;

struct Verbosity {
    quiet: bool,
    verbose: bool,
}

enum AppError {
    Core(CoreError),
    Localized {
        key: String,
        args: Vec<(String, String)>,
    },
    Storage(media_list_core::StorageError),
}

impl From<CoreError> for AppError {
    fn from(error: CoreError) -> Self {
        Self::Core(error)
    }
}

impl From<String> for AppError {
    fn from(detail: String) -> Self {
        Self::Localized {
            key: "error-utility".to_string(),
            args: vec![("detail".to_string(), detail)],
        }
    }
}

impl AppError {
    fn message(self, text: &Text) -> String {
        match self {
            Self::Core(error) => core_error(error, text),
            Self::Localized { key, args } => {
                let args = args
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str()))
                    .collect::<Vec<_>>();
                text.message_with_args(&key, &args)
            }
            Self::Storage(error) => core_error(CoreError::Storage(error), text),
        }
    }
}

impl Verbosity {
    fn info(&self, msg: &str) {
        if !self.quiet {
            println!("{msg}");
        }
    }

    fn verbose(&self, msg: &str) {
        if self.verbose {
            eprintln!("{msg}");
        }
    }
}

use crate::adapters::CliConfirm;
use crate::cli::{Cli, Commands};

/// Format a storage error, adding a recovery hint for I/O failures so a
/// misconfigured `data-file` path is not a dead end.
const fn storage_error(error: media_list_core::StorageError) -> AppError {
    AppError::Storage(error)
}

/// Format a core error in the selected language, adding a recovery hint for
/// storage I/O failures.
fn core_error(error: CoreError, text: &Text) -> String {
    match error {
        CoreError::Storage(storage_err @ media_list_core::StorageError::Io { .. }) => {
            format!(
                "{}\n\n{}",
                text.storage_error(&storage_err),
                text.message("error-storage-hint")
            )
        }
        CoreError::Storage(storage_err) => text.storage_error(&storage_err),
        CoreError::Validation(errors) => {
            let details = errors
                .iter()
                .map(|error| text.validation_error(error))
                .collect::<Vec<_>>()
                .join("\n");
            format!("{}\n{details}", text.message("storage-validation-error"))
        }
        CoreError::SpecificFieldMismatch { field, media_type } => {
            let field = specific_field_key(field);
            let media_type = text.message(media_type_key(media_type));
            text.message_with_args(
                "error-specific-field-mismatch",
                &[("field", field), ("media_type", &media_type)],
            )
        }
        CoreError::ProgressNotSupported { media_type } => {
            let media_type = text.message(media_type_key(media_type));
            text.message_with_args(
                "error-progress-not-supported",
                &[("media_type", &media_type)],
            )
        }
        CoreError::DuplicateImportGroupId { id } => {
            text.message_with_args("error-duplicate-group-id", &[("id", &id.to_string())])
        }
        CoreError::ConfigLoad { path, detail } => text.message_with_args(
            "error-config-load",
            &[("path", &path.display().to_string()), ("detail", &detail)],
        ),
        CoreError::ConfigSave { path, source } => text.message_with_args(
            "error-config-save",
            &[
                ("path", &path.display().to_string()),
                ("detail", &source.to_string()),
            ],
        ),
        CoreError::ConfigPath { source } => {
            text.message_with_args("error-config-path", &[("detail", &source.to_string())])
        }
        CoreError::NotFound { id } => {
            text.message_with_args("error-entry-not-found", &[("id", &id.to_string())])
        }
        CoreError::NotAMediaItem { id } => {
            text.message_with_args("error-not-a-media-item", &[("id", &id.to_string())])
        }
        CoreError::NotAGroup { id } => {
            text.message_with_args("error-not-a-group", &[("id", &id.to_string())])
        }
        CoreError::UnsupportedProgress { id } => {
            text.message_with_args("error-unsupported-progress", &[("id", &id.to_string())])
        }
        CoreError::NoProgressToIncrement { id } => {
            text.message_with_args("error-no-progress", &[("id", &id.to_string())])
        }
        CoreError::NoEligibleEntries => text.message("error-no-eligible-entries"),
        CoreError::GroupHasChildren { id } => {
            text.message_with_args("error-group-has-children", &[("id", &id.to_string())])
        }
        CoreError::SameMediaType { id } => {
            text.message_with_args("error-same-media-type", &[("id", &id.to_string())])
        }
        CoreError::MediaTypeImmutable => text.message("error-media-type-immutable"),
        CoreError::GroupNotEmpty { id } => {
            text.message_with_args("error-group-not-empty", &[("id", &id.to_string())])
        }
        CoreError::DeleteDeclined { .. } => text.message("delete-declined"),
        CoreError::Confirmation(detail) => {
            text.message_with_args("error-confirmation", &[("detail", detail.as_str())])
        }
        CoreError::IdExhausted => text.message("error-id-exhausted"),
        CoreError::InvalidConfigValue { reason, .. } => text.message(&reason),
    }
}

/// Resolve the data file to use, prompting once on first run if needed.
///
/// Priority: configured path, then `media_list.json` in the current directory,
/// then an interactive prompt (persisted to config). Non-interactive shells
/// fall back to the current-directory default.
fn resolve_store(config: &mut Config, text: &Text) -> Result<JsonFileStore, AppError> {
    if let Some(path) = config.data_file() {
        return Ok(JsonFileStore::with_path(path));
    }

    let default_path = PathBuf::from("media_list.json");
    if default_path.exists() {
        return Ok(JsonFileStore::new());
    }

    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Ok(JsonFileStore::new());
    }

    let options = ["Current directory (./media_list.json)", "Enter a path…"];
    let selection = Select::new()
        .with_prompt(text.message("prompt-data-file"))
        .items(options)
        .default(0)
        .interact()
        .map_err(|error| AppError::Localized {
            key: "error-utility".to_string(),
            args: vec![("detail".to_string(), error.to_string())],
        })?;

    let chosen = if selection == 0 {
        default_path
    } else {
        let input: String = Input::new()
            .with_prompt(text.message("prompt-data-file-path"))
            .interact_text()
            .map_err(|error| AppError::Localized {
                key: "error-utility".to_string(),
                args: vec![("detail".to_string(), error.to_string())],
            })?;
        PathBuf::from(input)
    };

    let resolved =
        media_list_core::application::config::resolve_data_file(&chosen.to_string_lossy())
            .map_err(|error| core_error(error, text))?;

    config.data_file = Some(resolved.clone());
    config.save().map_err(|source| {
        AppError::Core(CoreError::ConfigSave {
            path: Config::path(),
            source,
        })
    })?;

    Ok(JsonFileStore::with_path(resolved))
}

/// Sort key for localized media-type labels; games group under "game".
fn type_sort_key(label: &str) -> String {
    let lower = label.to_lowercase();
    if lower.contains("game") || lower.contains("spiel") {
        "game".to_string()
    } else {
        lower
    }
}

const fn exit_code(error: &AppError) -> i32 {
    match error {
        AppError::Localized { .. } => 1,
        AppError::Core(
            CoreError::SpecificFieldMismatch { .. }
            | CoreError::ProgressNotSupported { .. }
            | CoreError::DuplicateImportGroupId { .. }
            | CoreError::Validation(_)
            | CoreError::InvalidConfigValue { .. },
        ) => 2,
        AppError::Storage(_)
        | AppError::Core(
            CoreError::Storage(_)
            | CoreError::Confirmation(_)
            | CoreError::ConfigLoad { .. }
            | CoreError::ConfigSave { .. }
            | CoreError::ConfigPath { .. },
        ) => 4,
        AppError::Core(
            CoreError::NotFound { .. }
            | CoreError::NotAMediaItem { .. }
            | CoreError::NotAGroup { .. }
            | CoreError::UnsupportedProgress { .. }
            | CoreError::NoProgressToIncrement { .. }
            | CoreError::NoEligibleEntries
            | CoreError::GroupHasChildren { .. }
            | CoreError::SameMediaType { .. }
            | CoreError::MediaTypeImmutable
            | CoreError::GroupNotEmpty { .. }
            | CoreError::DeleteDeclined { .. }
            | CoreError::IdExhausted,
        ) => 3,
    }
}

fn main() {
    let cli = Cli::parse();
    if let Err(error) = run(cli.clone()) {
        let language = cli.lang.map_or_else(
            || {
                media_list_core::config::Config::load().map_or_else(
                    |_| "en-US".to_string(),
                    |config| {
                        config
                            .language
                            .map_or_else(|| "en-US".to_string(), |language| language.to_string())
                    },
                )
            },
            std::convert::Into::into,
        );
        let text = media_list_core::text::Text::new(&language);
        let code = exit_code(&error);
        eprintln!(
            "{}",
            text.message_with_args("error-prefix", &[("message", &error.message(&text))])
        );
        std::process::exit(code);
    }
}

fn run(cli: Cli) -> Result<(), AppError> {
    run_inner(cli)
}

fn run_inner(cli: Cli) -> Result<(), AppError> {
    let command = cli
        .command
        .ok_or_else(|| "A subcommand is required. Use --help for usage.".to_string())?;

    let mut config = Config::load().map_err(|detail| CoreError::ConfigLoad {
        path: Config::path(),
        detail,
    })?;

    let verbosity = Verbosity {
        quiet: cli.quiet,
        verbose: cli.verbose,
    };

    let lang: String = match cli.lang {
        Some(lang) => lang.into(),
        None => config
            .language
            .map_or_else(|| "en-US".to_string(), |language| language.to_string()),
    };
    let text = Text::new(&lang);

    let rating_display = match cli.rating_mode {
        Some(rating_mode) => rating_mode.into(),
        None => config.rating_display,
    };

    verbosity.verbose(&format!("Config: {}", Config::path().display()));
    verbosity.verbose(&format!("Language: {lang}"));
    verbosity.verbose(&format!("Rating display: {rating_display:?}"));

    if !command.requires_store() {
        return run_metadata_command(command, &text, &verbosity);
    }

    let store = resolve_store(&mut config, &text)?;
    let confirmer = CliConfirm { lang: lang.clone() };

    run_store_command(
        command,
        &store,
        &confirmer,
        &config,
        &text,
        &lang,
        rating_display,
        &verbosity,
    )
}

fn run_metadata_command(
    command: Commands,
    text: &Text,
    verbosity: &Verbosity,
) -> Result<(), AppError> {
    match command {
        Commands::Config { action } => commands::config(&action, text, verbosity),
        Commands::Completions { shell } => {
            commands::completions(shell);
            Ok(())
        }
        _ => unreachable!("metadata command requires a store"),
    }
}

#[allow(clippy::needless_borrow, clippy::too_many_arguments)]
fn run_store_command(
    command: Commands,
    store: &JsonFileStore,
    confirmer: &CliConfirm,
    config: &Config,
    text: &Text,
    lang: &str,
    rating_display: RatingDisplay,
    verbosity: &Verbosity,
) -> Result<(), AppError> {
    let result: Result<(), AppError> = match command {
        Commands::Add {
            title,
            media_type,
            status,
            release_year,
            episode_runtime,
            runtime,
            playtime,
            total,
            value,
            parent_id,
            note,
            editor,
            editor_command,
            tag,
        } => Ok(commands::add(
            &store,
            &text,
            &lang,
            &verbosity,
            title,
            media_type,
            status,
            release_year,
            episode_runtime,
            runtime,
            playtime,
            total,
            value,
            parent_id,
            note.as_ref(),
            editor,
            editor_command,
            &tag,
        )?),
        Commands::NewGroup {
            title,
            media_type,
            note,
            children,
        } => Ok(commands::new_group(
            &store, &text, &verbosity, title, media_type, note, &children,
        )?),

        Commands::JoinGroup { id, group_id } => Ok(commands::join_group(
            &store, &text, &verbosity, id, group_id,
        )?),

        Commands::LeaveGroup { id } => Ok(commands::leave_group(&store, &text, &verbosity, id)?),

        Commands::List {
            media_type,
            status,
            search,
            tag,
            list_display_mode,
            sort,
            format,
            all,
            first,
        } => Ok(commands::list(
            &store,
            &config,
            &text,
            &lang,
            rating_display,
            &verbosity,
            media_type,
            status,
            search,
            tag,
            list_display_mode,
            sort,
            format,
            all,
            first,
        )?),

        Commands::Show { id } => Ok(commands::show(&store, &text, &lang, rating_display, id)?),

        Commands::Update {
            id,
            title,
            media_type,
            status,
            release_year,
            episode_runtime,
            runtime,
            playtime,
            progress,
            progress_total,
            note,
            editor,
            editor_command,
            skip_confirm,
            parent_id,
            clear,
        } => Ok(commands::update(
            &store,
            &text,
            &lang,
            &verbosity,
            id,
            title,
            media_type,
            status,
            release_year,
            episode_runtime,
            runtime,
            playtime,
            progress,
            progress_total,
            note.as_ref(),
            editor,
            editor_command,
            skip_confirm,
            parent_id,
            &clear,
        )?),

        Commands::Rebuild { id, media_type } => Ok(commands::rebuild(
            &store, &text, &verbosity, id, media_type,
        )?),

        Commands::Rate {
            id,
            concept,
            composition,
            presentation,
            polish,
            personal,
        } => Ok(commands::rate(
            &store,
            &text,
            &verbosity,
            rating_display,
            id,
            concept,
            composition,
            presentation,
            polish,
            personal,
        )?),

        Commands::Increment {
            status,
            media_type,
            tag,
            id,
            amount,
            first_match,
        } => Ok(commands::increment(
            &store,
            &config,
            &text,
            &verbosity,
            status,
            media_type,
            tag,
            id,
            amount,
            first_match,
        )?),

        Commands::Delete { id, skip_confirm } => Ok(commands::delete(
            &store,
            &confirmer,
            &text,
            &verbosity,
            id,
            skip_confirm,
        )?),

        Commands::Search { query, first_match } => Ok(commands::search(
            &store,
            &text,
            &lang,
            rating_display,
            &verbosity,
            &query,
            first_match,
        )?),

        Commands::Tag {
            id,
            add,
            remove,
            set,
        } => Ok(commands::tag(
            &store, &text, &verbosity, id, &add, &remove, &set,
        )?),

        Commands::Tags => Ok(commands::tags(&store, &text, &verbosity)?),

        Commands::Stats => Ok(commands::stats(&store, &text)?),

        Commands::Export {
            format,
            output,
            completed_only,
        } => Ok(commands::export(
            &store,
            &text,
            &verbosity,
            format,
            output,
            completed_only,
        )?),

        Commands::Import { path } => Ok(commands::import(&store, &text, &verbosity, &path)?),

        Commands::Config { .. } | Commands::Completions { .. } => {
            unreachable!("metadata command handled separately")
        }
    };

    result
}

const fn media_type_key(media_type: media_list_core::domain::MediaType) -> &'static str {
    match media_type {
        media_list_core::domain::MediaType::Film => "media-film",
        media_list_core::domain::MediaType::Series => "media-series",
        media_list_core::domain::MediaType::Book => "media-book",
        media_list_core::domain::MediaType::Comic => "media-comic",
        media_list_core::domain::MediaType::VideoGame => "media-video-game",
        media_list_core::domain::MediaType::BoardGame => "media-board-game",
    }
}

const fn specific_field_key(field: media_list_core::error::SpecificField) -> &'static str {
    match field {
        media_list_core::error::SpecificField::EpisodeRuntime => "field-episode-runtime",
        media_list_core::error::SpecificField::Runtime => "field-runtime",
        media_list_core::error::SpecificField::Playtime => "field-playtime",
        media_list_core::error::SpecificField::Total => "field-total",
        media_list_core::error::SpecificField::Value => "field-value",
    }
}

const fn status_key(status: media_list_core::domain::Status) -> &'static str {
    match status {
        media_list_core::domain::Status::Started => "status-started",
        media_list_core::domain::Status::Completed => "status-completed",
        media_list_core::domain::Status::Dropped => "status-dropped",
        media_list_core::domain::Status::Planned => "status-planned",
    }
}

fn info_string(media_item: &MediaItem, _text: &Text) -> String {
    match &media_item.specifics {
        MediaSpecifics::Series { watched, total, .. } => {
            if let Some(total_value) = total {
                format!("{watched}/{total_value}")
            } else {
                format!("{watched}/?")
            }
        }
        MediaSpecifics::Book { read, total } | MediaSpecifics::Comic { read, total } => {
            if let Some(total_value) = total {
                format!("{read}/{total_value}")
            } else {
                format!("{read}/?")
            }
        }
        MediaSpecifics::VideoGame { hours } | MediaSpecifics::BoardGame { hours } => {
            format!("{hours}h")
        }
        MediaSpecifics::Film { duration_min } => {
            format!("{duration_min}min")
        }
    }
}
