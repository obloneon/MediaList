# Media List

A command-line application for tracking and managing your personal media collection. Record films, series, books, comics, video games, and board games with ratings, progress, notes, and tags. Organize works into groups such as seasons or film series. Data is stored as JSON and can be browsed, filtered, sorted, and rated through an interactive terminal interface.

Media List is written in Rust as a workspace with two active crates: a core library containing the domain model and application logic, and the `medialist` command-line frontend. The `tui/` and `gui/` directories are non-workspace placeholders for future frontends.

## Features

- **Track media works**: Add, update, and delete entries with title, media type, status, release year, notes, and tags.
- **Media types**: Film, Series, Book, Comic, Video Game, Board Game — each with type-specific details (runtime, episodes, chapters, hours).
- **Progress tracking**: Record watched episodes, read chapters, or hours played; automatically mark series/books/comics as completed when the total is reached.
- **Multi-criterion ratings**: Rate concept, composition, presentation, polish (video games only), and personal impression on a 0–100 scale. Weighted total scores are computed per media type, with missing criteria renormalized.
- **Groups**: Create groups (e.g., a TV series) and add child works (e.g., seasons). Groups aggregate progress and average scores of their children.
- **Tag management**: Add, remove, and replace tags on entries. Tags are matched case-insensitively to avoid duplicates, with interactive prefix suggestions.
- **List and search**: List entries with filters by media type, status, tag (AND semantics), and search text. Sort by media type, status, score, or last modified. Display in compact, flat, or group-expanded modes. Paginate with `--all` and `--first N`.
- **Export**: Export entries to CSV, Markdown (with detail tables), or JSONL. Filter with `--completed-only`.
- **Import**: Bulk-import entries from JSON Lines files with progress bar.
- **Stats**: Collection statistics with type/status breakdown, average scores, activity, and top tags.
- **Configuration**: Persist language, rating display mode, list display mode, and active shortlist size.
- **Internationalization**: English (`en-US`) and German (`de-DE`) UI via Fluent message bundles.
- **Safe storage**: Atomic JSON writes to `media_list.json` with schema versioning and validation on every load and save. Single-writer use only; concurrent writers are not supported.

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) (edition 2024 supported toolchain)

### Build from source

Clone the repository and build the workspace:

```sh
git clone <repository-url>
cd MediaList
cargo build --release
```

The compiled CLI binary is placed at `target/release/medialist`.

### Install locally

Install the CLI into `~/.cargo/bin` (make sure it is on your `PATH`):

```sh
cargo install --path cli
```

Then generate shell completions (bash example) and reload your shell:

```sh
medialist completions bash > ~/.local/share/bash-completion/completions/medialist
exec bash
```

To also complete a shorter alias, add to `~/.bashrc`:

```sh
alias mlist='medialist'
complete -F _medialist -o nosort -o bashdefault -o default mlist
```

### Run tests

```sh
cargo test
```

### Run clippy (workspace lints)

The workspace enforces `clippy::all`, `clippy::pedantic`, and `clippy::nursery` as warnings, and forbids `unsafe_code`:

```sh
cargo clippy --all-targets
```

## Usage

