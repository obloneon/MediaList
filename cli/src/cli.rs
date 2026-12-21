use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use media_list_core::domain::types::RatingDisplay;
use media_list_core::domain::{MediaType, Status};

#[derive(Parser, Clone, Debug)]
#[command(
    name = "medialist cli",
    version,
    about = "Media list management",
    after_help = "\nEXAMPLES:\n  cli add --title \"Dune\" --media-type book --status planned\n  cli list --list-display-mode all\n  cli show 1\n  cli rate 1 --concept 5 --composition 4 --presentation 5 --personal 5\n  cli update 2 --progress 7 --progress-total 8\n  cli delete 1 --skip-confirm\n  cli config get rating-display"
)]
/// Cli.
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(
        short = 'q',
        long,
        global = true,
        conflicts_with = "verbose",
        help = "Suppress informational messages"
    )]
    /// Quiet.
    pub quiet: bool,

    #[arg(
        short = 'v',
        long,
        global = true,
        conflicts_with = "quiet",
        help = "Show additional detail"
    )]
    /// Verbose.
    pub verbose: bool,

    #[arg(long, value_enum, help = "Language for output")]
    pub lang: Option<Language>,

    #[arg(long, value_enum, help = "Rating display mode (default from config)")]
    pub rating_mode: Option<CliRatingDisplay>,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum Language {
    #[value(name = "de-DE")]
    DeDe,
    #[value(name = "en-US")]
    EnUs,
}

impl From<Language> for String {
    fn from(lang: Language) -> Self {
        match lang {
            Language::DeDe => "de-DE".to_string(),
            Language::EnUs => "en-US".to_string(),
        }
    }
}

