use crate::common::Role;
use crate::patron::Craving;
use bevy::prelude::*;

pub mod systems;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Worker {
    pub role: Role,
    pub is_busy: bool,
    pub home: Vec2,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Delivery {
    pub food: Entity,
    pub patron: Entity,
    pub carried: bool,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Cleaning {
    pub mess: Entity,
}

/// A worker placing a carried ingredient onto the plate (spec 044).
/// Inserted by `plate::systems::plate_place_system`; the worker
/// walks to the plate's front spot and `plate::Plate::place` runs
/// on arrival. Removed by the plate system on placement, and by
/// `day_close_workers_system` at day close. Gates every other task
/// assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Placing {
    pub plate: Entity,
    pub ingredient: Entity,
}

/// A worker exchanging a carried `Tomato` for a `SlicedTomato` at
/// the cutting board (spec 045). Inserted by
/// `cutting_board::systems::cutting_exchange_system`; the worker
/// walks to the board's front spot and the exchange runs on
/// arrival. Removed by the cutting-board system on exchange, and
/// by `day_close_workers_system` at day close. Gates every other
/// task assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Cutting {
    pub board: Entity,
    pub ingredient: Entity,
}

/// A worker exchanging a carried `Patty` for a `CookedPatty` at the
/// griddle (spec 046). Inserted by
/// `griddle::systems::griddle_exchange_system`; the worker walks to
/// the griddle's front spot and the exchange runs on arrival.
/// Removed by the griddle system on exchange, and by
/// `day_close_workers_system` at day close. Gates every other task
/// assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Cooking {
    pub griddle: Entity,
    pub ingredient: Entity,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Serving {
    pub patron: Entity,
    pub craving: Craving,
}

/// A worker carrying a pulled ingredient (spec 042). Inserted by
/// `cooler::systems::cooler_pull_system`; the ingredient's position
/// is synced to the carrier every frame by
/// `worker::systems::worker_carry_sync_system`. Removed at day close
/// (`day_close_workers_system`) — the ingredient entity itself is
/// despawned by `reset_scene_system`. The plate's `Placing` task
/// (spec 044) consumes the carry; the griddle backlog item resolves
/// the rest.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Carrying {
    pub ingredient: Entity,
}
