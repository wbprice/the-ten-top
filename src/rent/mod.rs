use bevy::prelude::*;

pub mod systems;

/// Days in a month.
pub const MONTH_DAYS: u32 = 30;

/// Rent due at the start of each month, in dollars.
pub const RENT: u32 = 200;

/// Tracks when rent is due. First rent is due at the start of day 31
/// (month 2), then every `MONTH_DAYS` days.
#[derive(Resource, Reflect, Clone, Copy, Debug)]
pub struct RentLedger {
    pub next_rent_due: u32,
    pub rent: u32,
    pub month: u32,
}

impl Default for RentLedger {
    fn default() -> Self {
        Self {
            next_rent_due: MONTH_DAYS + 1,
            rent: RENT,
            month: 1,
        }
    }
}

/// Marker for the game-over UI spawned on seizure.
#[derive(Component, Reflect, Clone, Debug)]
pub struct GameOverScreen;
