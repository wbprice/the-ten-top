use crate::patron::Craving;
use bevy::prelude::*;

/// Registers the register domain's components. The register entity
/// itself is spawned by `spawn_initial_scene` in `main.rs`; queue
/// behavior lives in `patron::systems`.
pub struct RegisterPlugin;

impl Plugin for RegisterPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Register>()
            .register_type::<RegisterQueue>()
            .register_type::<WaitingQueue>();
    }
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Register {
    pub cravings: Vec<Craving>,
}
#[derive(Component, Reflect, Clone, Debug)]
pub struct RegisterQueue {
    pub queue: Vec<Entity>,
    pub spacing: f32,
}
#[derive(Component, Reflect, Clone, Debug)]
pub struct WaitingQueue {
    pub queue: Vec<Entity>,
    pub spacing: f32,
}