#[derive(Subcommand, Clone, Debug)]
pub enum Commands {
    #[command(
        about = "Add a new media item",
        long_about = "Add a new media item.\n\nEXAMPLES:\n  Interactive mode (prompts for missing fields):\n    cli add --title \"Dune\" --media-type book --status planned\n\n  Non-interactive (all fields supplied):\n    cli add --title \"Inception\" --media-type film --status completed \\\n      --release-year 2010 --note \"A mind-bending heist film.\" \\\n      --tag scifi --tag thriller"
    )]
    Add {
        #[arg(short = 't', long, help = "Title of the media item")]
        title: Option<String>,

        #[arg(short = 'm', long, value_enum, help = "Media type")]
        media_type: Option<CliMediaType>,

        #[arg(short = 's', long, value_enum, help = "Status")]
        status: Option<CliStatus>,

        #[arg(long, help = "Release year")]
        release_year: Option<u16>,

        #[arg(
            long,
            value_name = "MINUTES",
            help = "Episode runtime in minutes (series only)"
        )]
        episode_runtime: Option<u32>,

        #[arg(
            long,
            value_name = "MINUTES",
            help = "Film runtime in minutes (film only)"
        )]
        runtime: Option<u32>,

        #[arg(
            long,
            value_name = "HOURS",
            help = "Play time in hours (video/board games only)"
        )]
        playtime: Option<f32>,

        #[arg(
            long,
            value_name = "COUNT",
            help = "Total episode or chapter count (series/book/comic only)"
        )]
        total: Option<u32>,

        #[arg(
            long,
            value_name = "COUNT",
            help = "Progress value: episodes watched / chapters read (series/book/comic only)"
        )]
        value: Option<u32>,

        #[arg(long, help = "Parent group ID (0 for none)")]
        parent_id: Option<u32>,

        #[arg(long, help = "Note (opens editor if no value provided)", action = ArgAction::Set, num_args = 0..=1, default_missing_value = "")]
        note: Option<String>,

        #[arg(long, help = "Open the note in an editor")]
        editor: bool,

        #[arg(
            long,
            value_name = "COMMAND",
            help = "Editor command to use (implies --editor)"
        )]
        editor_command: Option<String>,

        #[arg(short = 'T', long, help = "Tag (repeatable)")]
        tag: Vec<String>,
    },

    #[command(
        about = "Create a new group",
        long_about = "Create a new group.\n\nEXAMPLES:\n  cli new-group --title \"Breaking Bad\" --media-type series \\\n    --children 2,3"
    )]
    NewGroup {
        #[arg(short = 't', long, help = "Title of the group")]
        title: Option<String>,

        #[arg(short = 'm', long, value_enum, help = "Media type")]
        media_type: Option<CliMediaType>,

        #[arg(long, help = "Note")]
        note: Option<String>,

        #[arg(
            long,
            value_delimiter = ',',
            help = "IDs of entries to add as children immediately"
        )]
        children: Vec<u32>,
    },

    #[command(
        about = "Add an entry to a group",
        long_about = "Add an entry to a group.\n\nEXAMPLES:\n  cli join-group 4 1"
    )]
    JoinGroup {
        #[arg(help = "Entry ID")]
        id: u32,

        #[arg(help = "Group ID")]
        group_id: u32,
    },

    #[command(
        about = "Remove an entry from its group",
        long_about = "Remove an entry from its group.\n\nEXAMPLES:\n  cli leave-group 4"
    )]
    LeaveGroup {
        #[arg(help = "Entry ID")]
        id: u32,
    },

    #[command(
        about = "List entries",
        long_about = "List entries.\n\nEXAMPLES:\n  cli list\n  cli list --list-display-mode all --media-type film --status completed\n  cli list --tag scifi --tag thriller --list-display-mode all\n  cli list --search \"breaking\" --list-display-mode all\n  cli list --sort status --list-display-mode all"
    )]
    List {
        #[arg(short = 'm', long, value_enum, help = "Filter by media type")]
        media_type: Option<CliMediaType>,

        #[arg(short = 's', long, value_enum, help = "Filter by status")]
        status: Option<CliStatus>,

        #[arg(long, help = "Search text")]
        search: Option<String>,

        #[arg(short = 'T', long, help = "Filter by tag (repeatable, AND semantics)")]
        tag: Vec<String>,

        #[arg(long, value_enum, help = "List display mode")]
        list_display_mode: Option<ListDisplayMode>,

        #[arg(long, value_enum, default_value = "score", help = "Sort key")]
        sort: SortKey,

        #[arg(long, value_enum, help = "Output format")]
        format: Option<OutputFormat>,

        #[arg(long, help = "Show all entries without pagination")]
        all: bool,

        #[arg(long, help = "Show first N entries")]
        first: Option<usize>,
    },

    #[command(
        about = "Show an entry by ID",
        long_about = "Show an entry by ID.\n\nEXAMPLES:\n  cli show 1"
    )]
    Show {
        #[arg(help = "Entry ID")]
        id: u32,
    },

    #[command(
        about = "Search for an entry by title and show the first match",
        long_about = "Search for an entry by title and show the first match.\n\nEXAMPLES:\n  cli search \"Dune\""
    )]
    Search {
        #[arg(help = "Search string (case-insensitive substring match)")]
        query: String,

        #[arg(long, help = "Select the first match without prompting")]
        first_match: bool,
    },

    #[command(
        about = "Update an entry",
        long_about = "Update an entry.\n\nEXAMPLES:\n  cli update 1 --title \"Dune (Part One)\" --status completed\n  cli update 1 --title \"New Title\" --skip-confirm"
    )]
    Update {
        #[arg(help = "Entry ID")]
        id: u32,

        #[arg(short = 't', long, help = "New title")]
        title: Option<String>,

        #[arg(
            short = 'm',
            long,
            value_enum,
            help = "Media type cannot be changed; use rebuild"
        )]
        media_type: Option<CliMediaType>,

        #[arg(short = 's', long, value_enum, help = "New status")]
        status: Option<CliStatus>,

        #[arg(long, help = "New release year")]
        release_year: Option<u16>,

        #[arg(
            long,
            value_name = "MINUTES",
            help = "New episode runtime in minutes (series only)"
        )]
        episode_runtime: Option<u32>,

        #[arg(
            long,
            value_name = "MINUTES",
            help = "New film runtime in minutes (film only)"
        )]
        runtime: Option<u32>,

        #[arg(
            long,
            value_name = "HOURS",
            help = "New play time in hours (video/board games only)"
        )]
        playtime: Option<f32>,

        #[arg(long, help = "New progress value (episodes watched, chapters read)")]
        progress: Option<u32>,

        #[arg(long, help = "New progress total (episodes, chapters)")]
        progress_total: Option<u32>,

        #[arg(long, help = "New note (opens editor if no value provided)", action = ArgAction::Set, num_args = 0..=1, default_missing_value = "")]
        note: Option<String>,

        #[arg(long, help = "Open the note in an editor")]
        editor: bool,

        #[arg(
            long,
            value_name = "COMMAND",
            help = "Editor command to use (implies --editor)"
        )]
        editor_command: Option<String>,

        #[arg(
            long,
            short = 'y',
            help = "Skip confirmation prompt and apply changes immediately"
        )]
        skip_confirm: bool,

        #[arg(long, help = "New parent group ID (0 to remove)")]
        parent_id: Option<u32>,

        #[arg(long, value_enum, help = "Clear a field (repeatable)")]
        clear: Vec<ClearField>,
    },

    #[command(
        about = "Rebuild an entry with a different media type",
        long_about = "Rebuild an entry with a different media type.\n\nThe old entry is replaced by a copy with empty type-specific data and ratings. Groups must be empty.\n\nIf --media-type is omitted, you are prompted for it interactively.\n\nEXAMPLES:\n  cli rebuild 1 --media-type book"
    )]
    Rebuild {
        #[arg(help = "Entry ID")]
        id: u32,

        #[arg(short = 'm', long, value_enum, help = "New media type")]
        media_type: Option<CliMediaType>,
    },

    #[command(
        about = "Set ratings for an entry",
        long_about = "Set ratings for an entry.\n\nValues depend on the active rating display mode (set via --rating-mode or config set rating-display):\n  stars5:     0-5\n  stars10:    0-10\n  decimal10:  0.0-10.0\n  halfstars:  0.0-5.0 (0.5 steps)\n  percent:    0-100\n\nIf no rating flags are given, each applicable criterion is prompted for interactively (polish only for video games).\n\nEXAMPLES:\n  cli rate 1 --concept 5 --composition 4 --presentation 5 --personal 5\n  cli --rating-mode percent rate 1 --concept 80 --composition 75"
    )]
    Rate {
        #[arg(help = "Entry ID")]
        id: u32,

        #[arg(long, alias = "konzept", help = "Concept rating")]
        concept: Option<String>,

        #[arg(long, alias = "ausarbeitung", help = "Composition rating")]
        composition: Option<String>,

        #[arg(long, alias = "darstellung", help = "Presentation rating")]
        presentation: Option<String>,

        #[arg(long, alias = "technik", help = "Polish rating (video games only)")]
        polish: Option<String>,

        #[arg(long, alias = "persönlich", help = "Personal rating")]
        personal: Option<String>,
    },

    #[command(
        about = "Delete an entry",
        long_about = "Delete an entry.\n\nEXAMPLES:\n  cli delete 1 --skip-confirm"
    )]
    Delete {
        #[arg(help = "Entry ID")]
        id: u32,
        #[arg(long, short, help = "Skip the confirmation prompt")]
        skip_confirm: bool,
    },

    #[command(
        about = "Increment progress for the most recently active entry",
        long_about = "Increment progress for the most recently active entry.\n\nFilms are marked completed; video/board games gain one hour (or --amount hours).\n\nEXAMPLES:\n  cli increment --id 2 --amount 1\n  cli increment --status started --media-type series --amount 1"
    )]
    Increment {
        #[arg(long, value_enum, help = "Filter by status")]
        status: Option<CliStatus>,

        #[arg(long, value_enum, help = "Filter by media type")]
        media_type: Option<CliMediaType>,

        #[arg(long, help = "Filter by tag (repeatable, AND semantics)")]
        tag: Vec<String>,

        #[arg(long, help = "Increment a specific entry by ID (bypasses filters)")]
        id: Option<u32>,

        #[arg(
            long,
            default_value = "1",
            help = "Amount to increment progress by (can be negative to correct mistakes)"
        )]
        amount: i32,

        #[arg(long, help = "Select the first match without prompting")]
        first_match: bool,
    },

    #[command(
        about = "Manage tags for an entry",
        long_about = "Manage tags for an entry.\n\nIf no flags are given, you are prompted interactively for the action (add, remove, or set) and the tag names.\n\nEXAMPLES:\n  cli tag 1 --add scifi --add drama\n  cli tag 1 --remove drama\n  cli tag 1 --set scifi drama"
    )]
    Tag {
        #[arg(help = "Entry ID")]
        id: u32,
        #[arg(short = 'A', long, help = "Add tag(s) (repeatable)")]
        add: Vec<String>,
        #[arg(short = 'R', long, help = "Remove tag(s) (repeatable)")]
        remove: Vec<String>,
        #[arg(short = 'S', long, help = "Replace all tags with these (repeatable)")]
        set: Vec<String>,
    },

    #[command(
        about = "List all known tags",
        long_about = "List all known tags.\n\nEXAMPLES:\n  cli tags"
    )]
    /// Tags.
    Tags,

    #[command(
        about = "Show aggregate statistics about the media list",
        long_about = "Show aggregate statistics about the media list.\n\nEXAMPLES:\n  cli stats"
    )]
    /// Stats.
    Stats,

    #[command(
        about = "Export media items",
        long_about = "Export media items to CSV, Markdown, or JSONL.\n\nEXAMPLES:\n  medialist cli export --format csv --output export.csv\n  medialist cli export --format markdown --completed-only --output export.md\n  medialist cli export --format jsonl --output export.jsonl\n\nUse --completed-only to export only completed entries."
    )]
    Export {
        #[arg(long, value_enum, default_value = "csv", help = "Export format")]
        format: ExportFormat,
        #[arg(short, long, help = "Output file path (default: stdout)")]
        output: Option<String>,
        #[arg(long, help = "Export only completed entries")]
        completed_only: bool,
    },

    #[command(
        about = "Import media items",
        long_about = "Import media items from JSON Lines (one JSON object per line).\n\nEXAMPLES:\n  medialist cli import imports.jsonl\n  cat imports.jsonl | medialist cli import -\n\nEach line is a JSON object with fields: title, media_type, status, release_year, note, tag, parent_id."
    )]
    Import {
        #[arg(help = "Path to JSON Lines file, or '-' for stdin")]
        path: String,
    },

    #[command(
        about = "Generate shell completion scripts",
        long_about = "Generate shell completion scripts.\n\nEXAMPLES:\n  medialist completions bash > /etc/bash_completion.d/medialist\n  medialist completions zsh > ~/.zsh/completions/_medialist\n  medialist completions fish > ~/.config/fish/completions/medialist.fish"
    )]
    Completions {
        #[arg(value_enum, help = "Shell to generate completions for")]
        shell: Shell,
    },

    #[command(
        about = "Read or write persistent configuration values",
        long_about = "Read or write persistent configuration values.\n\nEXAMPLES:\n  cli config get active-shortlist-size\n  cli config set rating-display percent\n  cli config set language en-US\n  cli config set active-shortlist-size 5"
    )]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

