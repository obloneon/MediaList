# Media List

A command-line application for tracking and managing your personal media collection. Record films, series, books, comics, video games, and board games with ratings, progress, notes, and tags. Organize works into groups such as seasons or film series. Data is stored as JSON and can be browsed, filtered, sorted, and rated through an interactive terminal interface.

Media List is written in Rust as a workspace with two active crates: a core library containing the domain model and application logic, and the `medialist_cli` command-line frontend. The `tui/` and `gui/` directories are non-workspace placeholders for future frontends.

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
- **Configuration**: Persist language, rating display mode, list display mode, list page size, active shortlist size, and the data-file location.
- **Internationalization**: English (`en-US`) and German (`de-DE`) UI via Fluent message bundles.
- **Safe storage**: Atomic JSON writes to `media_list.json` with schema versioning and validation on every load and save. Single-writer use only; concurrent writers are not supported.

## Installation

### Prerequisites

- A supported platform: Linux (x86-64), macOS, or Windows.
- The prebuilt release binary needs no additional tooling.
- To build from source or install with Cargo, install [Rust](https://rustup.rs/) with a toolchain that supports edition 2024.

Pick the method that fits how you want to use Media List. The prebuilt release binary is the fastest way to start; build from source if you plan to modify the code or run the latest `main`.

### Prebuilt release binary

Download the asset for your platform from the [GitHub Releases](https://github.com/obloneon/MediaList/releases) page. Release assets are platform-specific; if no asset is available for your platform, build from source instead.

For the Linux x86-64 release asset:

```sh
chmod +x medialist_cli-<VERSION>-linux-x86_64
mkdir -p ~/.local/bin
install -m 755 medialist_cli-<VERSION>-linux-x86_64 ~/.local/bin/medialist
```

Replace `<VERSION>` with the release version you are installing (e.g. `1.0.0`). Release assets are versioned, so use the filename matching the asset you downloaded from the [GitHub Releases](https://github.com/obloneon/MediaList/releases) page.

Then make sure `~/.local/bin` is on your `PATH` (see [Add to PATH](#add-to-path)) and verify the installation:

```sh
medialist --version
```

### Build from source

Clone the repository and build the workspace:

```sh
git clone https://github.com/obloneon/MediaList
cd MediaList
cargo build --release
```

The compiled CLI binary is written to `target/release/medialist`. Run it directly, or copy it onto your `PATH`:

```sh
./target/release/medialist --version
```

### Install with Cargo

Install the CLI into `~/.cargo/bin` (on your `PATH` by default):

```sh
cargo install --path cli
```

### Add to PATH

If you installed the binary manually (release asset or `target/release`), add its directory to your `PATH`. For the `~/.local/bin` location used above, add this to your shell profile (`~/.bashrc`, `~/.zshrc`, etc.):

```sh
export PATH="$HOME/.local/bin:$PATH"
```

### Shell completions

Generate completions for your shell. Bash example writing to the per-user completion directory:

```sh
medialist completions bash > ~/.local/share/bash-completion/completions/medialist
exec bash
```

For a system-wide install, write to `/etc/bash_completion.d/medialist` instead. To also complete a shorter alias, add to `~/.bashrc`:

```sh
alias mlist='medialist'
complete -F _medialist -o nosort -o bashdefault -o default mlist
```

## Usage

The CLI binary is named `medialist`. All examples below invoke `medialist`; replace with the actual binary name or path as needed.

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
  --episode-runtime 47 --total 62 --value 0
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

The release year is appended to each title when set, e.g. `One Piece (1999)`.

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

```sh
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

The release year is appended to the title when set, e.g. `One Piece (1999)`.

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

### Delete an entry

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

## Development

### Build and test

```sh
cargo build --release
cargo test --workspace
```

### Formatting and Clippy

The workspace enforces `clippy::all`, `clippy::pedantic`, and `clippy::nursery` as warnings, and forbids `unsafe_code`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

### Continuous integration

GitHub Actions runs the formatting, Clippy, and test checks on Ubuntu and builds the release workspace on Ubuntu, macOS, and Windows for every push and pull request. The workflow is defined in `.github/workflows/ci.yml`.

## Project Structure

```
MediaList/
├── Cargo.toml                  # Workspace manifest (media-list-core, medialist)
├── Cargo.lock
├── .gitignore
├── README.md
├── CHANGELOG.md
├── LICENSE.md
├── .github/
│   └── workflows/
│       └── ci.yml              # Format, Clippy, test, and multi-OS release builds
├── locales/                    # Fluent message bundles (bundled into the binary)
│   ├── en-US/main.ftl
│   └── de-DE/main.ftl
├── media-list-core/            # Core library: domain, application logic, storage, i18n
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs              # Public API re-exports
│       ├── config/
│       │   └── mod.rs          # Persistent user configuration
│       ├── domain/
│       │   ├── mod.rs
│       │   ├── entry.rs        # WorkEntry, GroupEntry, Entry, MediaList, SCHEMA_VERSION
│       │   ├── tags.rs         # Tag, TagRegistry, TagResolution
│       │   └── types.rs        # Status, MediaType, RatingDisplay, Rating, Scores, MediaSpecifics
│       ├── application/
│       │   ├── mod.rs          # Shared application helpers
│       │   ├── add_media_item.rs
│       │   ├── update_media_item.rs
│       │   ├── delete_media_item.rs
│       │   ├── rebuild_entry.rs
│       │   ├── rate.rs
│       │   ├── increment.rs
│       │   ├── search.rs
│       │   ├── tags.rs
│       │   ├── config.rs
│       │   └── import_media_items.rs
│       ├── error.rs            # CoreError
│       ├── media_config/
│       │   └── mod.rs          # Per-media-type criteria, note templates, extra fields
│       ├── ports/
│       │   ├── mod.rs
│       │   ├── confirmer.rs    # Confirmer trait
│       │   └── list_store.rs   # ListStore trait
│       ├── query/
│       │   └── mod.rs          # Filter, ListDisplayMode, SortKey, query()
│       ├── scoring/
│       │   └── mod.rs          # total_score, group_scores, group_progress, group_duration
│       ├── storage/
│       │   └── mod.rs          # JsonFileStore
│       ├── text/
│       │   └── mod.rs          # Fluent-based i18n
│       └── validation/
│           └── mod.rs          # validate_entry, validate_list, ValidationError
├── cli/                        # Command-line interface
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs             # Command dispatch and error/exit-code handling
│   │   ├── cli.rs              # clap command definitions
│   │   ├── adapters.rs         # Renderer, confirmer, input helpers, table printing
│   │   ├── editor.rs           # Note editor integration
│   │   └── commands/           # config, data, entry, group, misc, query, stats, tag
│   └── tests/
│       └── cli_tests.rs        # Integration tests
├── tui/                        # Placeholder for a future TUI frontend
└── gui/                        # Placeholder for a future GUI frontend
```

### Crate responsibilities

| Crate | Purpose |
|-------|---------|
| `media-list-core` | Domain model (`WorkEntry`, `GroupEntry`, `MediaList`), application use cases, JSON storage, validation, scoring, querying, i18n, and configuration. |
| `medialist_cli` | Interactive command-line interface built on `clap`, `dialoguer`, and `comfy-table`. |

The core follows a ports-and-adapters style: `ListStore` and `Confirmer` traits define the boundaries that frontends implement.

### Placeholder frontends

The `tui/` and `gui/` directories are placeholders for future frontends. They are intentionally not listed as Cargo workspace members, so normal builds, tests, and Clippy do not compile empty crates. Add a crate to `Cargo.toml` workspace members only once it has real behavior and tests.

## Dependencies and Technologies

### Runtime dependencies

**media-list-core**
- `time` — date and time handling (with `serde` support)
- `fluent` + `unic-langid` — internationalization (Fluent message bundles)
- `serde` + `serde_json` — serialization and JSON storage
- `thiserror` — error handling
- `dirs` — platform config directory resolution

**medialist**
- `media-list-core` (path dependency)
- `clap` (with `derive`) + `clap_complete` — argument parsing and shell completions
- `comfy-table` — terminal table rendering
- `dialoguer` — interactive prompts and selections
- `serde` + `serde_json` — configuration and data serialization
- `time` — date/time formatting
- `tempfile` — temporary-file support
- `which` — editor lookup
- `indicatif` — import progress display

### Development dependencies

- `tempfile` — temporary directories for core tests
- `assert_cmd` + `predicates` — CLI integration testing

### Toolchain

- Language: Rust (edition 2024)
- Cargo resolver: 2
- Lints: `unsafe_code = "forbid"`; `clippy::all`, `clippy::pedantic`, `clippy::nursery` as warnings
- CI: GitHub Actions on Ubuntu, macOS, and Windows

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

## Implementation Process

Media List was built iteratively as a Rust workspace. The initial implementation and much of the later refactoring were AI-assisted using **Kilo Code** with the `kilo-auto/free` model route. Human direction defined the scope and review criteria; AI assistance was used to generate and refine code, tests, documentation, and release tooling.

AI output was not treated as authoritative. Each stage was validated locally with formatting, Clippy, and the workspace test suite, and the resulting changes were reviewed for correctness, idiomatic Rust, localization coverage, and CLI behavior. This section records how the project was produced; it does not replace the contribution and review requirements below.

## Contribution Guidelines

Contributions are welcome. Please follow these guidelines:

1. **Fork the repository** and create a feature branch from `main`.
2. **Format your code**: `cargo fmt --all -- --check` (or `cargo fmt --all` to apply).
3. **Run Clippy** with warnings denied: `cargo clippy --workspace --all-targets -- -D warnings`.
4. **Run the test suite**: `cargo test --workspace`.
5. **Write tests** for new functionality, including unit tests in the core crate and CLI integration tests in `cli/tests/`.
6. **Update the README** and any affected locale files (`locales/en-US/main.ftl`, `locales/de-DE/main.ftl`) when adding user-facing strings.
7. **Open a pull request** with a clear description of the changes and the problem they solve.

### Code style

- Follow standard Rust formatting (`rustfmt`).
- Respect the workspace lint configuration (`unsafe_code` forbidden, clippy pedantic/nursery warnings).
- Keep domain logic in `media-list-core`; frontends should remain thin adapters over the core ports (`ListStore`, `Confirmer`).
- Add user-facing strings to both locale files to keep `en-US` and `de-DE` in sync.

## Licensing

Media List is licensed under the MIT License. See `LICENSE.md` for the full text.

## Media Type and Status Reference

**Media types**: `film`, `series`, `book`, `comic`, `video-game`, `board-game`

**Statuses**: `started`, `completed`, `dropped`, `planned`

**Rating display modes**: `stars5` (0–5), `stars10` (0–10), `decimal10` (0.0–10.0), `halfstars` (0.0–5.0), `percent` (0–100)

**Rating criteria** (weights vary by media type): `concept`, `composition`, `presentation`, `polish` (video games only), `personal`

**List display modes**: `compact`, `flat`, `all`

**Sort keys**: `media-type`, `status`, `score`, `last-modified`
