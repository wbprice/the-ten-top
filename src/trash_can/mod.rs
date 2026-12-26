use bevy::prelude::*;

/// Marker for the trash can entity (position via `Position`).
#[derive(Component, Reflect, Clone, Debug)]
pub struct TrashCan;

/// Trash level: 0..=100. +10 per adjacent deposit; reset to 0 when a
/// worker picks it up at the can.
#[derive(Resource, Reflect, Clone, Copy, Debug, Default)]
pub struct TrashLevel(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum TakingOutPhase {
    /// Walking to the trash can.
    ToCan,
    /// At the can, trash reset; walking offscreen.
    Offscreen,
    /// Offscreen wait finished; walking home.
    ReturningHome,
}

/// Resets the trash level on `LevelOne` entry.
pub fn init_trash_level(mut commands: Commands) {
    commands.insert_resource(TrashLevel::default());
}

/// Registers the trash can domain: the can entity is spawned by
/// `spawn_initial_scene`; the take-out behavior lives in
/// `worker::systems::worker_take_out_system`.
pub struct TrashCanPlugin;

impl Plugin for TrashCanPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<TrashCan>()
            .register_type::<TrashLevel>()
            .register_type::<TakingOut>()
            .add_systems(
                OnEnter(crate::game_state::GameStates::LevelOne),
                init_trash_level,
            );
    }
}

/// A worker taking the trash out. The wait timer is drawn once on
/// assignment (2-5s) and only ticks while offscreen.
#[derive(Component, Reflect, Clone, Debug)]
pub struct TakingOut {
    pub phase: TakingOutPhase,
    pub wait: Timer,
}