impl Commands {
    /// Whether this command reads or writes the media list.
    #[must_use]
    pub const fn requires_store(&self) -> bool {
        !matches!(self, Self::Config { .. } | Self::Completions { .. })
    }
}

#[derive(Debug, Clone, ValueEnum)]
pub enum CliMediaType {
    /// Film.
    Film,
    /// Series.
    Series,
    /// Book.
    Book,
    /// Comic.
    Comic,
    /// Video game.
    VideoGame,
    /// Board game.
    BoardGame,
}

impl From<CliMediaType> for MediaType {
    fn from(media_type: CliMediaType) -> Self {
        match media_type {
            CliMediaType::Film => Self::Film,
            CliMediaType::Series => Self::Series,
            CliMediaType::Book => Self::Book,
            CliMediaType::Comic => Self::Comic,
            CliMediaType::VideoGame => Self::VideoGame,
            CliMediaType::BoardGame => Self::BoardGame,
        }
    }
}

#[derive(Debug, Clone)]
pub enum CliStatus {
    /// Started.
    Started,
    /// Completed.
    Completed,
    /// Dropped.
    Dropped,
    /// Planned.
    Planned,
}

impl clap::ValueEnum for CliStatus {
    fn from_str(value: &str, _: bool) -> Result<Self, String> {
        match value.to_lowercase().as_str() {
            "started" | "angefangen" => Ok(Self::Started),
            "completed" | "abgeschlossen" => Ok(Self::Completed),
            "dropped" | "abgebrochen" => Ok(Self::Dropped),
            "planned" | "geplant" => Ok(Self::Planned),
            _ => Err(format!("invalid status: {value}")),
        }
    }

    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Started, Self::Completed, Self::Dropped, Self::Planned]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        Some(match self {
            Self::Started => clap::builder::PossibleValue::new("started").aliases(["angefangen"]),
            Self::Completed => {
                clap::builder::PossibleValue::new("completed").aliases(["abgeschlossen"])
            }
            Self::Dropped => clap::builder::PossibleValue::new("dropped").aliases(["abgebrochen"]),
            Self::Planned => clap::builder::PossibleValue::new("planned").aliases(["geplant"]),
        })
    }
}

