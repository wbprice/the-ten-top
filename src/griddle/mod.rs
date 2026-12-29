use bevy::prelude::*;

pub mod systems;

/// Registers the griddle component and its exchange system. The
/// griddle entity is spawned by `spawn_initial_scene` in `main.rs`
/// at (640, 200) as a 64x64 work station facing South.
pub struct GriddlePlugin;

impl Plugin for GriddlePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Griddle>().add_systems(
            Update,
            systems::griddle_exchange_system
                .run_if(in_state(crate::game_state::GameStates::LevelOne))
                .run_if(resource_equals::<crate::day::DayPhase>(
                    crate::day::DayPhase::Open,
                )),
        );
    }
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Griddle {}
