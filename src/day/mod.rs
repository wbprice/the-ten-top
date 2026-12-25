use bevy::prelude::*;

pub mod systems;

/// Length of one day in game seconds.
pub const DAY_LENGTH: f32 = 300.0;

/// Seconds the screen takes to fade in (Closing) or out (next day).
pub const FADE_DURATION: f32 = 2.0;

/// Marker for the full-screen black fade overlay entity. Alpha is
/// driven by `BackgroundColor`; the overlay is spawned once on
/// `LevelOne` entry and is never despawned.
#[derive(Component)]
pub struct FadeOverlay;

/// Marker for the "Day N" banner shown behind the black screen on
/// the next-day advance, hidden once the fade-in completes.
#[derive(Component)]
pub struct DayBanner;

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
