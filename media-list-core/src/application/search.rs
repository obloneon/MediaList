use crate::domain::MediaList;

/// Output of a search operation.
pub struct SearchOutput {
    /// Matching entries.
    pub entries: Vec<crate::query::QueryResult>,
}

/// Search for entries by title (case-insensitive substring match).
#[must_use]
pub fn search(list: &MediaList, query: &str) -> SearchOutput {
    let filter = crate::query::Filter {
        search_text: Some(query.to_string()),
        ..crate::query::Filter::default()
    };
    let results = crate::query::query(
        list,
        &filter,
        crate::query::ListDisplayMode::Compact,
        crate::query::SortKey::TotalScore,
    );
    SearchOutput { entries: results }
}
