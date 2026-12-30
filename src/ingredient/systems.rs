use bevy::prelude::*;

/// Registers the `Ingredient` component. Ingredients arrive via
/// the cooler pull (spec 042); the ingredient spawner is
/// deprecated (spec 048).
pub struct IngredientPlugin;

impl Plugin for IngredientPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<crate::ingredient::Ingredient>();
    }
}
