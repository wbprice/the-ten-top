use bevy::prelude::*;

pub mod systems;

/// Wage per worker, in dollars.
pub const WAGE: u32 = 25;

/// Days between paydays.
pub const PAY_PERIOD_DAYS: u32 = 7;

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

/// Marks a worker who has been paid on the current payday.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Paid;
