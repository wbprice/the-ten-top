use crate::ingredient::IngredientKind;
use bevy::prelude::*;

/// Registers the cutting board component. The board entity is
/// spawned by `spawn_initial_scene` in `main.rs`.
pub struct CuttingBoardPlugin;

impl Plugin for CuttingBoardPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<CuttingBoard>();
    }
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct CuttingBoard {
    /// Ingredients currently on the board. **Never written by any
    /// system yet**: spec 026 explicitly defers placement ("No
    /// placement in this spec — the board entity and its `contents`
    /// capacity only. Placement is deferred to a later worker
    /// behavior"), so boards spawn empty. Food assembly moved to the
    /// plate (spec 044); the board's exchange role (tomato →
    /// sliced tomato) lands in spec 045 — see `src/recipe/mod.rs`
    /// module docs.
    pub contents: Vec<IngredientKind>,
    pub capacity: usize,
}

impl Default for CuttingBoard {
    fn default() -> Self {
        Self {
            contents: Vec::new(),
            capacity: 3,
        }
    }
}
