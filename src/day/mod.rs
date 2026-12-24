use bevy::prelude::*;

pub mod systems;

/// Length of one day in game seconds.
pub const DAY_LENGTH: f32 = 300.0;

/// Day counter and elapsed time within the current day.
#[derive(Resource, Reflect, Clone, Copy, Debug)]
pub struct DayClock {
    pub day: u32,
    pub elapsed: f32,
}

impl Default for DayClock {
    fn default() -> Self {
        Self {
            day: 1,
            elapsed: 0.0,
        }
    }
}

/// Whether the restaurant is taking patrons or winding down.
#[derive(Resource, Reflect, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DayPhase {
    #[default]
    Open,
    Closing,
}

/// Formats the HUD clock: `elapsed` 0.0..=DAY_LENGTH maps to 08:00..20:00.
pub fn format_clock(day: u32, elapsed: f32) -> String {
    let fraction = (elapsed / DAY_LENGTH).clamp(0.0, 1.0);
    let total_minutes = 8 * 60 + (fraction * 12.0 * 60.0).round() as i32;
    let hour = (total_minutes / 60) % 24;
    let minute = total_minutes % 60;
    format!("Day {} — {:02}:{:02}", day, hour, minute)
}
