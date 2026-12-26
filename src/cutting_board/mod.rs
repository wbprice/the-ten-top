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
