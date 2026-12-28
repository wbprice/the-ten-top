use bevy::prelude::*;

pub mod systems;

/// Length of one day in game seconds.
pub const DAY_LENGTH: f32 = 300.0;

/// Seconds the screen takes to fade in (Closing) or out (next day).
pub const FADE_DURATION: f32 = 2.0;

/// Seconds the "Day N" announce banner holds on the black screen
/// before the day opens. Total gap between days is `FADE_DURATION`
/// in + summary hold (player-paced) + `ANNOUNCE_DURATION` +
/// `FADE_DURATION` out.
pub const ANNOUNCE_DURATION: f32 = 3.0;

/// Marker for the full-screen black fade overlay entity. Alpha is
/// driven by `BackgroundColor`; the overlay is spawned once on
/// `LevelOne` entry and is never despawned.
#[derive(Component)]
pub struct FadeOverlay;

/// Marker for the banner shown on the black screen: the ended
/// day's ledger summary during `DayPhase::Summary`, the upcoming
/// day's announcement during `DayPhase::Announce`. Hidden during
/// `Closing` (the screen fades to black first) and hidden again
/// once the fade-in completes.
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
    /// Fading to black while patrons leave and workers head home.
    /// The banner stays hidden; the day is displayed only once
    /// the advance happens.
    Closing,
    /// Black screen: the ended day's ledger summary (income,
    /// expenses, net) plus a continue prompt. Waits for
    /// `ContinueRequest`; spawners, hunger, and idle-worker
    /// assignment stay gated off, like `Closing`.
    Summary,
    /// Black screen: the upcoming day's "Day N" announcement
    /// (plus the rent countdown). Holds `ANNOUNCE_DURATION`,
    /// then opens the day.
    Announce,
}

/// Per-day accounting shown on the end-of-day summary: money
/// earned from orders (`income`) and wages paid (`labor`). Reset
/// to zero when the next day opens.
#[derive(Resource, Reflect, Clone, Copy, Debug, Default)]
pub struct DayLedger {
    pub income: u32,
    pub labor: u32,
}

impl DayLedger {
    pub fn record_income(&mut self, amount: u32) {
        self.income += amount;
    }

    pub fn record_labor(&mut self, amount: u32) {
        self.labor += amount;
    }

    /// Income minus expenses; negative when labor outpaces income.
    pub fn net(&self) -> i64 {
        self.income as i64 - self.labor as i64
    }
}

/// Set by the input system while `DayPhase::Summary`; consumed by
/// `summary_continue_system` to advance to `Announce`.
#[derive(Resource, Reflect, Clone, Copy, Debug, Default)]
pub struct ContinueRequest(pub bool);

/// Builds the announce banner text for `day`: "Day N", plus
/// " — Rent due in N day(s)" when rent falls due on this day or
/// within the next 30 days (the current month). Past-due rent
/// shows no countdown (it is paid on the day advance).
pub fn day_announce_text(day: u32, next_rent_due: u32) -> String {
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

/// Builds the end-of-day summary text: the ended day's number,
/// one income line, one line per expense category (labor only
/// for now), the net, and a continue prompt. Expense values
/// render negative unless zero; the net may be negative. Value
/// columns are aligned at width 9.
pub fn day_summary_text(day: u32, ledger: &DayLedger) -> String {
    let net = ledger.net();
    let expense = if ledger.labor == 0 {
        format!("${}", ledger.labor)
    } else {
        format!("-${}", ledger.labor)
    };
    let net_str = if net < 0 {
        format!("-${}", net.abs())
    } else {
        format!("${net}")
    };
    format!(
        "Day {day}\nIncome:  ${}\nLabor:   {expense}\nNet:     {net_str}\n\nPress any key to continue",
        ledger.income
    )
}

/// Formats the HUD clock: `elapsed` 0.0..=DAY_LENGTH maps to 08:00..20:00.
pub fn format_clock(day: u32, elapsed: f32) -> String {
    format!("Day {} — {}", day, format_time(elapsed))
}

/// Formats only the time of day: `elapsed` 0.0..=DAY_LENGTH
/// maps to 08:00..20:00. Used by the HUD clock, which shows
/// time only (the day and rent countdown live on the
/// announce banner).
pub fn format_time(elapsed: f32) -> String {
    let fraction = (elapsed / DAY_LENGTH).clamp(0.0, 1.0);
    let total_minutes = 8 * 60 + (fraction * 12.0 * 60.0).round() as i32;
    let hour = (total_minutes / 60) % 24;
    let minute = total_minutes % 60;
    format!("{:02}:{:02}", hour, minute)
}
