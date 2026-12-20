use crate::AppError;
use crate::storage_error;
use media_list_core::domain::{Entry, MediaType};
use media_list_core::ports::ListStore;
use media_list_core::storage::JsonFileStore;
use media_list_core::text::Text;

/// Stats.
pub fn stats(store: &JsonFileStore, text: &Text) -> Result<(), AppError> {
    let list = store.load().map_err(storage_error)?;
    let mut by_type: Vec<(MediaType, usize)> = Vec::new();
    let mut by_status: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();
    let mut tag_counts: std::collections::BTreeMap<String, usize> =
        std::collections::BTreeMap::new();
    let mut concept_sum: u32 = 0;
    let mut concept_count: u32 = 0;
    let mut composition_sum: u32 = 0;
    let mut composition_count: u32 = 0;
    let mut presentation_sum: u32 = 0;
    let mut presentation_count: u32 = 0;
    let mut personal_sum: u32 = 0;
    let mut personal_count: u32 = 0;
    let mut total_score_sum: f64 = 0.0;
    let mut total_score_count: u32 = 0;
    let mut watched_episodes: u32 = 0;
    let mut read_chapters: u32 = 0;
    let mut comic_chapters: u32 = 0;
    let mut game_hours: f32 = 0.0;
    let mut board_game_hours: f32 = 0.0;
    let mut film_minutes: u32 = 0;
    let mut series_minutes: u32 = 0;

    let mut group_count = 0usize;
    for entry in &list.entries {
        match entry {
            Entry::Group(_) => group_count += 1,
            Entry::MediaItem(item) => {
                if let Some(row) = by_type
                    .iter_mut()
                    .find(|(media_type, _)| *media_type == item.media_type)
                {
                    row.1 += 1;
                } else {
                    by_type.push((item.media_type, 1));
                }

                let status_name = text.message(crate::status_key(item.status));
                *by_status.entry(status_name).or_insert(0) += 1;

                if let Some(rating) = item.scores.concept {
                    concept_sum += u32::from(rating.value());
                    concept_count += 1;
                }
                if let Some(rating) = item.scores.composition {
                    composition_sum += u32::from(rating.value());
                    composition_count += 1;
                }
                if let Some(rating) = item.scores.presentation {
                    presentation_sum += u32::from(rating.value());
                    presentation_count += 1;
                }
                if let Some(rating) = item.scores.personal {
                    personal_sum += u32::from(rating.value());
                    personal_count += 1;
                }

                if let Some(score) =
                    media_list_core::scoring::total_score(&item.scores, item.media_type)
                {
                    total_score_sum += score;
                    total_score_count += 1;
                }

                match &item.specifics {
                    media_list_core::domain::MediaSpecifics::Series {
                        watched,
                        episode_duration_min,
                        ..
                    } => {
                        watched_episodes += watched;
                        if let Some(duration) = episode_duration_min {
                            series_minutes += watched * duration;
                        }
                    }
                    media_list_core::domain::MediaSpecifics::Book { read, .. } => {
                        read_chapters += read;
                    }
                    media_list_core::domain::MediaSpecifics::Comic { read, .. } => {
                        comic_chapters += read;
                    }
                    media_list_core::domain::MediaSpecifics::VideoGame { hours } => {
                        game_hours += hours;
                    }
                    media_list_core::domain::MediaSpecifics::BoardGame { hours } => {
                        board_game_hours += hours;
                    }
                    media_list_core::domain::MediaSpecifics::Film { duration_min } => {
                        if item.status == media_list_core::domain::Status::Completed {
                            film_minutes += duration_min;
                        }
                    }
                }

                for tag in &item.tags {
                    *tag_counts.entry(tag.clone()).or_insert(0) += 1;
                }
            }
        }
    }

    let total = list.entries.len() - group_count;
    println!("{}", text.message("stats-title"));
    println!(
        "  {}",
        text.message_with_args("stats-total-entries", &[("count", &total.to_string())])
    );
    if group_count > 0 {
        println!(
            "  {}",
            text.message_with_args("stats-total-groups", &[("count", &group_count.to_string())])
        );
    }
    println!();

    println!("{}", text.message("stats-by-type"));
    let mut type_rows: Vec<(String, usize)> = by_type
        .iter()
        .map(|(media_type, count)| (text.message(crate::media_type_key(*media_type)), *count))
        .collect();
    type_rows.sort_by(|a, b| {
        crate::type_sort_key(&a.0)
            .cmp(&crate::type_sort_key(&b.0))
            .then_with(|| a.0.cmp(&b.0))
    });
    let max_type = type_rows.iter().map(|(_, value)| *value).max().unwrap_or(0);
    let type_width = type_rows
        .iter()
        .map(|(key, _)| key.chars().count())
        .max()
        .unwrap_or(0);
    for (key, value) in &type_rows {
        let bar_len = if max_type > 0 {
            (*value as f64 / max_type as f64 * 20.0).round() as usize
        } else {
            0
        };
        let bar = "█".repeat(bar_len);
        println!("  {key:<type_width$} {value:>3}  {bar}");
    }
    println!();

    println!("{}", text.message("stats-by-status"));
    let max_status = by_status.values().max().copied().unwrap_or(0);
    let status_width = by_status
        .keys()
        .map(|key| key.chars().count())
        .max()
        .unwrap_or(0);
    for (key, value) in &by_status {
        let bar_len = if max_status > 0 {
            (*value as f64 / max_status as f64 * 20.0).round() as usize
        } else {
            0
        };
        let bar = "█".repeat(bar_len);
        println!("  {key:<status_width$} {value:>3}  {bar}");
    }
    println!();

    let mut score_rows: Vec<(String, f32)> = Vec::new();
    if concept_count > 0 {
        score_rows.push((
            text.message("criterion-concept"),
            concept_sum as f32 / concept_count as f32,
        ));
    }
    if composition_count > 0 {
        score_rows.push((
            text.message("criterion-composition"),
            composition_sum as f32 / composition_count as f32,
        ));
    }
    if presentation_count > 0 {
        score_rows.push((
            text.message("criterion-presentation"),
            presentation_sum as f32 / presentation_count as f32,
        ));
    }
    if personal_count > 0 {
        score_rows.push((
            text.message("criterion-personal"),
            personal_sum as f32 / personal_count as f32,
        ));
    }

    let total_label = text.message("stats-total");
    let score_width = score_rows
        .iter()
        .map(|(label, _)| label.chars().count())
        .chain(std::iter::once(total_label.chars().count()))
        .max()
        .unwrap_or(0);

    if total_score_count > 0 {
        println!("{}", text.message("stats-scores"));
        println!(
            "  {:<score_width$} {:>5.1}",
            total_label,
            total_score_sum / f64::from(total_score_count)
        );
    }
    for (label, value) in &score_rows {
        println!("  {label:<score_width$} {value:>5.1}");
    }
    if !score_rows.is_empty() || total_score_count > 0 {
        println!();
    }

    if watched_episodes > 0
        || read_chapters > 0
        || comic_chapters > 0
        || game_hours > 0.0
        || board_game_hours > 0.0
        || film_minutes > 0
    {
        println!("{}", text.message("stats-activity"));
        if read_chapters > 0 {
            println!(
                "  {}",
                text.message_with_args(
                    "stats-book-chapters",
                    &[("count", &read_chapters.to_string())]
                )
            );
        }
        if comic_chapters > 0 {
            println!(
                "  {}",
                text.message_with_args(
                    "stats-comic-chapters",
                    &[("count", &comic_chapters.to_string())]
                )
            );
        }
        if film_minutes > 0 {
            let hours = format!("{:.1}", f64::from(film_minutes) / 60.0);
            println!(
                "  {}",
                text.message_with_args("stats-film-hours", &[("hours", &hours)])
            );
        }
        if watched_episodes > 0 {
            if series_minutes > 0 {
                let hours = format!("{:.1}", f64::from(series_minutes) / 60.0);
                println!(
                    "  {}",
                    text.message_with_args(
                        "stats-series-episodes-hours",
                        &[("count", &watched_episodes.to_string()), ("hours", &hours),]
                    )
                );
            } else {
                println!(
                    "  {}",
                    text.message_with_args(
                        "stats-series-episodes",
                        &[("count", &watched_episodes.to_string())]
                    )
                );
            }
        }
        if game_hours > 0.0 {
            let hours = format!("{game_hours:.1}");
            println!(
                "  {}",
                text.message_with_args("stats-videogame-hours", &[("hours", &hours)])
            );
        }
        if board_game_hours > 0.0 {
            let hours = format!("{board_game_hours:.1}");
            println!(
                "  {}",
                text.message_with_args("stats-boardgame-hours", &[("hours", &hours)])
            );
        }
        println!();
    }

    let mut sorted_tags: Vec<(&String, &usize)> = tag_counts.iter().collect();
    sorted_tags.sort_by(|a, b| b.1.cmp(a.1));
    if !sorted_tags.is_empty() {
        println!("{}", text.message("stats-top-tags"));
        let tag_width = sorted_tags
            .iter()
            .take(5)
            .map(|(key, _)| key.chars().count())
            .max()
            .unwrap_or(0);
        for (key, value) in sorted_tags.iter().take(5) {
            println!("  {key:<tag_width$} {value:>3}");
        }
        println!();
    }

    Ok(())
}
