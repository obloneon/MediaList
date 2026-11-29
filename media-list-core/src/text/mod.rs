//! Localized user-facing text and error formatting.

use crate::domain::MediaType;
use crate::storage::StorageError;
use crate::validation::ValidationError;
use fluent::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

const DE_FTL: &str = include_str!("../../../locales/de-DE/main.ftl");
const EN_FTL: &str = include_str!("../../../locales/en-US/main.ftl");

/// Text.
pub struct Text {
    selected: FluentBundle<FluentResource>,
    fallback: FluentBundle<FluentResource>,
}

impl Text {
    /// Creates a text representation for the specified language.
    /// English is used for unknown or invalid languages.
    #[must_use]
    pub fn new(language: &str) -> Self {
        let fallback = make_bundle("en-US", EN_FTL);

        let selected = match language.to_lowercase().as_str() {
            "de" | "de-de" => make_bundle("de-DE", DE_FTL),
            _ => make_bundle("en-US", EN_FTL),
        };

        Self { selected, fallback }
    }

    /// Returns a message without variables.
    pub fn message(&self, id: &str) -> String {
        self.message_with_args(id, &[])
    }

    /// Returns a message with named text variables.
    ///
    /// Example: `text.message_with_args("confirm-delete", &[("title", "Dune")])`
    pub fn message_with_args(&self, id: &str, args: &[(&str, &str)]) -> String {
        let mut fluent_args = FluentArgs::new();

        for (name, value) in args {
            fluent_args.set(*name, *value);
        }

        if let Some(message) = format_message(&self.selected, id, &fluent_args) {
            return message;
        }

        format_message(&self.fallback, id, &fluent_args)
            .unwrap_or_else(|| format!("[missing text: {id}]"))
    }

