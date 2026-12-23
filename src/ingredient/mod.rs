use bevy::prelude::*;

pub mod systems;

#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IngredientKind {
    Tomato,
    Cheese,
    Lettuce,
    Bun,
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
    }
}
