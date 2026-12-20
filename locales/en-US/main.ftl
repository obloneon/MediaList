# Application
app-title = Media List

# Media types
media-film = Film
media-series = Series
media-book = Book
media-comic = Comic
media-video-game = Video game
media-board-game = Board game

# Statuses
status-started = Started
status-completed = Completed
status-dropped = Dropped
status-planned = Planned

# Rating criteria
criterion-concept = Concept
criterion-composition = Composition
criterion-presentation = Presentation
criterion-polish = Polish
criterion-personal = Personal impression

# Prompts and confirmations
prompt-title = Title
prompt-release-year = Release year
prompt-note = Note
prompt-parent-id = Parent group ID (optional)
prompt-media-type = Media type
prompt-media-type-optional = Media type (current: { $current }, leave empty to keep)
prompt-status = Status
prompt-status-optional = Status (current: { $current }, leave empty to keep)
confirm-delete = Are you sure you want to delete “{ $title }”?
prompt-shortlist-size = Active shortlist size
prompt-rating-display = Rating display mode
prompt-language = Language
prompt-data-file = No data file found. Choose a location
prompt-data-file-path = Data file path
prompt-list-display-mode = List display mode
prompt-list-page-size = List page size
prompt-episode-runtime = Episode runtime in minutes
prompt-runtime = Film runtime in minutes
prompt-playtime = Play time in hours
prompt-total = Total episode or chapter count
prompt-progress-value = Progress value
prompt-progress-total = Progress total
prompt-show-more = Show more? (y/n)

# Additional media fields
field-runtime-minutes = Runtime
field-value = Progress value
field-episodes-watched = Episodes watched
field-total-episodes = Total episodes
field-episode-runtime-minutes = Episode runtime (minutes)
field-chapters-read = Chapters read
field-total-chapters = Total chapters
field-hours-played = Hours

# Field labels (for detail view)
field-id = ID
field-type = Type
field-status = Status
field-title = Title
field-year = Year
field-completed-date = Completed at
field-note = Note
field-parent = Parent
field-progress = Progress
group-total-score = Total Score
field-scores = Scores
field-total = Total
field-tags = Tags

# Table headers
table-id = ID
table-title = Title
table-type = Type
table-status = Status
table-info = Info
table-score = Score
last-modified = Last Edited

# Group progress
group-progress-series = Episodes
group-progress-chapters = Chapters
group-type = Group
group-entries = Entries

# Stats
stats-title = Stats
stats-total-entries = Total entries: { $count }
stats-total-groups = Total groups: { $count }
stats-by-type = By type:
stats-by-status = By status:
stats-scores = Scores:
stats-total = Total
stats-activity = Activity:
stats-book-chapters = Book: { $count } chapters
stats-comic-chapters = Comic: { $count } chapters
stats-film-hours = Film: { $hours } hours
stats-series-episodes = Series: { $count } episodes
stats-series-episodes-hours = Series: { $count } episodes | { $hours } hours
stats-videogame-hours = Video game: { $hours } hours
stats-boardgame-hours = Board game: { $hours } hours
stats-top-tags = Top tags:

# Validation errors
validation-empty-title = Entry { $id } has no title.
validation-duplicate-id = ID { $id } is used more than once.
validation-parent-not-found = Entry { $id } refers to missing group { $parent_id }.
validation-parent-is-media-item = Entry { $id } refers to entry { $parent_id }, which is not a group.
validation-media-type-mismatch = Entry { $id } has media type { $child_type }, but group { $parent_id } has type { $parent_type }.
validation-progress-exceeds-total = Entry { $id}: progress { $progress } exceeds the total of { $total }.
validation-completed-progress-mismatch = Entry { $id } is completed, but its progress is { $progress } instead of the total { $total }.
validation-media-specifics-mismatch = The media-specific data for entry { $id } does not match media type { $media_type }.
validation-unsupported-polish-rating = Entry { $id }: “Polish” is only valid for video games.
validation-invalid-duration = Entry { $id } has an invalid duration.
validation-invalid-hours = Entry { $id } has an invalid number of hours.
validation-invalid-total = Entry { $id } has an invalid total of 0.
validation-invalid-rating = Entry { $id }: rating for { $criterion } is { $value }, allowed range is 0 to 100.
validation-empty-tag = Entry { $id } has an empty tag.
validation-completed-date-mismatch = Entry { $id } must have a completed date exactly when its status is completed.
validation-unsupported-schema-version = JSON schema version { $found } is not supported; version { $expected } is required.

