use std::fmt;

use crate::config::Config;

pub(crate) const MINIMUM_RATE: f64 = 1.0;
pub(crate) const MAXIMUM_RATE: f64 = 200.0;
pub(crate) const MINIMUM_COUNTERS: u32 = 2;
pub(crate) const MAXIMUM_COUNTERS: u32 = 8;

#[derive(Debug)]
pub enum DemoError {
    ArrivalRate,
    Counters,
    Configuration,
}

impl fmt::Display for DemoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArrivalRate => write!(
                formatter,
                "Peak arrivals must be between {MINIMUM_RATE} and {MAXIMUM_RATE} per hour."
            ),
            Self::Counters => write!(
                formatter,
                "Regular counters must be between {MINIMUM_COUNTERS} and {MAXIMUM_COUNTERS}."
            ),
            Self::Configuration => {
                formatter.write_str("The bundled demonstration configuration is invalid.")
            }
        }
    }
}

impl std::error::Error for DemoError {}

pub(crate) fn bundled_config() -> Result<Config, DemoError> {
    let config: Config = toml::from_str(include_str!("../config/demo.toml"))
        .map_err(|_| DemoError::Configuration)?;
    config.validate().map_err(|_| DemoError::Configuration)?;
    Ok(config)
}

/// Adjusts the bundled peak-hour input and the regular roster.
/// Slots with fewer scheduled counters than the original peak keep their reduced roster.
pub fn config(rate: f64, counters: u32) -> Result<Config, DemoError> {
    if !(MINIMUM_RATE..=MAXIMUM_RATE).contains(&rate) {
        return Err(DemoError::ArrivalRate);
    }
    if !(MINIMUM_COUNTERS..=MAXIMUM_COUNTERS).contains(&counters) {
        return Err(DemoError::Counters);
    }

    let mut config = bundled_config()?;
    let peak = config.peak_slot();
    let regular_counters = config.slots[peak].counters;
    config.slots[peak].arrivals_per_hour = rate;

    for slot in &mut config.slots {
        if slot.counters == regular_counters {
            slot.counters = counters as usize;
        }
    }
    Ok(config)
}