The CLI binary is named `medialist` (set via `clap`'s `name` attribute). All examples below invoke `medialist`; replace with the actual binary name or path as needed.

Global options:

- `--lang <en-US|de-DE>` — override UI language
- `--rating-mode <stars5|stars10|decimal10|halfstars|percent>` — override rating display mode
- `--quiet` / `--verbose` — control output verbosity

### Add a media item

Interactive mode (prompts for missing fields):

```sh
medialist add --title "Dune" --media-type book --status planned
```

Non-interactive (all fields supplied):

```sh
medialist add --title "Inception" --media-type film --status completed \
  --release-year 2010 --note "A mind-bending heist film." \
  --tag scifi --tag thriller
```

Series can set an average episode runtime (minutes), films a runtime, and games play time:

```sh
medialist add --title "Breaking Bad" --media-type series --status planned \
  --episode-runtime 47
medialist add --title "Film" --media-type film --status planned --runtime 90
medialist add --title "Game" --media-type video-game --status started --playtime 2.5
```

Notes are set directly with `--note "..."` or prompted for; add `--editor` to open an
editor (optionally `--editor-command "code -w"` to pick one). The editor defaults to
`$VISUAL`/`$EDITOR`, then `vi`/`nano`/`vim`/`nvim`.

### Create a group

Groups organize related works (e.g., seasons of a series):

```sh
medialist new-group --title "Breaking Bad" --media-type series \
  --children 2,3
```

### Add a media item to an existing group

```sh
medialist join-group 4 1
```

### Remove a media item from its group

```sh
medialist leave-group 4
```

### List entries

Compact mode (default): standalone media items and groups without child rows (group info shows the child count):

```sh
medialist list
```

Flat mode: every media item listed independently, groups hidden:

```sh
medialist list --list-display-mode flat
```

All mode: groups shown with children indented beneath them:

```sh
medialist list --list-display-mode all
```

Filter examples:

```sh
# By media type
medialist list --media-type film --list-display-mode all

# By status
medialist list --status completed --list-display-mode all

# By tag (repeatable, AND semantics)
medialist list --tag scifi --tag thriller --list-display-mode all

# Search text (case-insensitive substring match on title)
medialist list --search "breaking" --list-display-mode all

# Sort key
medialist list --sort status --list-display-mode all
```

Status and tag filters apply to media items; when either is present, groups are hidden and
results are returned flat.

# Machine-readable JSON output
medialist list --format json

# Pagination
medialist list --first 10
medialist list --all
```

In non-interactive shells, all pages are printed without prompting.

### Show a single entry

```sh
medialist show 1
```

### Search for an entry

Interactive chooser when multiple matches exist. In non-interactive shells, pass
`--first-match` to select the first result automatically:

```sh
medialist search "Dune"
medialist search "Dune" --first-match
```

### Update an entry

`update` is the primary editor. With no flags it prompts for missing values; when you pass
any flag it changes only those fields (no prompts):

```sh
medialist update 1 --title "Dune (Part One)" --status completed
medialist update 1 --runtime 120                 # film minutes
medialist update 2 --playtime 12.5               # video/board game hours
medialist update 3 --progress 7 --progress-total 8     # series/book/comic progress
medialist update 3 --episode-runtime 45          # series only
medialist update 3 --parent-id 0                 # remove from group
medialist update 3 --clear note --clear release-year
```

Media type is immutable through `update`. To change it, rebuild the entry as a copy with
empty type-specific data and ratings; the old entry is replaced. Groups must be empty:

```sh
medialist rebuild 1 --media-type book
```

### Rate a media item

Ratings are supplied per criterion in the configured display scale (default `stars5`, i.e. 0–5; omit a rating to leave it unrated):

```sh
medialist rate 1 --concept 5 --composition 4 --presentation 5 --personal 5
```

Change the display scale for input:

```sh
medialist --rating-mode percent rate 1 --concept 80 --composition 75
```

### Track progress

Progress is set through `update`:

```sh
medialist update 2 --progress 7 --progress-total 8
```

Increment progress on the most recently active entry (or a specific ID). Grouped entries
are included. Films are marked completed by a positive increment; video/board games gain
one hour (or `--amount` hours):

```sh
medialist increment --id 2 --amount 1
medialist increment --status started --media-type series --amount 1
medialist increment --first-match
```

In non-interactive shells, `--first-match` selects the first shortlist entry; without it,
multiple matches produce an error.

### Manage tags

```sh
# Add tags
medialist tag 1 --add scifi --add drama

# Remove tags
medialist tag 1 --remove drama

# Replace all tags (--set cannot be combined with --add/--remove)
medialist tag 1 --set scifi --set thriller

# List all known tags
medialist tags
```

### Stats

Show collection statistics (media totals, group count, type/status breakdown, average scores, activity, top tags):

```sh
medialist stats
```

### Export

Export entries to CSV, Markdown, or JSONL:

```sh
medialist export --format csv --output export.csv
medialist export --format markdown --completed-only --output export.md
medialist export --format jsonl --output export.jsonl
```

### Import

Bulk-import entries from a JSON Lines file. JSONL is the structured interchange/backup
format; CSV and Markdown are report formats. Import accepts groups and items, both `tag` and
`tags`, both `video-game`/`video_game` spellings, and optional `specifics`/`scores` objects.
Exported JSONL preserves group structure:

```sh
medialist import entries.jsonl
```

### Shell completions

Generate shell completion scripts:

```sh
medialist completions bash > /etc/bash_completion.d/medialist
```

### Delete an entry

Prompts for confirmation unless `--skip-confirm` is passed:

```sh
medialist delete 1 --skip-confirm
```

Groups containing child works cannot be deleted until the children are removed.

Prompts for confirmation unless `--skip-confirm` is passed:

```sh
medialist delete 1 --skip-confirm
```

Groups containing child works cannot be deleted until the children are removed.

### Configuration

Read and write persistent configuration (stored in the platform config directory under `media_list/config.json`):

```sh
# Get a value
medialist config get active-shortlist-size
medialist config get rating-display
medialist config get language
medialist config get data-file
medialist config get list-display-mode
medialist config get list-page-size

# Set a value
medialist config set rating-display percent
medialist config set language en-US
medialist config set active-shortlist-size 5
medialist config set data-file /path/to/media_list.json
medialist config set list-display-mode all
medialist config set list-page-size 50

# Restore defaults
medialist config reset
```

Valid `rating-display` values: `stars5`, `stars10`, `decimal10`, `halfstars`, `percent`.
Valid `list-display-mode` values: `compact`, `flat`, `all`. `list-page-size` must be a
positive integer. The config file is validated on load; malformed or invalid values produce
an error instead of silently resetting the configuration. If the config is invalid, the error
includes a hint to run `medialist config reset`.

### Data file location

Entries are stored in a JSON file. On first run, if no `media_list.json` exists in the
current directory and no `data-file` is configured, `medialist` prompts you to choose the
current directory or enter a path. The choice is saved to the config and reused afterwards.
Change it at any time with `medialist config set data-file <path>` (relative paths are
resolved to absolute paths when set). A leading `~/` is expanded, and if the path is an
existing directory (or ends with `/`), `media_list.json` is appended automatically.

### Concurrent writes

`medialist` is designed for a single writer at a time. Saves use atomic rename, but there is
no file lock or version check. Do not run multiple writing commands against the same data
file concurrently; serialize them from scripts or cron jobs. Concurrent read-only commands
are safe.

## Project Structure

```
MediaList/
├── Cargo.toml                  # Workspace manifest (media-list-core, medialist)
├── Cargo.lock
├── .gitignore
├── README.md
├── media-list-core/            # Core library: domain, application logic, storage, i18n
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs              # Public API re-exports
│   │   ├── config.rs           # Persistent user configuration (language, rating mode, ...)
│   │   ├── domain/
│   │   │   ├── mod.rs
│   │   │   ├── entry.rs        # WorkEntry, GroupEntry, Entry, MediaList, SCHEMA_VERSION
│   │   │   ├── tags.rs         # Tag, TagRegistry, TagResolution (case-insensitive dedup)
│   │   │   └── types.rs        # Status, MediaType, RatingDisplay, Rating, Scores, MediaSpecifics
│   │   ├── application/
│   │   │   ├── mod.rs          # find_entry, next_id, commit, empty_specifics, now, today
│   │   │   ├── add_work.rs
│   │   │   ├── update_work.rs
│   │   │   ├── delete_work.rs
│   │   │   ├── rate.rs
│   │   │   ├── progress.rs
│   │   │   ├── increment.rs
│   │   │   ├── search.rs
│   │   │   └── tags.rs
│   │   ├── error.rs            # CoreError
│   │   ├── media_config.rs     # Per-media-type criteria weights, note templates, additional fields
│   │   ├── ports/
│   │   │   ├── mod.rs
│   │   │   ├── confirmer.rs    # Confirmer trait (deletion confirmation)
│   │   │   ├── list_store.rs   # ListStore trait (storage boundary)

│   │   ├── query/
│   │   │   └── mod.rs          # Filter, ListDisplayMode, SortKey, query()
│   │   ├── scoring/
│   │   │   └── mod.rs          # total_score, group_scores, group_progress, group_duration
│   │   ├── storage/
│   │   │   └── mod.rs          # JsonFileStore (atomic JSON read/write + validation)
│   │   ├── text/
│   │   │   └── mod.rs          # Fluent-based i18n (en-US, de-DE)
│   │   └── validation/
│   │       └── mod.rs          # validate_entry, validate_list, ValidationError
│   └── locales/                # Fluent message bundles (bundled into the binary)
│       ├── en-US/main.ftl
│       └── de-DE/main.ftl
├── cli/                        # Command-line interface (clap, dialoguer, comfy-table)
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs             # Command dispatch and interactive adapters
│   │   ├── cli.rs              # clap command definitions (subcommands, enums)
│   │   └── adapters.rs         # CLI renderer, confirmer, input helpers, table printing
│   └── tests/
│       └── cli_tests.rs        # Integration tests (assert_cmd, predicates, tempfile)
```

### Crate responsibilities

| Crate | Purpose |
|-------|---------|
| `media-list-core` | Domain model (`WorkEntry`, `GroupEntry`, `MediaList`), application use cases, JSON storage, validation, scoring, querying, i18n, and configuration. |
| `medialist` | Interactive command-line interface built on `clap`, `dialoguer`, and `comfy-table`. |

The core follows a ports-and-adapters style: `ListStore` and `Confirmer` traits define the boundaries that frontends implement.

### Placeholder frontends

The `tui/` and `gui/` directories are placeholders for future frontends. They are intentionally not listed as Cargo workspace members, so normal builds, tests, and Clippy do not compile empty crates. Add a crate to `Cargo.toml` workspace members only once it has real behavior and tests.

## Dependencies and Technologies

### Runtime dependencies

**media-list-core**
- `chrono` — date and time handling (with `serde` support)
- `fluent` + `unic-langid` — internationalization (Fluent message bundles)
- `serde` + `serde_json` — serialization and JSON storage
- `thiserror` — error handling
- `dirs` — platform config directory resolution

**medialist**
- `media-list-core` (path dependency)
- `clap` (with `derive`) — command-line argument parsing
- `comfy-table` — terminal table rendering
- `dialoguer` — interactive prompts and selections
- `dirs`, `chrono` — re-exported/shared utilities

### Development dependencies

- `tempfile` — temporary directories for tests
- `assert_cmd` + `predicates` — CLI integration testing

### Toolchain

- Language: Rust (edition 2024)
- Cargo resolver: 2
- Lints: `unsafe_code = "forbid"`; `clippy::all`, `clippy::pedantic`, `clippy::nursery` as warnings

## Data Format

Entries are persisted to a JSON file (`media_list.json` in the current working directory by default, or the path set via `config set data-file`). Each entry has a schema version, unique ID, timestamps (`created`, `last_modified`), and media-specific fields. The storage layer validates every load and save, performs atomic writes via a temporary file and rename, and refuses to overwrite invalid JSON or invalid lists.

Example entry structure:

```json
{
  "schema_version": 1,
  "entries": [
    {
      "type": "media_item",
      "id": 1,
      "title": "Inception",
      "media_type": "film",
      "status": "completed",
      "release_year": 2010,
      "completed_date": "2024-01-15",
      "scores": {
        "concept": 80,
        "composition": 75,
        "presentation": 90,
        "personal": 85
      },
      "specifics": { "kind": "film", "duration_min": 148 },
      "note": "A mind-bending heist film.",
      "tags": ["scifi", "thriller"],
      "parent_id": null,
      "created": "2024-01-10T10:00:00Z",
      "last_modified": "2024-01-15T12:30:00Z"
    }
  ],
  "tags": []
}
```

## Contribution Guidelines

Contributions are welcome. Please follow these guidelines:

1. **Fork the repository** and create a feature branch from `main`.
2. **Run the test suite** before submitting: `cargo test`.
3. **Run clippy** and ensure no new warnings: `cargo clippy --all-targets`.
4. **Format your code**: `cargo fmt --check` (or `cargo fmt` to apply).
5. **Write tests** for new functionality, including unit tests in the core crate and CLI integration tests in `cli/tests/`.
6. **Update the README** and any affected locale files (`locales/en-US/main.ftl`, `locales/de-DE/main.ftl`) when adding user-facing strings.
7. **Open a pull request** with a clear description of the changes and the problem they solve.

### Code style

- Follow standard Rust formatting (`rustfmt`).
- Respect the workspace lint configuration (`unsafe_code` forbidden, clippy pedantic/nursery warnings).
- Keep domain logic in `media-list-core`; frontends should remain thin adapters over the core ports (`ListStore`, `Confirmer`).
- Add user-facing strings to both locale files to keep `en-US` and `de-DE` in sync.

## Licensing

No LICENSE file is present in this repository. By default, all rights are reserved. If you intend to contribute or use this project, please contact the repository maintainer to clarify licensing terms.

## Media Type and Status Reference

**Media types**: `film`, `series`, `book`, `comic`, `video-game`, `board-game`

**Statuses**: `started`, `completed`, `dropped`, `planned`

**Rating display modes**: `stars5` (0–5), `stars10` (0–10), `decimal10` (0.0–10.0), `halfstars` (0.0–5.0), `percent` (0–100)

**Rating criteria** (weights vary by media type): `concept`, `composition`, `presentation`, `polish` (video games only), `personal`

**List display modes**: `compact`, `flat`, `all`

**Sort keys**: `media-type`, `status`, `score`, `last-modified`
