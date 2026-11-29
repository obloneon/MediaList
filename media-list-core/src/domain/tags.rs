use serde::{Deserialize, Serialize};

/// A single tag with optional metadata for future extensibility.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// Name.
    pub name: String,
    /// Color.
    pub color: Option<String>,
    /// Description.
    pub description: Option<String>,
}

impl Tag {
    /// New.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            color: None,
            description: None,
        }
    }
}

/// Resolution outcome for a user-supplied tag string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagResolution {
    /// Exact case-insensitive match found; canonical name is the value.
    Exact(String),
    /// No exact match, but exactly one prefix match found; value is the suggested canonical name.
    CloseMatch(String),
    /// No matches; input should be treated as a new tag.
    New(String),
}

/// Global tag registry. Stores canonical tag objects.
/// User input is matched case-insensitively to avoid duplicates like "Action" vs "action".
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct TagRegistry {
    /// Tags.
    pub tags: Vec<Tag>,
}

impl TagRegistry {
    /// Empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolve raw input to a canonical tag name.
    /// If an exact case-insensitive match exists, returns the canonical name.
    /// Otherwise creates a new tag with the input as the canonical name and returns it.
    pub fn resolve(&mut self, input: &str) -> String {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return String::new();
        }
        let lower = trimmed.to_lowercase();
        if let Some(existing) = self
            .tags
            .iter()
            .find(|tag| tag.name.to_lowercase() == lower)
        {
            return existing.name.clone();
        }
        self.tags.push(Tag::new(trimmed.to_string()));
        trimmed.to_string()
    }

    /// Resolve many.
    pub fn resolve_many(&mut self, inputs: &[String]) -> Vec<String> {
        inputs.iter().map(|input| self.resolve(input)).collect()
    }

    /// Find an exact case-insensitive match.
    #[must_use]
    pub fn find_exact(&self, input: &str) -> Option<&Tag> {
        let lower = input.to_lowercase();
        self.tags
            .iter()
            .find(|tag| tag.name.to_lowercase() == lower)
    }

    /// Find tags whose name starts with the given prefix (case-insensitive),
    /// excluding exact matches.
    #[must_use]
    pub fn find_prefix_matches(&self, input: &str) -> Vec<&Tag> {
        let lower = input.to_lowercase();
        self.tags
            .iter()
            .filter(|tag| {
                tag.name.to_lowercase().starts_with(&lower) && tag.name.to_lowercase() != lower
            })
            .collect()
    }

    /// Whether the tag exists.
    #[must_use]
    pub fn contains(&self, tag: &str) -> bool {
        self.find_exact(tag).is_some()
    }
}
