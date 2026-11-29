//! Rating aggregation and group score calculations.

use crate::domain::{MediaItem, MediaSpecifics, MediaType, Rating, Scores};
use crate::media_config::{Criterion, criteria_for};

/// Calculates a weighted score from the ratings available for this media type.
/// Missing ratings are excluded, and the remaining weights are renormalized.
/// Ratings are 0-100. Returns score as 0-100.
#[must_use]
pub fn total_score(scores: &Scores, media_type: MediaType) -> Option<f64> {
    let mut weighted_sum = 0.0;
    let mut available_weight = 0_u32;

    for &(criterion, weight) in criteria_for(media_type) {
        if let Some(rating) = rating_forating(scores, criterion) {
            weighted_sum = f64::mul_add(f64::from(rating.value()), f64::from(weight), weighted_sum);
            available_weight += weight;
        }
    }

    if available_weight == 0 {
        None
    } else {
        Some(weighted_sum / f64::from(available_weight))
    }
}

/// Calculates the median rating for each criterion across the children
/// that have a rating for that criterion.
///
/// For an even number of ratings, the two middle values are averaged;
/// exact halves round up.
#[must_use]
pub fn group_scores(children: &[MediaItem]) -> Scores {
    Scores {
        concept: median_rating(children.iter().map(|entry| entry.scores.concept)),
        composition: median_rating(children.iter().map(|entry| entry.scores.composition)),
        presentation: median_rating(children.iter().map(|entry| entry.scores.presentation)),
        polish: median_rating(children.iter().map(|entry| entry.scores.polish)),
        personal: median_rating(children.iter().map(|entry| entry.scores.personal)),
    }
}

/// Progress across a group's children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupProgress {
    /// Series watch progress.
    Series {
        /// Watched episodes.
        watched: u64,
        /// Total episodes, if known.
        total: Option<u64>,
    },
    /// Chapter read progress.
    Chapters {
        /// Chapters read.
        read: u64,
        /// Total chapters, if known.
        total: Option<u64>,
    },
}

/// Duration across a group's children.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GroupDuration {
    /// Film duration in minutes.
    FilmMinutes(u64),
    /// Series watch time in minutes.
    SeriesWatchTimeMinutes(u64),
    /// Game hours.
    GameHours(f64),
}

/// Group aggregation error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAggregateError {
    /// Mixed media types.
    MixedMediaTypes,
    /// Specifics mismatch.
    SpecificsMismatch,
}

/// Sums the media-specific progress of a group's children.
/// Films and games do not have a progress counter in the current domain model.
///
/// # Errors
/// Returns `GroupAggregateError::MixedMediaTypes` or `SpecificsMismatch` for inconsistent children.
pub fn group_progress(
    children: &[MediaItem],
) -> Result<Option<GroupProgress>, GroupAggregateError> {
    let Some(media_type) = group_media_type(children)? else {
        return Ok(None);
    };

    let progress = match media_type {
        MediaType::Series => {
            let mut watched = 0_u64;
            let mut totals = Vec::with_capacity(children.len());

            for child in children {
                let MediaSpecifics::Series {
                    watched: child_watched,
                    total,
                    ..
                } = &child.specifics
                else {
                    return Err(GroupAggregateError::SpecificsMismatch);
                };

                watched += u64::from(*child_watched);
                totals.push(*total);
            }

            let total = if totals.iter().all(Option::is_some) {
                sum_known_totals(totals.into_iter())
            } else {
                None
            };

            GroupProgress::Series { watched, total }
        }
        MediaType::Book | MediaType::Comic => {
            let mut read = 0_u64;
            let mut totals = Vec::with_capacity(children.len());

            for child in children {
                let (child_read, total) = match (&child.media_type, &child.specifics) {
                    (MediaType::Book, MediaSpecifics::Book { read, total })
                    | (MediaType::Comic, MediaSpecifics::Comic { read, total }) => (*read, *total),
                    _ => return Err(GroupAggregateError::SpecificsMismatch),
                };

                read += u64::from(child_read);
                totals.push(total);
            }

            let total = if totals.iter().all(Option::is_some) {
                sum_known_totals(totals.into_iter())
            } else {
                None
            };

            GroupProgress::Chapters { read, total }
        }
        MediaType::Film | MediaType::VideoGame | MediaType::BoardGame => return Ok(None),
    };

    Ok(Some(progress))
}

