use bevy::prelude::*;

/// Registers the `Food` component. Food is created only by
/// workers placing processed ingredients on the plate (spec
/// 044); the food spawner is deprecated (spec 048).
pub struct FoodPlugin;

impl Plugin for FoodPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<crate::food::Food>();
    }
}
