//! Filtering, sorting, and display-mode handling for list queries.

use crate::domain::{Entry, MediaItem, MediaList, MediaType, Status};
use crate::scoring::{group_scores, total_score};
use std::cmp::Ordering;

/// Filters entries without modifying the source list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// Media type.
    pub media_type: Option<MediaType>,
    /// Status.
    pub status: Option<Status>,
    /// Search text.
    pub search_text: Option<String>,
    /// Tags.
    pub tags: Option<Vec<String>>,
}

/// Controls how groups and their children appear in query results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListDisplayMode {
    /// Show standalone `media_items` and groups. Groups are shown without
    /// child rows, but their children are attached for group info.
    #[default]
    Compact,
    /// Show all `media_items` as independent results. Groups are hidden.
    Flat,
    /// Show groups with their children indented beneath them, plus standalone `media_items`.
    All,
}

/// Selects the ordering for query results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    /// Media type.
    MediaType,
    /// Status.
    Status,
    /// Highest score first. Entries without a score are placed last.
    #[default]
    TotalScore,
    /// Most recently modified first. Groups sort by their most recently
    /// modified child (fallback: own timestamp). Ties break by ascending ID.
    LastModified,
}

/// One result row. In group mode, children are attached to the group rather
/// than emitted as separate rows.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct QueryResult {
    /// Entry.
    pub entry: Entry,
    /// Children.
    pub children: Vec<MediaItem>,
}

/// Filters and sorts a list into a new result set.
///
/// The source list is never modified. A status filter hides groups and returns
/// matching `media_items` independently, including `media_items` that belong to groups.
#[must_use]
pub fn query(
    list: &MediaList,
    filter: &Filter,
    list_display_mode: ListDisplayMode,
    sort_key: SortKey,
) -> Vec<QueryResult> {
    let search = normalized_search(filter.search_text.as_deref());
    let media_items = list
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::MediaItem(media_item) => Some(media_item),
            Entry::Group(_) => None,
        })
        .collect::<Vec<_>>();

    // Status and tag filters apply to media items. Groups cannot represent
    // those filters faithfully, so fall back to flat results.
    let list_display_mode = if filter.status.is_some() || filter.tags.is_some() {
        ListDisplayMode::Flat
    } else {
        list_display_mode
    };

    let mut results = Vec::new();

    match list_display_mode {
        ListDisplayMode::Flat => {
            // Show all media_items as independent results (hide groups)
            for &media_item in &media_items {
                if media_item_matches(media_item, filter, search.as_deref()) {
                    results.push(QueryResult {
                        entry: Entry::MediaItem(media_item.clone()),
                        children: Vec::new(),
                    });
                }
            }
        }
        ListDisplayMode::Compact => {
            // Show standalone media_items (no parent group) and groups without children
            for entry in &list.entries {
                match entry {
                    Entry::MediaItem(media_item) if media_item.parent_id.is_none() => {
                        if media_item_matches(media_item, filter, search.as_deref()) {
                            results.push(QueryResult {
                                entry: Entry::MediaItem(media_item.clone()),
                                children: Vec::new(),
                            });
                        }
                    }
                    Entry::Group(group) => {
                        if filter
                            .media_type
                            .is_some_and(|media_type| media_type != group.media_type)
                        {
                            continue;
                        }

                        let media_items: Vec<&MediaItem> = list
                            .entries
                            .iter()
                            .filter_map(|entry| match entry {
                                Entry::MediaItem(item) if item.parent_id == Some(group.id) => {
                                    Some(item)
                                }
                                _ => None,
                            })
                            .collect();

                        let group_title_matches = title_matches(&group.title, search.as_deref());
                        let has_matching_children = media_items.iter().copied().any(|child| {
                            filter
                                .media_type
                                .is_none_or(|media_type| child.media_type == media_type)
                                && title_matches(&child.title, search.as_deref())
                        });

                        let include_group = match search.as_deref() {
                            None => true,
                            Some(_) => group_title_matches || has_matching_children,
                        };

                        if include_group {
                            results.push(QueryResult {
                                entry: Entry::Group(group.clone()),
                                children: media_items.into_iter().cloned().collect(),
                            });
                        }
                    }
                    Entry::MediaItem(_) => {}
                }
            }
        }
        ListDisplayMode::All => {
            // Show groups with children, and standalone media_items (original "Groups" behavior)
            for entry in &list.entries {
                match entry {
                    Entry::MediaItem(media_item) if media_item.parent_id.is_none() => {
                        // Standalone media_items (no parent group)
                        if media_item_matches(media_item, filter, search.as_deref()) {
                            results.push(QueryResult {
                                entry: Entry::MediaItem(media_item.clone()),
                                children: Vec::new(),
                            });
                        }
                    }
                    Entry::MediaItem(_) => {
                        // Child media_items are included via their group
                    }
                    Entry::Group(group) => {
                        if filter
                            .media_type
                            .is_some_and(|media_type| media_type != group.media_type)
                        {
                            continue;
                        }

                        let children = media_items
                            .iter()
                            .filter(|media_item| media_item.parent_id == Some(group.id))
                            .copied()
                            .collect::<Vec<_>>();

                        let group_title_matches = title_matches(&group.title, search.as_deref());
                        let matching_children = children
                            .iter()
                            .copied()
                            .filter(|child| {
                                filter
                                    .media_type
                                    .is_none_or(|media_type| child.media_type == media_type)
                                    && title_matches(&child.title, search.as_deref())
                            })
                            .collect::<Vec<_>>();

                        let include_group = match search.as_deref() {
                            None => true,
                            Some(_) => group_title_matches || !matching_children.is_empty(),
                        };

                        if include_group {
                            // A match on the group title includes all its children.
                            // A match on a child title includes only matching children.
                            let displayed_children = if search.is_none() || group_title_matches {
                                children
                            } else {
                                matching_children
                            };

                            results.push(QueryResult {
                                entry: Entry::Group(group.clone()),
                                children: displayed_children.into_iter().cloned().collect(),
                            });
                        }
                    }
                }
            }
        }
    }

    let mut decorated: Vec<(QueryResult, PreparedSortKey)> = results
        .into_iter()
        .map(|result| {
            let key = prepare_sort_key(&result, sort_key, &media_items);
            (result, key)
        })
        .collect();
    decorated.sort_by(|(_, left), (_, right)| compare_prepared(left, right));
    decorated.into_iter().map(|(result, _)| result).collect()
}

