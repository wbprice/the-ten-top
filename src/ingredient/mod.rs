use bevy::prelude::*;

pub mod systems;

#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngredientKind {
    Tomato,
    Cheese,
    Lettuce,
    Bun,
    Patty,
    Shell,
    GroundBeef,
    Crust,
    TomatoSauce,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Ingredient {
    pub kind: IngredientKind,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct IngredientSpawner;

#[derive(Resource)]
pub struct IngredientSpawnerTimer(pub Timer);

impl Default for IngredientSpawnerTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(6.0, TimerMode::Repeating))
    }
}

pub fn ingredient_color(kind: IngredientKind) -> Color {
    match kind {
        IngredientKind::Tomato => Color::srgb(1.0, 0.2, 0.2),
        IngredientKind::Cheese => Color::srgb(1.0, 0.9, 0.2),
        IngredientKind::Lettuce => Color::srgb(0.3, 0.8, 0.3),
        IngredientKind::Bun => Color::srgb(0.9, 0.7, 0.4),
        IngredientKind::Patty => Color::srgb(0.4, 0.2, 0.1),
        IngredientKind::Shell => Color::srgb(0.9, 0.8, 0.5),
        IngredientKind::GroundBeef => Color::srgb(0.5, 0.3, 0.2),
        IngredientKind::Crust => Color::srgb(0.85, 0.65, 0.35),
        IngredientKind::TomatoSauce => Color::srgb(0.8, 0.1, 0.1),
    }
}
