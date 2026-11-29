use super::{app_core_message, app_message};
use crate::AppError;
use crate::cli::{ConfigAction, ConfigKey};
use crate::{Verbosity, core_error};
use dialoguer::{Input, Select};
use media_list_core::application::config::{
    ConfigGetInput, ConfigSetInput, get_config, reset_config, set_config,
};
use media_list_core::error::CoreError;

use media_list_core::text::Text;
use std::io::IsTerminal;

#[allow(clippy::branches_sharing_code)]
pub fn config(action: &ConfigAction, text: &Text, verbosity: &Verbosity) -> Result<(), AppError> {
    match action {
        ConfigAction::Get { key } => {
            let single = key.is_some();
            let keys = key.map_or_else(
                || {
                    vec![
                        ConfigKey::ActiveShortlistSize,
                        ConfigKey::RatingDisplay,
                        ConfigKey::Language,
                        ConfigKey::DataFile,
                        ConfigKey::ListDisplayMode,
                        ConfigKey::ListPageSize,
                    ]
                },
                |key| vec![key],
            );
            for key in keys {
                let out = get_config(&ConfigGetInput { key: key.into() })
                    .map_err(|error| core_error(error, text))?;
                if single {
                    println!("{}", out.value);
                } else {
                    println!("{}: {}", key.name(), out.value);
                }
            }
            Ok(())
        }
        ConfigAction::Set { key, value } => {
            let raw = match key {
                ConfigKey::ActiveShortlistSize => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        Input::<String>::new()
                            .with_prompt(text.message("prompt-shortlist-size"))
                            .interact_text()
                            .map_err(|error| error.to_string())?
                    }
                }
                ConfigKey::RatingDisplay => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        let options = ["stars5", "stars10", "decimal10", "halfstars", "percent"];
                        let selection = Select::new()
                            .with_prompt(text.message("prompt-rating-display"))
                            .items(options)
                            .default(0)
                            .interact()
                            .map_err(|error| error.to_string())?;
                        options[selection].to_string()
                    }
                }
                ConfigKey::Language => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        let options = ["en-US", "de-DE"];
                        let selection = Select::new()
                            .with_prompt(text.message("prompt-language"))
                            .items(options)
                            .default(0)
                            .interact()
                            .map_err(|error| error.to_string())?;
                        options[selection].to_string()
                    }
                }
                ConfigKey::DataFile => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        Input::<String>::new()
                            .with_prompt(text.message("prompt-data-file-path"))
                            .interact_text()
                            .map_err(|error| error.to_string())?
                    }
                }
                ConfigKey::ListDisplayMode => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        let options = ["compact", "flat", "all"];
                        let selection = Select::new()
                            .with_prompt(text.message("prompt-list-display-mode"))
                            .items(options)
                            .default(0)
                            .interact()
                            .map_err(|error| error.to_string())?;
                        options[selection].to_string()
                    }
                }
                ConfigKey::ListPageSize => {
                    if let Some(provided_value) = value {
                        provided_value.clone()
                    } else {
                        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                            return Err(app_message(text, "error-missing-value"));
                        }
                        Input::<String>::new()
                            .with_prompt(text.message("prompt-list-page-size"))
                            .interact_text()
                            .map_err(|error| error.to_string())?
                    }
                }
            };

            let out = match set_config(&ConfigSetInput {
                key: (*key).into(),
                value: raw,
            }) {
                Ok(out) => out,
                Err(CoreError::InvalidConfigValue { reason, .. }) => {
                    return Err(AppError::Core(CoreError::InvalidConfigValue {
                        key: key.name().to_string(),
                        reason,
                    }));
                }
                Err(error) => return Err(app_core_message(error, text)),
            };
            verbosity.info(&text.message_with_args(
                "config-updated",
                &[("key", out.key.as_str()), ("value", out.value.as_str())],
            ));
            Ok(())
        }
        ConfigAction::Reset => {
            reset_config().map_err(|error| core_error(error, text))?;
            verbosity.info(&text.message("config-reset"));
            Ok(())
        }
    }
}
