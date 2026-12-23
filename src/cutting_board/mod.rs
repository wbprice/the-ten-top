use bevy::prelude::*;
use crate::ingredient::IngredientKind;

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
