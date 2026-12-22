// This module handles the state of the game.
use bevy::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GameStates {
    #[default]
    TitleScreen,
    LevelOne,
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
