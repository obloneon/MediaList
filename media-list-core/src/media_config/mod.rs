//! Per-media-type scoring criteria, note templates, and additional fields.

use crate::domain::MediaType;

/// Scoring criterion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Criterion {
    /// Concept.
    Concept,
    /// Composition.
    Composition,
    /// Presentation.
    Presentation,
    /// Polish.
    Polish,
    /// Personal.
    Personal,
}

impl Criterion {
    /// Localization key.
    #[must_use]
    pub const fn translation_key(self) -> &'static str {
        match self {
            Self::Concept => "criterion-concept",
            Self::Composition => "criterion-composition",
            Self::Presentation => "criterion-presentation",
            Self::Polish => "criterion-polish",
            Self::Personal => "criterion-personal",
        }
    }
}

/// Additional media-specific field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdditionalField {
    /// Runtime minutes.
    RuntimeMinutes,
    /// Episodes watched.
    EpisodesWatched,
    /// Total episodes.
    TotalEpisodes,
    /// Episode runtime minutes.
    EpisodeRuntimeMinutes,
    /// Chapters read.
    ChaptersRead,
    /// Total chapters.
    TotalChapters,
    /// Hours played.
    HoursPlayed,
}

impl AdditionalField {
    /// Localization key.
    #[must_use]
    pub const fn translation_key(self) -> &'static str {
        match self {
            Self::RuntimeMinutes => "field-runtime-minutes",
            Self::EpisodesWatched => "field-episodes-watched",
            Self::TotalEpisodes => "field-total-episodes",
            Self::EpisodeRuntimeMinutes => "field-episode-runtime-minutes",
            Self::ChaptersRead => "field-chapters-read",
            Self::TotalChapters => "field-total-chapters",
            Self::HoursPlayed => "field-hours-played",
        }
    }
}

/// Configuration for one media type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaConfig {
    /// Criteria.
    pub criteria: &'static [(Criterion, u32)],
    /// Note template key.
    pub note_template_key: &'static str,
    /// Additional fields.
    pub additional_fields: &'static [AdditionalField],
}

const STANDARD_CRITERIA: &[(Criterion, u32)] = &[
    (Criterion::Concept, 15),
    (Criterion::Composition, 30),
    (Criterion::Presentation, 25),
    (Criterion::Personal, 30),
];

const VIDEO_GAME_CRITERIA: &[(Criterion, u32)] = &[
    (Criterion::Concept, 15),
    (Criterion::Composition, 25),
    (Criterion::Presentation, 20),
    (Criterion::Polish, 10),
    (Criterion::Personal, 30),
];

const FILM_FIELDS: &[AdditionalField] = &[AdditionalField::RuntimeMinutes];

const SERIES_FIELDS: &[AdditionalField] = &[
    AdditionalField::EpisodesWatched,
    AdditionalField::TotalEpisodes,
    AdditionalField::EpisodeRuntimeMinutes,
];

const CHAPTER_FIELDS: &[AdditionalField] = &[
    AdditionalField::ChaptersRead,
    AdditionalField::TotalChapters,
];

const HOURS_FIELDS: &[AdditionalField] = &[AdditionalField::HoursPlayed];

const FILM_CONFIG: MediaConfig = MediaConfig {
    criteria: STANDARD_CRITERIA,
    note_template_key: "note-template-film",
    additional_fields: FILM_FIELDS,
};

const SERIES_CONFIG: MediaConfig = MediaConfig {
    criteria: STANDARD_CRITERIA,
    note_template_key: "note-template-series",
    additional_fields: SERIES_FIELDS,
};

const BOOK_CONFIG: MediaConfig = MediaConfig {
    criteria: STANDARD_CRITERIA,
    note_template_key: "note-template-book",
    additional_fields: CHAPTER_FIELDS,
};

const COMIC_CONFIG: MediaConfig = MediaConfig {
    criteria: STANDARD_CRITERIA,
    note_template_key: "note-template-comic",
    additional_fields: CHAPTER_FIELDS,
};

const VIDEO_GAME_CONFIG: MediaConfig = MediaConfig {
    criteria: VIDEO_GAME_CRITERIA,
    note_template_key: "note-template-video-game",
    additional_fields: HOURS_FIELDS,
};

const BOARD_GAME_CONFIG: MediaConfig = MediaConfig {
    criteria: STANDARD_CRITERIA,
    note_template_key: "note-template-board-game",
    additional_fields: HOURS_FIELDS,
};

/// Configuration for a media type.
#[must_use]
pub const fn config_for(media_type: MediaType) -> &'static MediaConfig {
    match media_type {
        MediaType::Film => &FILM_CONFIG,
        MediaType::Series => &SERIES_CONFIG,
        MediaType::Book => &BOOK_CONFIG,
        MediaType::Comic => &COMIC_CONFIG,
        MediaType::VideoGame => &VIDEO_GAME_CONFIG,
        MediaType::BoardGame => &BOARD_GAME_CONFIG,
    }
}

/// Criteria for a media type.
#[must_use]
pub const fn criteria_for(media_type: MediaType) -> &'static [(Criterion, u32)] {
    config_for(media_type).criteria
}

/// Note template key for a media type.
#[must_use]
pub const fn note_template_key_for(media_type: MediaType) -> &'static str {
    config_for(media_type).note_template_key
}

/// Additional fields for a media type.
#[must_use]
pub const fn additional_fields_for(media_type: MediaType) -> &'static [AdditionalField] {
    config_for(media_type).additional_fields
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEDIA_TYPES: [MediaType; 6] = [
        MediaType::Film,
        MediaType::Series,
        MediaType::Book,
        MediaType::Comic,
        MediaType::VideoGame,
        MediaType::BoardGame,
    ];

    #[test]
    fn every_media_type_has_criteria_that_total_100() {
        for media_type in MEDIA_TYPES {
            let total: u32 = criteria_for(media_type)
                .iter()
                .map(|(_, weight)| weight)
                .sum();

            assert_eq!(total, 100, "{media_type:?}");
        }
    }

    #[test]
    fn polish_is_only_used_for_video_games() {
        for media_type in MEDIA_TYPES {
            let has_polish = criteria_for(media_type)
                .iter()
                .any(|(criterion, _)| *criterion == Criterion::Polish);

            assert_eq!(has_polish, media_type == MediaType::VideoGame);
        }
    }

    #[test]
    fn books_and_comics_track_chapters() {
        for media_type in [MediaType::Book, MediaType::Comic] {
            let fields = additional_fields_for(media_type);

            assert!(fields.contains(&AdditionalField::ChaptersRead));
            assert!(fields.contains(&AdditionalField::TotalChapters));
            assert!(!fields.contains(&AdditionalField::RuntimeMinutes));
        }
    }

    #[test]
    fn every_media_type_has_a_note_template_key() {
        for media_type in MEDIA_TYPES {
            assert!(note_template_key_for(media_type).starts_with("note-template-"));
        }
    }
}
