//! Persistent user configuration and its validated value types.

use crate::domain::types::RatingDisplay;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::str::FromStr;

/// Supported interface languages.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// American English.
    #[serde(rename = "en-US")]
    EnUs,
    /// German.
    #[serde(rename = "de-DE")]
    DeDe,
}

impl Language {
    /// Canonical language tag.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::DeDe => "de-DE",
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Language {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "en-us" | "en" => Ok(Self::EnUs),
            "de-de" | "de" => Ok(Self::DeDe),
            _ => Err(format!("invalid language: {value}")),
        }
    }
}

/// List rendering mode.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ListDisplayMode {
    /// Compact grouped rows.
    #[default]
    Compact,
    /// Flat.
    Flat,
    /// All.
    All,
}

impl std::fmt::Display for ListDisplayMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Compact => "compact",
            Self::Flat => "flat",
            Self::All => "all",
        })
    }
}

impl FromStr for ListDisplayMode {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_lowercase().as_str() {
            "compact" => Ok(Self::Compact),
            "flat" => Ok(Self::Flat),
            "all" => Ok(Self::All),
            _ => Err(format!("invalid list display mode: {value}")),
        }
    }
}

/// Persistent configuration.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    /// Rating display mode.
    #[serde(default)]
    pub rating_display: RatingDisplay,
    /// Interface language; `None` uses the default.
    #[serde(default, deserialize_with = "deserialize_language")]
    pub language: Option<Language>,
    /// List rendering mode.
    #[serde(default)]
    pub list_display_mode: ListDisplayMode,
    /// Number of recently active entries to show in the increment shortlist.
    #[serde(default = "default_shortlist_size")]
    pub active_shortlist_size: usize,
    /// Page size for list pagination.
    #[serde(default = "default_list_page_size")]
    pub list_page_size: usize,
    /// Absolute path to the media list JSON file. `None` means "use the default".
    #[serde(default)]
    pub data_file: Option<String>,
}

fn deserialize_language<'de, D>(deserializer: D) -> Result<Option<Language>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    match value.as_deref() {
        None | Some("") => Ok(None),
        Some(raw) => raw.parse().map(Some).map_err(serde::de::Error::custom),
    }
}

const fn default_list_page_size() -> usize {
    20
}

const fn default_shortlist_size() -> usize {
    8
}

impl Default for Config {
    fn default() -> Self {
        Self {
            rating_display: RatingDisplay::default(),
            language: None,
            list_display_mode: ListDisplayMode::Compact,
            active_shortlist_size: default_shortlist_size(),
            list_page_size: default_list_page_size(),
            data_file: None,
        }
    }
}

impl Config {
    /// Default config file path.
    #[must_use]
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("media_list")
            .join("config.json")
    }

    /// Load and validate the configuration.
    ///
    /// # Errors
    /// Returns a message describing the unreadable or invalid configuration file.
    pub fn load() -> Result<Self, String> {
        let path = Self::path();
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => {
                return Err(format!(
                    "{}: {error}; run `medialist config reset` to restore defaults",
                    path.display()
                ));
            }
        };
        let config: Self = serde_json::from_str(&content).map_err(|error| {
            format!(
                "{}: {error}; run `medialist config reset` to restore defaults",
                path.display()
            )
        })?;
        config.validate().map_err(|error| {
            format!(
                "{}: {error}; run `medialist config reset` to restore defaults",
                path.display()
            )
        })?;
        Ok(config)
    }

    /// Validate values that can also be edited manually in the JSON file.
    ///
    /// # Errors
    /// Returns a message when a value is outside its supported range.
    pub fn validate(&self) -> Result<(), String> {
        if self.active_shortlist_size == 0 {
            return Err("active-shortlist-size must be greater than 0".to_string());
        }
        if self.list_page_size == 0 {
            return Err("list-page-size must be greater than 0".to_string());
        }
        if self
            .data_file
            .as_ref()
            .is_some_and(|path| path.trim().is_empty())
        {
            return Err("data-file must not be empty".to_string());
        }
        Ok(())
    }

    /// Save the configuration to disk.
    ///
    /// # Errors
    /// Returns a `std::io::Error` if the file cannot be written or renamed.
    pub fn save(&self) -> Result<(), std::io::Error> {
        self.validate()
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        let tmp_path = path.with_extension(format!("tmp.{}", std::process::id()));
        std::fs::write(&tmp_path, content)?;
        if let Err(error) = std::fs::rename(&tmp_path, &path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(error);
        }
        Ok(())
    }

    /// Query display mode.
    #[must_use]
    pub const fn list_display_mode(&self) -> crate::query::ListDisplayMode {
        match self.list_display_mode {
            ListDisplayMode::Compact => crate::query::ListDisplayMode::Compact,
            ListDisplayMode::Flat => crate::query::ListDisplayMode::Flat,
            ListDisplayMode::All => crate::query::ListDisplayMode::All,
        }
    }

    /// Page size.
    #[must_use]
    pub const fn list_page_size(&self) -> usize {
        self.list_page_size
    }

    /// Configured data file path, if one has been set.
    #[must_use]
    pub fn data_file(&self) -> Option<PathBuf> {
        self.data_file.as_ref().map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rejects_zero_page_size() {
        let config = Config {
            list_page_size: 0,
            ..Config::default()
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn deserializes_legacy_empty_language() {
        let config: Config =
            serde_json::from_str(r#"{"language":"","list_display_mode":"compact"}"#)
                .expect("legacy config should deserialize");
        assert!(config.language.is_none());
        assert_eq!(config.list_display_mode, ListDisplayMode::Compact);
    }

    #[test]
    fn language_and_display_mode_round_trip() {
        let language: Language = "de".parse().expect("language should parse");
        assert_eq!(language.to_string(), "de-DE");
        let mode: ListDisplayMode = "ALL".parse().expect("mode should parse");
        assert_eq!(mode.to_string(), "all");
    }
}