    /// Formats a validation error using the selected language, with English fallback.
    pub fn validation_error(&self, error: &ValidationError) -> String {
        let (message_id, owned_args): (&str, Vec<(String, String)>) = match error {
            ValidationError::EmptyTitle { id } => (
                "validation-empty-title",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::DuplicateId { id } => (
                "validation-duplicate-id",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::ParentNotFound { id, parent_id } => (
                "validation-parent-not-found",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("parent_id".to_string(), parent_id.to_string()),
                ],
            ),
            ValidationError::ParentIsMediaItem { id, parent_id } => (
                "validation-parent-is-media-item",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("parent_id".to_string(), parent_id.to_string()),
                ],
            ),
            ValidationError::MediaTypeMismatch {
                id,
                parent_id,
                child_type,
                parent_type,
            } => (
                "validation-media-type-mismatch",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("parent_id".to_string(), parent_id.to_string()),
                    ("child_type".to_string(), self.media_type_name(*child_type)),
                    (
                        "parent_type".to_string(),
                        self.media_type_name(*parent_type),
                    ),
                ],
            ),
            ValidationError::ProgressExceedsTotal {
                id,
                progress,
                total,
            } => (
                "validation-progress-exceeds-total",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("progress".to_string(), progress.to_string()),
                    ("total".to_string(), total.to_string()),
                ],
            ),
            ValidationError::CompletedProgressMismatch {
                id,
                progress,
                total,
            } => (
                "validation-completed-progress-mismatch",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("progress".to_string(), progress.to_string()),
                    ("total".to_string(), total.to_string()),
                ],
            ),
            ValidationError::MediaSpecificsMismatch { id, media_type } => (
                "validation-media-specifics-mismatch",
                vec![
                    ("id".to_string(), id.to_string()),
                    ("media_type".to_string(), self.media_type_name(*media_type)),
                ],
            ),
            ValidationError::UnsupportedPolishRating { id } => (
                "validation-unsupported-polish-rating",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::InvalidDuration { id } => (
                "validation-invalid-duration",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::InvalidHours { id } => (
                "validation-invalid-hours",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::InvalidTotal { id } => (
                "validation-invalid-total",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::InvalidRating {
                id,
                criterion,
                value,
            } => (
                "validation-invalid-rating",
                vec![
                    ("id".to_string(), id.to_string()),
                    (
                        "criterion".to_string(),
                        self.message(criterion.translation_key()),
                    ),
                    ("value".to_string(), value.to_string()),
                ],
            ),
            ValidationError::EmptyTag { id } => (
                "validation-empty-tag",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::CompletedDateMismatch { id } => (
                "validation-completed-date-mismatch",
                vec![("id".to_string(), id.to_string())],
            ),
            ValidationError::UnsupportedSchemaVersion { found, expected } => (
                "validation-unsupported-schema-version",
                vec![
                    ("found".to_string(), found.to_string()),
                    ("expected".to_string(), expected.to_string()),
                ],
            ),
        };

        let args: Vec<(&str, &str)> = owned_args
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();

        self.message_with_args(message_id, &args)
    }

    fn media_type_name(&self, media_type: MediaType) -> String {
        let message_id = match media_type {
            MediaType::Film => "media-film",
            MediaType::Series => "media-series",
            MediaType::Book => "media-book",
            MediaType::Comic => "media-comic",
            MediaType::VideoGame => "media-video-game",
            MediaType::BoardGame => "media-board-game",
        };

        self.message(message_id)
    }
    /// Formats a storage error using the selected language, with English fallback.
    pub fn storage_error(&self, error: &StorageError) -> String {
        match error {
            StorageError::Io { path, source } => self.message_with_args(
                "storage-io-error",
                &[
                    ("path", &path.display().to_string()),
                    ("reason", &source.to_string()),
                ],
            ),

            StorageError::InvalidJson {
                line,
                column,
                message,
            } => self.message_with_args(
                "storage-invalid-json",
                &[
                    ("line", &line.to_string()),
                    ("column", &column.to_string()),
                    ("message", message),
                ],
            ),

            StorageError::Validation(errors) => {
                let details = errors
                    .iter()
                    .map(|error| self.validation_error(error))
                    .collect::<Vec<_>>()
                    .join("\n");

                format!("{}\n{details}", self.message("storage-validation-error"))
            }

            StorageError::Serialization(message) => {
                self.message_with_args("storage-serialization-error", &[("message", message)])
            }
        }
    }
}

fn make_bundle(language: &str, source: &str) -> FluentBundle<FluentResource> {
    let language: LanguageIdentifier = language
        .parse()
        .expect("die fest eingebaute Sprachkennung muss gültig sein");

    let resource = FluentResource::try_new(source.to_owned())
        .unwrap_or_else(|(_, errors)| panic!("Fehler in der Übersetzungsdatei: {errors:?}"));

    let mut bundle = FluentBundle::new(vec![language]);
    bundle
        .add_resource(resource)
        .expect("eine Übersetzungsressource darf nur einmal hinzugefügt werden");

    bundle
}

fn format_message(
    bundle: &FluentBundle<FluentResource>,
    id: &str,
    args: &FluentArgs<'_>,
) -> Option<String> {
    let message = bundle.get_message(id)?;
    let pattern = message.value()?;

    let mut errors = Vec::new();
    let value = bundle.format_pattern(pattern, Some(args), &mut errors);

    if !errors.is_empty() {
        eprintln!("Fehler beim Formatieren der Nachricht „{id}“: {errors:?}");
    }

    // Fluent wraps placeables in Unicode bidi-isolation marks (U+2066..=U+2069).
    // They are invisible in terminals but show up literally in some editors.
    let cleaned: String = value
        .chars()
        .filter(|c| !matches!(*c, '\u{2066}'..='\u{2069}'))
        .collect();
    Some(cleaned)
}

#[cfg(test)]
mod tests {
    use super::Text;

    #[test]
    fn returns_german_message() {
        let text = Text::new("de-DE");
        assert_eq!(text.message("app-title"), "Medienliste");
    }

    #[test]
    fn returns_english_message() {
        let text = Text::new("en-US");
        assert_eq!(text.message("app-title"), "Media List");
    }

    #[test]
    fn inserts_message_arguments() {
        let text = Text::new("de-DE");
        let result = text.message_with_args("confirm-delete", &[("title", "Dune")]);

        assert_eq!(result, "Eintrag „Dune“ wirklich löschen?");
    }

    #[test]
    fn strips_bidi_isolation_marks() {
        let text = Text::new("en-US");
        let result =
            text.message_with_args("editor-note-for", &[("title", "Dune"), ("type", "Book")]);
        assert!(!result.contains('\u{2068}'));
        assert!(!result.contains('\u{2069}'));
    }

    #[test]
    fn language_matching_is_case_insensitive() {
        let text = Text::new("de-de");
        assert_eq!(text.message("app-title"), "Medienliste");
    }

    #[test]
    fn unknown_language_falls_back_to_english() {
        let text = Text::new("fr-FR");
        assert_eq!(text.message("app-title"), "Media List");
    }

    #[test]
    fn unknown_message_returns_visible_fallback() {
        let text = Text::new("en-US");
        assert_eq!(
            text.message("does-not-exist"),
            "[missing text: does-not-exist]"
        );
    }

    #[test]
    fn validation_criterion_is_localized() {
        let text = Text::new("de-DE");
        let error = crate::validation::ValidationError::InvalidRating {
            id: 1,
            criterion: crate::media_config::Criterion::Concept,
            value: 101,
        };
        let message = text.validation_error(&error);
        assert!(message.contains("Konzept"));
        assert!(!message.contains("concept"));
    }

    #[test]
    fn formats_validation_error_in_selected_language() {
        let text = Text::new("en-US");
        let error = crate::validation::ValidationError::InvalidTotal { id: 7 };

        assert_eq!(
            text.validation_error(&error),
            "Entry 7 has an invalid total of 0."
        );
    }

    #[test]
    fn localizes_media_types_in_validation_errors() {
        let text = Text::new("de-DE");
        let error = crate::validation::ValidationError::MediaSpecificsMismatch {
            id: 4,
            media_type: crate::domain::MediaType::VideoGame,
        };

        assert_eq!(
            text.validation_error(&error),
            "Die medienspezifischen Daten von Eintrag 4 passen nicht zum Medientyp Videospiel."
        );
    }
}