# Storage errors
storage-io-error = Could not access “{ $path }”: { $reason }
storage-invalid-json = Invalid JSON at line { $line }, column { $column}: { $message }
storage-validation-error = The list contains invalid entries:
storage-serialization-error = Could not serialize the list as JSON: { $message }

# CLI messages
error-prefix = Error: { $message }
error-empty-input = Input cannot be empty.
error-invalid-input = Invalid input.
error-invalid-rating = Invalid rating. Allowed values are 0 to 100.
error-invalid-rating-input = Invalid rating: { $detail }
error-invalid-media-type = Invalid media type.
error-invalid-status = Invalid status.
error-not-a-media-item = This command only works for media items, not groups.
delete-declined = Deletion cancelled.
added-entry = Entry with ID { $id } added.
added-group = Group with ID { $id } added.
entry-added-to-group = Entry { $id } added to group { $group_id }.
entry-left-group = Entry { $id } left its group.
updated-entry = Entry { $id } updated.
status-overridden = { $title }: requested status { $requested } was changed to { $actual } because progress is { $progress }/{ $total }.
rebuilt-entry = Entry rebuilt with ID { $id }.
updated-ratings = Ratings for entry { $id } updated.
updated-progress = Progress for entry { $id } updated.
deleted-entry = Entry { $id } deleted.
increment-prompt = Select entry to increment
no-recent-entries = No recently active entries found.
increment-success = { $title }: { $progress }
increment-change = Progress for { $title } increased from { $before } to { $after }.
increment-noop-zero = { $title } was not changed because the increment amount was zero.
increment-noop-at-max = { $title } is already at { $progress }; nothing changed.
increment-noop-at-zero = { $title } is already at { $progress }; nothing changed.
increment-noop-film-completed = { $title } is already completed; nothing changed.
increment-noop-film-not-completed = { $title } is not completed; nothing changed.
increment-noop = { $title } was not changed.
increment-film-completed = { $title } was marked as completed.
increment-film-returned-planned = { $title } was moved back to planned.
increment-status-changed = Status for { $title } changed from { $from } to { $to }.
increment-completed-date = { $title } was completed on { $date }.
search-prompt = Select entry to open
search-no-matches = No entries matched the search.
error-noninteractive-selection = Multiple matches found; use --first-match to select the first one.
config-updated = { $key } set to { $value }.
config-reset = Configuration reset to defaults.
error-invalid-shortlist-size = active-shortlist-size must be greater than 0.
error-invalid-language = Invalid language. Allowed values: en-US, de-DE.
error-invalid-rating-display = Invalid rating display mode. Allowed values: stars5, stars10, decimal10, halfstars, percent.
error-invalid-data-file = data-file must be a non-empty path.
error-invalid-list-display-mode = list-display-mode must be one of: compact, flat, all.
error-invalid-list-page-size = list-page-size must be a number greater than 0.
error-episode-runtime-series = --episode-runtime is only valid for series.
error-runtime-film = --runtime is only valid for films.
error-playtime-game = --playtime is only valid for video and board games.
error-total-type = --total is only valid for series, books, and comics.
error-value-type = --value is only valid for series, books, and comics.
error-progress-type = --value/--total are only valid for series, books, and comics.
error-specific-field-mismatch = { $field } is not valid for { $media_type }.
error-progress-not-supported = Progress is not valid for { $media_type }.
error-duplicate-group-id = Duplicate original group id { $id } in import.
error-config-load = Could not load configuration at { $path }: { $detail }
error-config-save = Could not save configuration at { $path }: { $detail }
error-config-path = Could not resolve configuration path: { $detail }
error-utility = { $detail }
field-episode-runtime = Episode runtime
field-runtime = Runtime
field-playtime = Playtime
error-storage-hint = Check the configured data file with `medialist config get data-file` and change it with `medialist config set data-file <path>`.
warning-editor-unavailable = Editor unavailable; note was not saved.
error-missing-value = A value is required. Use interactive mode or provide one on the command line.
update-preview-header = Would update entry { $id }:
update-confirm-prompt = Apply these changes?
update-cancelled = Update cancelled.

import-error-json = Invalid JSON
import-error-media-type = Invalid media type
import-error-status = Invalid status
import-error = Import error
import-imported = Imported
import-progress = Importing...
import-summary = Import complete
import-some-failed = Some imports failed