impl std::str::FromStr for CliStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        <Self as clap::ValueEnum>::from_str(value, true).map_err(|_| {
            format!("invalid status: {value}. Allowed values: started, completed, dropped, planned")
        })
    }
}

impl From<CliStatus> for Status {
    fn from(status: CliStatus) -> Self {
        match status {
            CliStatus::Started => Self::Started,
            CliStatus::Completed => Self::Completed,
            CliStatus::Dropped => Self::Dropped,
            CliStatus::Planned => Self::Planned,
        }
    }
}

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum CliRatingDisplay {
    #[default]
    #[value(name = "stars5")]
    Stars5,
    #[value(name = "stars10")]
    Stars10,
    #[value(name = "decimal10")]
    Decimal10,
    #[value(name = "halfstars")]
    HalfStars,
    #[value(name = "percent")]
    Percent,
}

impl From<CliRatingDisplay> for RatingDisplay {
    fn from(rating_display: CliRatingDisplay) -> Self {
        match rating_display {
            CliRatingDisplay::Stars5 => Self::Stars5,
            CliRatingDisplay::Stars10 => Self::Stars10,
            CliRatingDisplay::Decimal10 => Self::Decimal10,
            CliRatingDisplay::HalfStars => Self::HalfStars,
            CliRatingDisplay::Percent => Self::Percent,
        }
    }
}

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum ListDisplayMode {
    #[default]
    Compact,
    /// Flat.
    Flat,
    /// All.
    All,
}

