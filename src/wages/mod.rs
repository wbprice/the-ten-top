use bevy::prelude::*;

pub mod systems;

/// Wage per worker, in dollars.
pub const WAGE: u32 = 25;

/// Days between paydays. 1 = workers are paid at every day end
/// (spec 041: daily paydays, replacing the biweekly cadence).
pub const PAY_PERIOD_DAYS: u32 = 1;

/// Tracks when the next payday is. A payday runs when a new day begins
/// at or after `next_payday`.
#[derive(Resource, Reflect, Clone, Copy, Debug)]
pub struct WageLedger {
    pub next_payday: u32,
    pub wage: u32,
}

impl Default for WageLedger {
    fn default() -> Self {
        Self {
            next_payday: PAY_PERIOD_DAYS,
            wage: WAGE,
        }
    }
}

/// Marks a worker paid on the current payday — spec 036: "WHEN a
/// worker has been paid THE SYSTEM SHALL mark them with a `Paid`"
/// marker. `run_payday` (`src/wages/systems.rs`) inserts it on paid
/// workers and removes it before despawning one that quits unpaid.
///
/// **No gameplay system reads it**: it is the spec's observability
/// marker, asserted by the wages and rent tests (`tests/wages.rs`,
/// `tests/rent.rs`). Do not delete it — the spec requires it.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Paid;