no-tags = No tags.
error-tag-set-exclusive = --set cannot be combined with --add or --remove.

# Units
unit-minutes = min
unit-hours = h
unit-unknown = ?
group-contains = contains: { $count }

# Editor template
editor-note-for = Note for "{ $title }" ({ $type })
editor-status = Status
editor-write-below = --- Write your note below this line ---
editor-lines-ignored = Lines starting with # are ignored

# Localization helpers
exported-to = Exported to { $path }
error-entry-not-found = Entry { $id } was not found. Use medialist list to see available entries.
error-not-a-group = Entry { $id } is not a group.
error-unsupported-progress = Entry { $id } does not support progress tracking.
error-no-progress = Entry { $id } has no progress to increment.
error-no-eligible-entries = No entries match the increment criteria.
error-group-has-children = Group { $id } cannot be deleted while entries refer to it.
error-same-media-type = Entry { $id } already has the requested media type.
error-media-type-immutable = Media type cannot be changed; use rebuild.
error-group-not-empty = Group { $id } cannot be rebuilt while it has children.
error-entry-has-parent = Entry { $id } already has a parent group.
error-group-media-type-mismatch = Entry { $id } media type does not match the group.
error-entry-not-in-group = Entry { $id } is not in a group.
error-rating-outside = Rating for { $criterion } is outside the range for display mode { $mode }.
error-confirmation = Could not obtain deletion confirmation: { $detail }
error-id-exhausted = No more entry IDs are available.
did-you-mean = Did you mean { $name }?

# Note templates
note-template-film =
    Concept: How compelling are the film’s ideas, characters, themes, and conflicts?
    Composition: How convincingly are the story and characters developed and connected? How well do the pacing, internal consistency, and payoffs work?
    Presentation: How effectively do the direction, performances, cinematography, editing, music, sound, production design, and atmosphere bring the content to life?
    Personal impression: How strongly does the film resonate with me personally? How much does it move or excite me, and how much would I want to watch it again?

note-template-series =
    Concept: How compelling are the series’ ideas, characters, themes, and conflicts?
    Composition: How convincingly do the story and characters develop across episodes? How well do the pacing, continuity, and payoffs work?
    Presentation: How effectively do the direction, performances, cinematography, editing, music, sound, production design, and atmosphere bring the content to life?
    Personal impression: How strongly does the series resonate with me personally? How attached do I feel to it, and how much do I want to keep watching or revisit it?

note-template-book =
    Concept: How compelling are the book’s ideas, characters, themes, and conflicts?
    Composition: How convincingly are the story and characters developed and connected? How well do the structure, pacing, internal consistency, and payoffs work?
    Presentation: How effectively do the language, narrative voice, style, rhythm, dialogue, and vividness convey the content?
    Personal impression: How strongly does the book resonate with me personally? How much does it move or engage me, and how much would I want to read it again?

note-template-comic =
    Concept: How compelling are the comic’s ideas, characters, themes, and conflicts?
    Composition: How convincingly are the story and characters developed and connected? How well do the structure, pacing, internal consistency, and payoffs work?
    Presentation: How effectively do the art style, panel composition, page flow, lettering, and visual storytelling convey the content?
    Personal impression: How strongly does the comic resonate with me personally? How much does it move or excite me, and how much would I want to read it again?

note-template-video-game =
    Concept: How compelling are the game’s ideas, characters, themes, conflicts, and gameplay mechanics?
    Composition: How convincingly are the story, characters, and gameplay developed and connected? How well do the progression, variety, difficulty curve, and payoffs work?
    Presentation: How effectively do the art style, animation, music, sound design, staging, and atmosphere bring the content to life?
    Polish: How reliable and comfortable is the game to use? How good are its performance, stability, loading times, camera, controls, save points, and accessibility? How much do bugs disrupt the experience?
    Personal impression: How strongly does the game resonate with me personally? How engaging is it, and how much do I want to keep playing or experience it again?

note-template-board-game =
    Concept: How compelling are the game’s ideas, themes, conflicts, and mechanics?
    Composition: How convincingly do the rules and mechanics work together? How well do the flow, variety, balance, and play time work?
    Presentation: How effectively do the graphics, symbols, components, and readability communicate the content and theme?
    Personal impression: How strongly does the game resonate with me personally? How much do I enjoy playing it, and how much would I want to play it again?
