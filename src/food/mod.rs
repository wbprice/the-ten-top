use bevy::prelude::*;
use crate::patron::Craving;

pub mod systems;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Food {
    pub craving: Craving,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct FoodSpawner;

#[derive(Resource)]
pub struct FoodSpawnerTimer(pub Timer);

impl Default for FoodSpawnerTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(6.0, TimerMode::Repeating))
    }
}

pub fn craving_color(craving: Craving) -> Color {
    match craving {
        Craving::Taco => Color::srgb(1.0, 0.5, 0.0),
        Craving::Pizza => Color::srgb(1.0, 1.0, 0.0),
        Craving::Hamburger => Color::srgb(0.5, 0.2, 0.0),
        Craving::Fries => Color::srgb(1.0, 1.0, 0.5),
    }
}
