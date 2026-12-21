# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2026-12-21

### Added

- Polish rating now displayed in `show` output for video games
- Interactive prompts for `rate` when no rating flags are given (polish only for video games)
- Interactive prompts for `rebuild` when `--media-type` is omitted
- Interactive prompts for `tag` when no flags are given (add, remove, or set)

## [1.1.0] - 2026-12-20

### Added

- `--total` flag on `add` for total episode/chapter count (series/book/comic)
- `--value` flag on `add` for progress value (episodes watched/chapters read) (series/book/comic)
- Interactive prompts for `--total` and `--value` when not provided

### Changed

- Renamed CLI crate from `medialist` to `medialist_cli`; binary now reports `medialist cli <version>`
- Export/import help descriptions corrected
- `medialist --version` prints `medialist cli <version>`
- Film runtime in stats activity section only counts when status is completed
- Star5 total score displayed with one decimal for finer ranking granularity

## [1.0.1] - 2026-12-19

### Added

- Release year now shows behind the title

### Changed

- Changed german locale to use "h" for abbreviating hours
- Updated README with version-agnostic installation instructions

## [1.0.0] - 2026-11-29

### Added

- Media tracking for films, series, books, comics, video games, and board games.
- Progress tracking, multi-criterion ratings, tags, groups, search, filtering,
  sorting, statistics, configuration, and localized English/German output.
- JSON storage with validation and atomic writes.
- CSV, Markdown, and JSONL export plus JSONL import.
- Shell completions and structured CLI error handling.

### Changed

- Established the first stable public API for `media-list-core` and `medialist`.
- Documented `tui/` and `gui/` as non-workspace placeholders.

[Unreleased]: https://github.com/obloneon/MediaList/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/obloneon/MediaList/releases/tag/v1.2.0
[1.1.0]: https://github.com/obloneon/MediaList/releases/tag/v1.1.0
[1.0.1]: https://github.com/obloneon/MediaList/releases/tag/v1.0.1
[1.0.0]: https://github.com/obloneon/MediaList/releases/tag/v1.0.0