/// A sort key precomputed once per result, so comparisons do not rescan the list.
enum PreparedSortKey {
    Score(Option<f64>),
    Modified(time::OffsetDateTime, u32),
    MediaType(&'static str),
    Status(Option<u8>),
}

fn prepare_sort_key(
    result: &QueryResult,
    sort_key: SortKey,
    media_items: &[&MediaItem],
) -> PreparedSortKey {
    match sort_key {
        SortKey::MediaType => {
            PreparedSortKey::MediaType(media_type_sort_key(media_type_for(result)))
        }
        SortKey::Status => PreparedSortKey::Status(status_for(result).map(status_order)),
        SortKey::TotalScore => PreparedSortKey::Score(score_for(result, media_items)),
        SortKey::LastModified => {
            PreparedSortKey::Modified(modified_for(result, media_items), entry_id_for(result))
        }
    }
}

fn compare_prepared(left: &PreparedSortKey, right: &PreparedSortKey) -> Ordering {
    match (left, right) {
        (PreparedSortKey::Score(left), PreparedSortKey::Score(right)) => {
            right.partial_cmp(left).unwrap_or(Ordering::Equal)
        }
        (
            PreparedSortKey::Modified(left_modified, left_id),
            PreparedSortKey::Modified(right_modified, right_id),
        ) => right_modified
            .cmp(left_modified)
            .then_with(|| left_id.cmp(right_id)),
        (PreparedSortKey::MediaType(left), PreparedSortKey::MediaType(right)) => left.cmp(right),
        (PreparedSortKey::Status(left), PreparedSortKey::Status(right)) => left.cmp(right),
        _ => Ordering::Equal,
    }
}

fn media_item_matches(media_item: &MediaItem, filter: &Filter, search: Option<&str>) -> bool {
    let has_tags = filter.tags.as_ref().is_none_or(|required| {
        required.iter().all(|tag| {
            media_item
                .tags
                .iter()
                .any(|candidate| candidate.to_lowercase() == tag.to_lowercase())
        })
    });
    filter
        .media_type
        .is_none_or(|media_type| media_item.media_type == media_type)
        && filter
            .status
            .is_none_or(|status| media_item.status == status)
        && title_matches(&media_item.title, search)
        && has_tags
}

fn normalized_search(search: Option<&str>) -> Option<String> {
    search
        .map(str::trim)
        .filter(|search| !search.is_empty())
        .map(str::to_lowercase)
}

fn title_matches(title: &str, search: Option<&str>) -> bool {
    search.is_none_or(|search| title.to_lowercase().contains(search))
}

const fn media_type_for(result: &QueryResult) -> MediaType {
    match &result.entry {
        Entry::MediaItem(media_item) => media_item.media_type,
        Entry::Group(group) => group.media_type,
    }
}

const fn media_type_sort_key(media_type: MediaType) -> &'static str {
    match media_type {
        MediaType::Book => "Book",
        MediaType::Comic => "Comic",
        MediaType::Film => "Film",
        // Board and video games sort together under "Game".
        MediaType::BoardGame | MediaType::VideoGame => "Game",
        MediaType::Series => "Series",
    }
}