/// Sums durations for films and games. Series watch time is calculated from
/// watched episodes and episode runtime for later statistics.
///
/// # Errors
/// Returns `GroupAggregateError::MixedMediaTypes` or `SpecificsMismatch` for inconsistent children.
pub fn group_duration(
    children: &[MediaItem],
) -> Result<Option<GroupDuration>, GroupAggregateError> {
    let Some(media_type) = group_media_type(children)? else {
        return Ok(None);
    };

    let duration = match media_type {
        MediaType::Film => {
            let mut minutes = 0_u64;

            for child in children {
                let MediaSpecifics::Film { duration_min } = &child.specifics else {
                    return Err(GroupAggregateError::SpecificsMismatch);
                };

                minutes += u64::from(*duration_min);
            }

            Some(GroupDuration::FilmMinutes(minutes))
        }
        MediaType::Series => {
            let mut minutes = 0_u64;

            for child in children {
                let MediaSpecifics::Series {
                    watched,
                    episode_duration_min,
                    ..
                } = &child.specifics
                else {
                    return Err(GroupAggregateError::SpecificsMismatch);
                };

                // A missing runtime means the watch-time total is unknown.
                let Some(episode_duration_min) = episode_duration_min else {
                    return Ok(None);
                };

                minutes += u64::from(*watched) * u64::from(*episode_duration_min);
            }

            Some(GroupDuration::SeriesWatchTimeMinutes(minutes))
        }
        MediaType::VideoGame | MediaType::BoardGame => {
            let mut hours = 0.0_f64;

            for child in children {
                let child_hours = match (&child.media_type, &child.specifics) {
                    (MediaType::VideoGame, MediaSpecifics::VideoGame { hours })
                    | (MediaType::BoardGame, MediaSpecifics::BoardGame { hours }) => *hours,
                    _ => return Err(GroupAggregateError::SpecificsMismatch),
                };

                hours += f64::from(child_hours);
            }

            Some(GroupDuration::GameHours(hours))
        }
        MediaType::Book | MediaType::Comic => None,
    };

    Ok(duration)
}

fn median_rating(ratings: impl Iterator<Item = Option<Rating>>) -> Option<Rating> {
    let mut values: Vec<Rating> = ratings.flatten().collect();

    if values.is_empty() {
        return None;
    }

    values.sort_by_key(|rating| rating.value());
    let middle = values.len() / 2;

    let median = if values.len() % 2 == 1 {
        values[middle]
    } else {
        // Ceiling of the mean of the two middle values: exact halves round up.
        Rating::new(
            (u16::from(values[middle - 1].value()) + u16::from(values[middle].value())).div_ceil(2)
                as u8,
        )
    };

    Some(median)
}

const fn rating_forating(scores: &Scores, criterion: Criterion) -> Option<Rating> {
    match criterion {
        Criterion::Concept => scores.concept,
        Criterion::Composition => scores.composition,
        Criterion::Presentation => scores.presentation,
        Criterion::Polish => scores.polish,
        Criterion::Personal => scores.personal,
    }
}

fn group_media_type(children: &[MediaItem]) -> Result<Option<MediaType>, GroupAggregateError> {
    let Some(first) = children.first() else {
        return Ok(None);
    };

    if children
        .iter()
        .any(|child| child.media_type != first.media_type)
    {
        return Err(GroupAggregateError::MixedMediaTypes);
    }

    Ok(Some(first.media_type))
}