impl From<ListDisplayMode> for media_list_core::query::ListDisplayMode {
    fn from(ldm: ListDisplayMode) -> Self {
        match ldm {
            ListDisplayMode::Compact => Self::Compact,
            ListDisplayMode::Flat => Self::Flat,
            ListDisplayMode::All => Self::All,
        }
    }
}

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum SortKey {
    /// Media type.
    MediaType,
    /// Status.
    Status,
    #[default]
    Score,
    /// Last modified.
    LastModified,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    /// Json.
    Json,
    /// Table.
    Table,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ExportFormat {
    /// Csv.
    Csv,
    /// Markdown.
    Markdown,
    /// Jsonl.
    Jsonl,
}

impl From<SortKey> for media_list_core::query::SortKey {
    fn from(sort_key: SortKey) -> Self {
        match sort_key {
            SortKey::MediaType => Self::MediaType,
            SortKey::Status => Self::Status,
            SortKey::Score => Self::TotalScore,
            SortKey::LastModified => Self::LastModified,
        }
    }
}

impl std::str::FromStr for CliMediaType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "film" => Ok(Self::Film),
            "series" => Ok(Self::Series),
            "book" => Ok(Self::Book),
            "comic" => Ok(Self::Comic),
            "video-game" | "videogame" | "video_game" => Ok(Self::VideoGame),
            "board-game" | "boardgame" | "board_game" => Ok(Self::BoardGame),
            _ => Err(format!(
                "invalid media type: {value}. Allowed values: film, series, book, comic, video-game, board-game"
            )),
        }
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum ConfigAction {
    #[command(about = "Show the current value of a configuration key (or all if omitted)")]
    Get {
        #[arg(value_enum, help = "Configuration key (omit to show all)")]
        key: Option<ConfigKey>,
    },
    #[command(about = "Set a configuration key and persist it")]
    Set {
        #[arg(value_enum, help = "Configuration key")]
        key: ConfigKey,
        #[arg(help = "New value (prompts interactively if omitted)")]
        value: Option<String>,
    },
    #[command(about = "Restore all configuration values to their defaults")]
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum ClearField {
    #[value(name = "note")]
    Note,
    #[value(name = "release-year")]
    ReleaseYear,
    #[value(name = "parent")]
    Parent,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Shell {
    #[value(name = "bash")]
    Bash,
    #[value(name = "zsh")]
    Zsh,
    #[value(name = "fish")]
    Fish,
    #[value(name = "powershell")]
    PowerShell,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum ConfigKey {
    #[value(name = "active-shortlist-size")]
    ActiveShortlistSize,
    #[value(name = "rating-display")]
    RatingDisplay,
    #[value(name = "language")]
    Language,
    #[value(name = "data-file")]
    DataFile,
    #[value(name = "list-display-mode")]
    ListDisplayMode,
    #[value(name = "list-page-size")]
    ListPageSize,
}

impl ConfigKey {
    /// Fn.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ActiveShortlistSize => "active-shortlist-size",
            Self::RatingDisplay => "rating-display",
            Self::Language => "language",
            Self::DataFile => "data-file",
            Self::ListDisplayMode => "list-display-mode",
            Self::ListPageSize => "list-page-size",
        }
    }
}

impl From<ConfigKey> for media_list_core::application::config::ConfigKey {
    fn from(key: ConfigKey) -> Self {
        match key {
            ConfigKey::ActiveShortlistSize => Self::ActiveShortlistSize,
            ConfigKey::RatingDisplay => Self::RatingDisplay,
            ConfigKey::Language => Self::Language,
            ConfigKey::DataFile => Self::DataFile,
            ConfigKey::ListDisplayMode => Self::ListDisplayMode,
            ConfigKey::ListPageSize => Self::ListPageSize,
        }
    }
}
