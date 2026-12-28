use bevy::prelude::*;
use crate::common::Role;
use crate::patron::Craving;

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
/// despawned by `reset_scene_system`. Nothing consumes the carry yet;
/// the griddle/plate backlog items resolve it.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Carrying {
    pub ingredient: Entity,
}