fn sum_known_totals(totals: impl Iterator<Item = Option<u32>>) -> Option<u64> {
    let mut sum = 0_u64;

    for total in totals {
        // If any child's total is unknown, the group's total is unknown too.
        sum += u64::from(total?);
    }

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rating(value: u8) -> Rating {
        Rating::new(value)
    }

    #[test]
    fn total_score_uses_only_rated_applicable_criteria() {
        let scores = Scores {
            concept: Some(rating(80)),
            composition: Some(rating(40)),
            presentation: None,
            polish: Some(rating(20)),
            personal: None,
        };

        // Film weights for the rated criteria are 15 and 30.
        // (80 * 15 + 40 * 30) / (15 + 30) = (1200 + 1200) / 45 = 53.33...
        assert!(
            (total_score(&scores, MediaType::Film).unwrap() - 53.333_333_333_333_336).abs() < 1e-10
        );
    }

    #[test]
    fn one_rated_criterion_produces_that_rating() {
        let scores = Scores {
            concept: None,
            composition: None,
            presentation: Some(rating(60)),
            polish: None,
            personal: None,
        };

        assert_eq!(total_score(&scores, MediaType::Film), Some(60.0));
    }

    #[test]
    fn no_ratings_produces_none() {
        assert_eq!(total_score(&Scores::default(), MediaType::Film), None);
    }

    #[test]
    fn empty_group_has_no_scores() {
        assert_eq!(group_scores(&[]), Scores::default());
    }
    #[test]
    fn group_median_rounds_exact_halves_up() {
        let children = [
            MediaItem {
                scores: Scores {
                    concept: Some(rating(40)),
                    ..Scores::default()
                },
                ..test_entry()
            },
            MediaItem {
                scores: Scores {
                    concept: Some(rating(60)),
                    ..Scores::default()
                },
                ..test_entry()
            },
        ];

        assert_eq!(group_scores(&children).concept, Some(rating(50)));
    }
    #[test]
    fn group_progress_sums_series_episodes() {
        let children = [
            MediaItem {
                specifics: MediaSpecifics::Series {
                    watched: 4,
                    total: Some(8),
                    episode_duration_min: Some(45),
                },
                ..test_entry()
            },
            MediaItem {
                id: 2,
                specifics: MediaSpecifics::Series {
                    watched: 3,
                    total: Some(7),
                    episode_duration_min: Some(45),
                },
                ..test_entry()
            },
        ];

        assert_eq!(
            group_progress(&children),
            Ok(Some(GroupProgress::Series {
                watched: 7,
                total: Some(15),
            }))
        );
    }

    #[test]
    fn group_duration_calculates_series_watch_time_from_watched_episodes() {
        let children = [
            MediaItem {
                specifics: MediaSpecifics::Series {
                    watched: 4,
                    total: Some(8),
                    episode_duration_min: Some(45),
                },
                ..test_entry()
            },
            MediaItem {
                id: 2,
                specifics: MediaSpecifics::Series {
                    watched: 3,
                    total: Some(7),
                    episode_duration_min: Some(30),
                },
                ..test_entry()
            },
        ];

        assert_eq!(
            group_duration(&children),
            Ok(Some(GroupDuration::SeriesWatchTimeMinutes(270)))
        );
    }

    #[test]
    fn group_progress_returns_unknown_total_if_any_child_total_is_unknown() {
        let children = [
            MediaItem {
                specifics: MediaSpecifics::Book {
                    read: 4,
                    total: Some(10),
                },
                media_type: MediaType::Book,
                ..test_entry()
            },
            MediaItem {
                id: 2,
                specifics: MediaSpecifics::Book {
                    read: 3,
                    total: None,
                },
                media_type: MediaType::Book,
                ..test_entry()
            },
        ];

        assert_eq!(
            group_progress(&children),
            Ok(Some(GroupProgress::Chapters {
                read: 7,
                total: None,
            }))
        );
    }

    #[test]
    fn group_aggregates_reject_mixed_media_types() {
        let children = [
            test_entry(),
            MediaItem {
                id: 2,
                media_type: MediaType::Film,
                specifics: MediaSpecifics::Film { duration_min: 90 },
                ..test_entry()
            },
        ];

        assert_eq!(
            group_progress(&children),
            Err(GroupAggregateError::MixedMediaTypes)
        );
        assert_eq!(
            group_duration(&children),
            Err(GroupAggregateError::MixedMediaTypes)
        );
    }

    #[test]
    fn unknown_child_total_makes_group_total_unknown() {
        let mut first = test_entry();
        first.specifics = crate::domain::MediaSpecifics::Series {
            watched: 5,
            total: Some(5),
            episode_duration_min: None,
        };
        let mut second = test_entry();
        second.specifics = crate::domain::MediaSpecifics::Series {
            watched: 5,
            total: None,
            episode_duration_min: None,
        };

        assert_eq!(
            group_progress(&[first, second]),
            Ok(Some(GroupProgress::Series {
                watched: 10,
                total: None,
            }))
        );
    }

    fn test_entry() -> MediaItem {
        MediaItem {
            id: 1,
            title: "Test episode".to_string(),
            media_type: MediaType::Series,
            status: crate::domain::Status::Completed,
            release_year: None,
            completed_date: None,
            scores: Scores::default(),
            specifics: crate::domain::MediaSpecifics::Series {
                watched: 1,
                total: Some(1),
                episode_duration_min: Some(45),
            },
            note: None,
            parent_id: None,
            tags: Vec::new(),
            created: time::OffsetDateTime::from_unix_timestamp(0).unwrap(),
            last_modified: time::OffsetDateTime::from_unix_timestamp(0).unwrap(),
        }
    }
}
