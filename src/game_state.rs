// This module handles the state of the game.
use bevy::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GameStates {
    #[default]
    TitleScreen,
    LevelOne,
    GameOver,
}

#[derive(Resource)]
pub struct PatronSpawnerTimer(pub Timer);

impl Default for PatronSpawnerTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(2.0, TimerMode::Repeating))
    }
}

#[derive(Resource, Default, Reflect)]
pub struct Money(pub u32);

/// Probability that a seated patron leaves a mess when leaving.
/// Tests set this to 1.0 for deterministic assertions.
#[derive(Resource, Reflect, Clone, Copy, Debug)]
pub struct MessSpawnChance(pub f32);

impl Default for MessSpawnChance {
    fn default() -> Self {
        Self(0.30)
    }
}