const fn status_for(result: &QueryResult) -> Option<Status> {
    match &result.entry {
        Entry::MediaItem(media_item) => Some(media_item.status),
        Entry::Group(_) => None,
    }
}

const fn status_order(status: Status) -> u8 {
    match status {
        Status::Started => 0,
        Status::Completed => 1,
        Status::Dropped => 2,
        Status::Planned => 3,
    }
}

fn score_for(result: &QueryResult, media_items: &[&MediaItem]) -> Option<f64> {
    match &result.entry {
        Entry::MediaItem(media_item) => total_score(&media_item.scores, media_item.media_type),
        Entry::Group(group) => {
            let children = media_items
                .iter()
                .copied()
                .filter(|media_item| media_item.parent_id == Some(group.id))
                .cloned()
                .collect::<Vec<_>>();

            if children.is_empty() {
                None
            } else {
                let scores = group_scores(&children);
                total_score(&scores, group.media_type)
            }
        }
    }
}

fn modified_for(result: &QueryResult, media_items: &[&MediaItem]) -> time::OffsetDateTime {
    match &result.entry {
        Entry::MediaItem(media_item) => media_item.last_modified,
        Entry::Group(group) => {
            // Sort groups by their most recently modified child; fall back
            // to the group's own timestamp if it has no children in `media_items`.
            media_items
                .iter()
                .filter(|media_item| media_item.parent_id == Some(group.id))
                .map(|media_item| media_item.last_modified)
                .max()
                .unwrap_or(group.last_modified)
        }
    }
}

