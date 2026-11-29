use crate::config::{Config, Language, ListDisplayMode};
use crate::error::CoreError;

/// Input for getting a configuration value.
pub struct ConfigGetInput {
    /// Key.
    pub key: ConfigKey,
}

/// Output from getting a configuration value.
#[derive(Debug)]
pub struct ConfigGetOutput {
    /// Value.
    pub value: String,
}

/// Input for setting a configuration value.
pub struct ConfigSetInput {
    /// Key.
    pub key: ConfigKey,
    /// Value.
    pub value: String,
}

/// Output from setting a configuration value.
#[derive(Debug)]
pub struct ConfigSetOutput {
    /// Key.
    pub key: String,
    /// Value.
    pub value: String,
}

/// Configuration keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigKey {
    /// Active shortlist size.
    ActiveShortlistSize,
    /// Rating display.
    RatingDisplay,
    /// Language.
    Language,
    /// Data file.
    DataFile,
    /// List display mode.
    ListDisplayMode,
    /// List page size.
    ListPageSize,
}

fn load_config() -> Result<Config, CoreError> {
    Config::load().map_err(|detail| CoreError::ConfigLoad {
        path: Config::path(),
        detail,
    })
}

/// Get a configuration value.
///
/// # Errors
/// Currently always returns `Ok`; reserved for future fallible lookups.
pub fn get_config(input: &ConfigGetInput) -> Result<ConfigGetOutput, CoreError> {
    let config = load_config()?;
    let value = match input.key {
        ConfigKey::ActiveShortlistSize => config.active_shortlist_size.to_string(),
        ConfigKey::RatingDisplay => rating_display_name(config.rating_display).to_string(),
        ConfigKey::Language => config
            .language
            .map_or_else(String::new, |language| language.to_string()),
        ConfigKey::DataFile => config.data_file.unwrap_or_default(),
        ConfigKey::ListDisplayMode => config.list_display_mode.to_string(),
        ConfigKey::ListPageSize => config.list_page_size.to_string(),
    };
    Ok(ConfigGetOutput { value })
}

/// Set a configuration value.
///
/// # Errors
/// Returns `CoreError::InvalidConfigValue` if the value fails validation, or a storage error.
pub fn set_config(input: &ConfigSetInput) -> Result<ConfigSetOutput, CoreError> {
    let mut config = load_config()?;

    let value = match input.key {
        ConfigKey::ActiveShortlistSize => {
            let size: usize = input
                .value
                .parse::<usize>()
                .map_err(|_| invalid("active-shortlist-size", "error-invalid-shortlist-size"))?;
            if size == 0 {
                return Err(invalid(
                    "active-shortlist-size",
                    "error-invalid-shortlist-size",
                ));
            }
            config.active_shortlist_size = size;
            size.to_string()
        }
        ConfigKey::RatingDisplay => {
            config.rating_display = parse_rating_display(&input.value)
                .map_err(|_| invalid("rating-display", "error-invalid-rating-display"))?;
            rating_display_name(config.rating_display).to_string()
        }
        ConfigKey::Language => {
            let language = input
                .value
                .parse::<Language>()
                .map_err(|_| invalid("language", "error-invalid-language"))?;
            config.language = Some(language);
            language.to_string()
        }
        ConfigKey::DataFile => {
            let path = resolve_data_file(&input.value)?;
            config.data_file = Some(path.clone());
            path
        }
        ConfigKey::ListDisplayMode => {
            let mode = input
                .value
                .parse::<ListDisplayMode>()
                .map_err(|_| invalid("list-display-mode", "error-invalid-list-display-mode"))?;
            config.list_display_mode = mode;
            mode.to_string()
        }
        ConfigKey::ListPageSize => {
            let size: usize = input
                .value
                .trim()
                .parse::<usize>()
                .map_err(|_| invalid("list-page-size", "error-invalid-list-page-size"))?;
            if size == 0 {
                return Err(invalid("list-page-size", "error-invalid-list-page-size"));
            }
            config.list_page_size = size;
            size.to_string()
        }
    };

    config.save().map_err(|source| CoreError::ConfigSave {
        path: Config::path(),
        source,
    })?;

    Ok(ConfigSetOutput {
        key: match input.key {
            ConfigKey::ActiveShortlistSize => "active-shortlist-size".to_string(),
            ConfigKey::RatingDisplay => "rating-display".to_string(),
            ConfigKey::Language => "language".to_string(),
            ConfigKey::DataFile => "data-file".to_string(),
            ConfigKey::ListDisplayMode => "list-display-mode".to_string(),
            ConfigKey::ListPageSize => "list-page-size".to_string(),
        },
        value,
    })
}

