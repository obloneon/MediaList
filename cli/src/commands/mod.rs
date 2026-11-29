use crate::AppError;
use media_list_core::error::CoreError;
use media_list_core::text::Text;

/// App message.
pub fn app_message(_text: &Text, key: &str) -> AppError {
    AppError::Localized {
        key: key.to_string(),
        args: Vec::new(),
    }
}

/// App message args.
pub fn app_message_args(_text: &Text, key: &str, args: &[(&str, &str)]) -> AppError {
    AppError::Localized {
        key: key.to_string(),
        args: args
            .iter()
            .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
            .collect(),
    }
}

/// Fn.
pub const fn app_core_message(error: CoreError, _text: &Text) -> AppError {
    AppError::Core(error)
}

/// Config.
pub mod config;
/// Data.
pub mod data;
/// Entry.
pub mod entry;
/// Group.
pub mod group;
/// Misc.
pub mod misc;
/// Query.
pub mod query;
/// Stats.
pub mod stats;
/// Tag.
pub mod tag;

pub use config::config;
pub use data::{export, import};
pub use entry::{add, delete, increment, rate, rebuild, show, update};
pub use group::{join_group, leave_group, new_group};
pub use misc::completions;
pub use query::{list, search};
pub use stats::stats;
pub use tag::{tag, tags};
