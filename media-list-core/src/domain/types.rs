use serde::{Deserialize, Deserializer, Serialize};

/// Lifecycle status of a media item.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Started.
    Started,
    /// Completed.
    Completed,
    /// Dropped.
    Dropped,
    /// Planned.
    Planned,
}

/// Supported media types.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    /// Film.
    Film,
    /// Series.
    Series,
    /// Book.
    Book,
    /// Comic.
    Comic,
    /// Video game.
    VideoGame,
    /// Board game.
    BoardGame,
}

/// Display mode for ratings. Stored as user preference.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum RatingDisplay {
    /// 0-5 stars (default)
    #[default]
    Stars5,
    /// 0-10
    Stars10,
    /// 0.0-10.0 (one decimal)
    Decimal10,
    /// 0.0-5.0 in 0.5 steps
    HalfStars,
    /// 0-100%
    Percent,
}

impl RatingDisplay {
    /// Convert stored 0-100 value to display value
    #[must_use]
    pub fn from_storage(self, value: u8) -> String {
        match self {
            Self::Stars5 => {
                let stars = ((f32::from(value) / 100.0) * 5.0).round() as u8;
                format!("{}/5", stars.clamp(0, 5))
            }
            Self::Stars10 => {
                let stars = ((f32::from(value) / 100.0) * 10.0).round() as u8;
                format!("{}/10", stars.clamp(0, 10))
            }
            Self::Decimal10 => {
                let val = (f32::from(value) / 100.0) * 10.0;
                format!("{val:.1}/10.0")
            }
            Self::HalfStars => {
                let val = (f32::from(value) / 100.0) * 5.0;
                let rounded = (val * 2.0).round() / 2.0;
                format!("{:.1}/5.0", rounded.clamp(0.0, 5.0))
            }
            Self::Percent => {
                format!("{value}%")
            }
        }
    }

    /// Convert display input to stored 0-100 value
    ///
    /// # Errors
    /// Returns a message describing the problem if the input is not a valid rating for this mode.
    pub fn to_storage(self, input: &str) -> Result<u8, String> {
        match self {
            Self::Stars5 => {
                let value: u8 = input.parse().map_err(|_| "invalid number")?;
                if !(0..=5).contains(&value) {
                    return Err("must be 0-5".into());
                }
                Ok(((f32::from(value) / 5.0) * 100.0).round() as u8)
            }
            Self::Stars10 => {
                let value: u8 = input.parse().map_err(|_| "invalid number")?;
                if !(0..=10).contains(&value) {
                    return Err("must be 0-10".into());
                }
                Ok(((f32::from(value) / 10.0) * 100.0).round() as u8)
            }
            Self::Decimal10 => {
                let value: f32 = input.parse().map_err(|_| "invalid number")?;
                if !value.is_finite() || value < 0.0 || value > 10.0 {
                    return Err("must be 0.0-10.0".into());
                }
                Ok(((value / 10.0) * 100.0).round() as u8)
            }
            Self::HalfStars => {
                let value: f32 = input.parse().map_err(|_| "invalid number")?;
                if !(0.0..=5.0).contains(&value) {
                    return Err("must be 0.0-5.0".into());
                }
                // Validate half-step
                if (value * 2.0).fract() != 0.0 {
                    return Err("must be in 0.5 steps".into());
                }
                Ok(((value / 5.0) * 100.0).round() as u8)
            }
            Self::Percent => {
                let value: u8 = input.parse().map_err(|_| "invalid number")?;
                if value > 100 {
                    return Err("must be 0-100".into());
                }
                Ok(value)
            }
        }
    }

    /// Help text for CLI
    #[must_use]
    pub const fn help_text(self) -> &'static str {
        match self {
            Self::Stars5 => "0-5",
            Self::Stars10 => "0-10",
            Self::Decimal10 => "0.0-10.0",
            Self::HalfStars => "0.0-5.0 (0.5 steps)",
            Self::Percent => "0-100",
        }
    }
}

/// Rating stored as 0-100 (percentage). Display scale is configurable.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rating(u8);

impl Rating {
    /// Create a rating from a raw 0-100 value.
    /// The upper bound is enforced on deserialization and list validation;
    /// this constructor only debug-asserts it.
    #[must_use]
    pub const fn new(value: u8) -> Self {
        debug_assert!(value <= 100, "rating must be between 0 and 100");
        Self(value)
    }

    /// Numeric rating value.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Format for display using the given mode
    #[must_use]
    pub fn display(self, mode: RatingDisplay) -> String {
        mode.from_storage(self.0)
    }

    /// Parse input according to mode and create Rating
    ///
    /// # Errors
    /// Returns a message describing the problem if the input is not a valid rating for this mode.
    pub fn from_input(input: &str, mode: RatingDisplay) -> Result<Self, String> {
        let stored = mode.to_storage(input)?;
        Ok(Self::new(stored))
    }
}

impl<'de> Deserialize<'de> for Rating {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = u8::deserialize(deserializer)?;
        if value > 100 {
            return Err(serde::de::Error::custom("rating must be between 0 and 100"));
        }
        Ok(Self(value))
    }
}

/// Ratings per criterion. Missing values remain `None`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scores {
    /// Concept.
    pub concept: Option<Rating>,
    /// Composition.
    pub composition: Option<Rating>,
    /// Presentation.
    pub presentation: Option<Rating>,
    /// Polish.
    pub polish: Option<Rating>,
    /// Personal.
    pub personal: Option<Rating>,
}

/// Media-specific data. In JSON, the `kind` field represents the variant.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MediaSpecifics {
    /// Film duration.
    Film {
        /// Duration in minutes.
        duration_min: u32,
    },
    /// Series progress.
    Series {
        /// Watched episodes.
        watched: u32,
        /// Total episodes, if known.
        total: Option<u32>,
        /// Episode duration in minutes, if known.
        episode_duration_min: Option<u32>,
    },
    /// Book progress.
    Book {
        /// Chapters read.
        read: u32,
        /// Total chapters, if known.
        total: Option<u32>,
    },
    /// Comic progress.
    Comic {
        /// Chapters read.
        read: u32,
        /// Total chapters, if known.
        total: Option<u32>,
    },
    /// Video game hours.
    VideoGame {
        /// Hours played.
        hours: f32,
    },
    /// Board game hours.
    BoardGame {
        /// Hours played.
        hours: f32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_rating_is_distinct_from_unrated() {
        let zero = Rating::from_input("0", RatingDisplay::Stars5).unwrap();
        assert_eq!(zero.value(), 0);
        assert_eq!(zero.display(RatingDisplay::Stars5), "0/5");
        assert_eq!(Scores::default().concept, None);
    }

    #[test]
    fn decimal_rating_rejects_non_finite_values() {
        assert!(RatingDisplay::Decimal10.to_storage("NaN").is_err());
        assert!(RatingDisplay::Decimal10.to_storage("inf").is_err());
    }
}
