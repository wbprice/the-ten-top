use crate::patron::Craving;
use bevy::prelude::*;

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

/// Top-layer shape and color per craving, drawn above the
/// 32x32 `craving_color` base. Circles are disc meshes (`Circle`),
/// rectangles are `Rectangle` meshes.
pub fn food_top_layer(craving: Craving) -> (Mesh, Color) {
    match craving {
        Craving::Hamburger => (
            Circle::new(12.0).mesh().build(),
            Color::srgb(0.9, 0.75, 0.5),
        ),
        Craving::Taco => (
            Rectangle::new(28.0, 20.0).mesh().build(),
            Color::srgb(0.95, 0.88, 0.6),
        ),
        Craving::Pizza => (Circle::new(13.0).mesh().build(), Color::srgb(0.9, 0.7, 0.3)),
        Craving::Fries => (
            Rectangle::new(24.0, 16.0).mesh().build(),
            Color::srgb(0.95, 0.88, 0.6),
        ),
    }
}

/// Spawns the craving-specific top layer as a child of the food
/// entity, offset +4 in y so it follows carried food and despawns
/// with the parent.
pub fn spawn_food_top_layer(
    parent: &mut bevy::ecs::relationship::RelatedSpawnerCommands<bevy::ecs::hierarchy::ChildOf>,
    craving: Craving,
    mesh_assets: &mut Assets<Mesh>,
    material_assets: &mut Assets<ColorMaterial>,
) {
    let (mesh, color) = food_top_layer(craving);
    parent.spawn((
        Mesh2d(mesh_assets.add(mesh)),
        MeshMaterial2d(material_assets.add(color)),
        Transform::from_xyz(0.0, 4.0, 0.0),
    ));
}
