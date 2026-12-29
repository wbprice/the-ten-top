use crate::ingredient::IngredientKind;
use bevy::prelude::*;

pub mod systems;

/// The cooler: bulk ingredient stock that requires cooling. Spawned
/// by `spawn_initial_scene` in `main.rs` (spec 042); pulled from by
/// `systems::cooler_pull_system` when a worker stands in front of it.
///
/// Stock is bulk per-kind counts, not individual entities: a pull
/// decrements one entry and spawns a carried `Ingredient` entity
/// (`worker::Carrying`). The day-boundary reset
/// (`day::systems::reset_scene_system`) restores the stock to its
/// initial state so it does not drain permanently.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Cooler {
    pub stock: Vec<(IngredientKind, u32)>,
}

impl Default for Cooler {
    fn default() -> Self {
        // Spec 042: initially patties only — the ingredient no other
        // system spawns and that hamburgers require
        // (`recipe/mod.rs`: Patty + Cheese + Bun).
        Self {
            stock: vec![(IngredientKind::Patty, 50)],
        }
    }
}
