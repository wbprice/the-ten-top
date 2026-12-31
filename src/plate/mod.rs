use crate::ingredient::IngredientKind;
use bevy::prelude::*;

pub mod systems;

/// Registers the plate component. The plate entity is spawned by
/// `spawn_initial_scene` in `main.rs` (spec 044).
pub struct PlatePlugin;

impl Plugin for PlatePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Plate>().add_systems(
            Update,
            systems::plate_place_system
                .run_if(in_state(crate::game_state::GameStates::Gameplay))
                .run_if(resource_equals::<crate::day::DayPhase>(
                    crate::day::DayPhase::Open,
                )),
        );
    }
}

/// The plate: the assembly surface for processed ingredients.
/// Spawned at its own placement (512, 200), distinct from the
/// cutting board at (256, 200) (spec 044). Workers place carried
/// ingredients onto it via the `Placing` task; once the contents
/// match a recipe, the matched ingredients are consumed and a
/// `Food` is spawned at the plate.
///
/// `owner` reserves the plate for one patron at a time: the first
/// placement on an empty plate sets it, a recipe match clears it.
/// Workers building a different patron's hamburger wait at the
/// plate (still carrying) rather than placing their ingredient
/// into another patron's assembly — which would complete that
/// other patron's order and strand this worker holding a
/// duplicate ingredient forever.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Plate {
    pub contents: Vec<IngredientKind>,
    pub capacity: usize,
    pub owner: Option<Entity>,
}

impl Default for Plate {
    fn default() -> Self {
        Self {
            contents: Vec::new(),
            // Cheeseburger needs 4 ingredients (spec 049).
            capacity: 4,
            owner: None,
        }
    }
}

impl Plate {
    /// Append `kind` to `contents` only when under capacity.
    /// Returns whether the placement was accepted.
    pub fn place(&mut self, kind: IngredientKind) -> bool {
        if self.contents.len() >= self.capacity {
            return false;
        }
        self.contents.push(kind);
        true
    }
}