/// Reset all configuration values to their defaults.
///
/// # Errors
/// Returns a storage error if the defaults cannot be written.
pub fn reset_config() -> Result<(), CoreError> {
    Config::default()
        .save()
        .map_err(|source| CoreError::ConfigSave {
            path: Config::path(),
            source,
        })
}

fn invalid(key: &str, reason: &str) -> CoreError {
    CoreError::InvalidConfigValue {
        key: key.to_string(),
        reason: reason.to_string(),
    }
}

/// Resolve a user-supplied data file location to an absolute file path.
///
/// A leading `~/` is expanded, relative paths are resolved against the current
/// directory, and a directory (or a path ending in a separator) gets
/// `media_list.json` appended.
///
/// # Errors
/// Returns `CoreError::InvalidConfigValue` if the value is empty.
pub fn resolve_data_file(value: &str) -> Result<String, CoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invalid("data-file", "error-invalid-data-file"));
    }
    let wants_directory = trimmed.ends_with('/') || trimmed.ends_with('\\');
    let path = expand_tilde(trimmed);
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map_err(|source| CoreError::ConfigPath { source })?
            .join(path)
    };
    let mut absolute = absolute;
    if wants_directory || absolute.is_dir() {
        absolute.push("media_list.json");
    }
    Ok(absolute.to_string_lossy().into_owned())
}

/// Expand a leading `~/` to the user's home directory.
fn expand_tilde(value: &str) -> std::path::PathBuf {
    match (value.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => std::path::PathBuf::from(home).join(rest),
        _ => std::path::PathBuf::from(value),
    }
}

const fn rating_display_name(mode: crate::domain::types::RatingDisplay) -> &'static str {
    match mode {
        crate::domain::types::RatingDisplay::Stars5 => "stars5",
        crate::domain::types::RatingDisplay::Stars10 => "stars10",
        crate::domain::types::RatingDisplay::Decimal10 => "decimal10",
        crate::domain::types::RatingDisplay::HalfStars => "halfstars",
        crate::domain::types::RatingDisplay::Percent => "percent",
    }
}

fn parse_rating_display(value: &str) -> Result<crate::domain::types::RatingDisplay, String> {
    match value.to_lowercase().as_str() {
        "stars5" => Ok(crate::domain::types::RatingDisplay::Stars5),
        "stars10" => Ok(crate::domain::types::RatingDisplay::Stars10),
        "decimal10" => Ok(crate::domain::types::RatingDisplay::Decimal10),
        "halfstars" => Ok(crate::domain::types::RatingDisplay::HalfStars),
        "percent" => Ok(crate::domain::types::RatingDisplay::Percent),
        _ => Err(format!("invalid rating display mode: {value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(error: CoreError) -> String {
        match error {
            CoreError::InvalidConfigValue { reason, .. } => reason,
            other => panic!("expected InvalidConfigValue, got {other:?}"),
        }
    }

    #[test]
    fn rejects_zero_shortlist_size() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::ActiveShortlistSize,
            value: "0".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-shortlist-size");
    }

    #[test]
    fn rejects_non_numeric_shortlist_size() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::ActiveShortlistSize,
            value: "many".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-shortlist-size");
    }

    #[test]
    fn rejects_invalid_rating_display() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::RatingDisplay,
            value: "bogus".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-rating-display");
    }

    #[test]
    fn rejects_invalid_language() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::Language,
            value: "fr-FR".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-language");
    }

    #[test]
    fn rejects_empty_data_file() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::DataFile,
            value: "   ".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-data-file");
    }

    #[test]
    fn resolves_directory_to_default_file() {
        let resolved = resolve_data_file("some/dir/").unwrap();
        assert!(resolved.ends_with("media_list.json"));
    }

    #[test]
    fn rejects_invalid_list_display_mode() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::ListDisplayMode,
            value: "bogus".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-list-display-mode");
    }

    #[test]
    fn rejects_zero_list_page_size() {
        let error = set_config(&ConfigSetInput {
            key: ConfigKey::ListPageSize,
            value: "0".to_string(),
        })
        .unwrap_err();
        assert_eq!(reason(error), "error-invalid-list-page-size");
    }
}