const fn entry_id_for(result: &QueryResult) -> u32 {
    match &result.entry {
        Entry::MediaItem(media_item) => media_item.id,
        Entry::Group(group) => group.id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tags::TagRegistry;
    use crate::domain::{GroupEntry, MediaSpecifics, Rating, SCHEMA_VERSION, Scores};

    fn timestamp() -> time::OffsetDateTime {
        time::OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap()
    }

    fn make_media_item(
        id: u32,
        title: &str,
        media_type: MediaType,
        status: Status,
        parent_id: Option<u32>,
        score: Option<u8>,
    ) -> Entry {
        let rating = score.map(Rating::new);
        Entry::MediaItem(MediaItem {
            id,
            title: title.to_string(),
            media_type,
            status,
            release_year: None,
            completed_date: None,
            scores: Scores {
                concept: rating,
                composition: None,
                presentation: None,
                polish: None,
                personal: None,
            },
            specifics: MediaSpecifics::Film { duration_min: 90 },
            note: None,
            parent_id,
            tags: Vec::new(),
            created: timestamp(),
            last_modified: timestamp(),
        })
    }

    fn sample_list() -> MediaList {
        MediaList {
            schema_version: SCHEMA_VERSION,
            entries: vec![
                Entry::Group(GroupEntry {
                    id: 1,
                    title: "Breaking Bad".to_string(),
                    media_type: MediaType::Series,
                    note: None,
                    created: timestamp(),
                    last_modified: timestamp(),
                }),
                make_media_item(
                    2,
                    "Breaking Bad Staffel 1",
                    MediaType::Series,
                    Status::Completed,
                    Some(1),
                    Some(4),
                ),
                make_media_item(
                    3,
                    "Breaking Bad Staffel 2",
                    MediaType::Series,
                    Status::Started,
                    Some(1),
                    Some(5),
                ),
                make_media_item(4, "Dune", MediaType::Film, Status::Planned, None, None),
            ],
            tags: TagRegistry::new(),
        }
    }

    #[test]
    fn status_filter_hides_groups_and_returns_matching_grouped_media_items() {
        let list = sample_list();
        let filter = Filter {
            status: Some(Status::Completed),
            ..Filter::default()
        };

        let results = query(&list, &filter, ListDisplayMode::Flat, SortKey::TotalScore);

        assert_eq!(results.len(), 1);
        assert!(matches!(
            &results[0].entry,
            Entry::MediaItem(media_item) if media_item.title == "Breaking Bad Staffel 1"
        ));
    }

    #[test]
    fn status_filter_forces_flat_results_in_compact_mode() {
        let list = sample_list();
        let filter = Filter {
            status: Some(Status::Completed),
            ..Filter::default()
        };

        let results = query(
            &list,
            &filter,
            ListDisplayMode::Compact,
            SortKey::TotalScore,
        );

        assert_eq!(results.len(), 1);
        assert!(matches!(
            &results[0].entry,
            Entry::MediaItem(media_item) if media_item.title == "Breaking Bad Staffel 1"
        ));
    }

    #[test]
    fn search_is_case_insensitive_and_returns_a_group_once() {
        let list = sample_list();
        let filter = Filter {
            search_text: Some("BREAKING BAD STAFFEL".to_string()),
            ..Filter::default()
        };

        let results = query(
            &list,
            &filter,
            ListDisplayMode::Compact,
            SortKey::TotalScore,
        );

        assert_eq!(results.len(), 1);
        assert!(matches!(results[0].entry, Entry::Group(_)));
        assert_eq!(results[0].children.len(), 2);
    }

    #[test]
    fn total_score_sorts_descending_and_unrated_entries_last() {
        let list = sample_list();
        let results = query(
            &list,
            &Filter::default(),
            ListDisplayMode::Flat,
            SortKey::TotalScore,
        );

        assert!(matches!(
            &results[0].entry,
            Entry::MediaItem(media_item) if media_item.title == "Breaking Bad Staffel 2"
        ));
        assert!(matches!(
            &results[1].entry,
            Entry::MediaItem(media_item) if media_item.title == "Breaking Bad Staffel 1"
        ));
        assert!(matches!(
            &results[2].entry,
            Entry::MediaItem(media_item) if media_item.title == "Dune"
        ));
    }

    #[test]
    fn querying_does_not_change_the_original_list() {
        let list = sample_list();
        let original = list.clone();

        let _ = query(
            &list,
            &Filter::default(),
            ListDisplayMode::Compact,
            SortKey::MediaType,
        );

        assert_eq!(list, original);
    }

    #[test]
    fn last_modified_sorts_descending_with_tie_break_by_id() {
        let list = sample_list();
        let results = query(
            &list,
            &Filter::default(),
            ListDisplayMode::Flat,
            SortKey::LastModified,
        );

        // All media_items share the same timestamp; tie-break by ascending id.
        assert!(matches!(
            &results[0].entry,
            Entry::MediaItem(media_item) if media_item.id == 2
        ));
        assert!(matches!(
            &results[1].entry,
            Entry::MediaItem(media_item) if media_item.id == 3
        ));
        assert!(matches!(
            &results[2].entry,
            Entry::MediaItem(media_item) if media_item.id == 4
        ));
    }

    #[test]
    fn last_modified_puts_most_recent_first() {
        let mut list = sample_list();
        // Make media_item 4 the most recently modified.
        if let Entry::MediaItem(media_item) = &mut list.entries[3] {
            media_item.last_modified =
                time::OffsetDateTime::from_unix_timestamp(1_800_000_000).unwrap();
        }

        let results = query(
            &list,
            &Filter::default(),
            ListDisplayMode::Flat,
            SortKey::LastModified,
        );

        assert!(matches!(
            &results[0].entry,
            Entry::MediaItem(media_item) if media_item.id == 4
        ));
    }
}
