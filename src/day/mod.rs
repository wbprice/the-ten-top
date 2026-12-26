use bevy::prelude::*;

pub mod systems;

/// Length of one day in game seconds.
pub const DAY_LENGTH: f32 = 300.0;

/// Seconds the screen takes to fade in (Closing) or out (next day).
pub const FADE_DURATION: f32 = 2.0;

/// Seconds the black screen holds between days (Intermission): the
/// reset happens behind it, "Day N" stays up, then the screen fades
/// back in. Total gap between days is `FADE_DURATION` in +
/// `INTERMISSION_DURATION` hold + `FADE_DURATION` out.
pub const INTERMISSION_DURATION: f32 = 3.0;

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

/// Whether the restaurant is taking patrons, winding down, or
/// holding on the black screen between days.
#[derive(Resource, Reflect, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DayPhase {
    #[default]
    Open,
    Closing,
    /// Black screen between days: the scene is reset, "Day N"
    /// (plus the rent countdown) is displayed, and the screen
    /// fades back in after `INTERMISSION_DURATION`. Spawners,
    /// hunger, and idle-worker assignment are gated off, like
    /// `Closing`, so the day only starts once the screen lifts.
    Intermission,
}

/// Builds the intermission banner text for `day`: "Day N", plus
/// " — Rent due in N day(s)" when rent falls due on this day or
/// within the next 30 days (the current month). Past-due rent
/// shows no countdown (it is paid on the day advance).
pub fn intermission_banner_text(day: u32, next_rent_due: u32) -> String {
    if next_rent_due >= day && next_rent_due - day <= 30 {
        let remaining = next_rent_due - day;
        format!(
            "Day {} — Rent due in {} day{}",
            day,
            remaining,
            if remaining == 1 { "" } else { "s" }
        )
    } else {
        format!("Day {day}")
    }
}

/// Formats the HUD clock: `elapsed` 0.0..=DAY_LENGTH maps to 08:00..20:00.
pub fn format_clock(day: u32, elapsed: f32) -> String {
    format!("Day {} — {}", day, format_time(elapsed))
}

/// Formats only the time of day: `elapsed` 0.0..=DAY_LENGTH
/// maps to 08:00..20:00. Used by the HUD clock, which shows
/// time only (the day and rent countdown live on the
/// intermission banner).
pub fn format_time(elapsed: f32) -> String {
    let fraction = (elapsed / DAY_LENGTH).clamp(0.0, 1.0);
    let total_minutes = 8 * 60 + (fraction * 12.0 * 60.0).round() as i32;
    let hour = (total_minutes / 60) % 24;
    let minute = total_minutes % 60;
    format!("{:02}:{:02}", hour, minute)
}
