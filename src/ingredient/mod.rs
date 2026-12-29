use bevy::prelude::*;

pub mod systems;

/// An ingredient entity's kind.
///
/// `Tomato`, `Cheese`, `Lettuce`, `Bun` are the kinds the spawner
/// currently produces (spec 025). `Patty`, `Shell`, `GroundBeef`,
/// `Crust`, `TomatoSauce` exist for the recipe data model
/// (`src/recipe/mod.rs`) but **no system spawns them yet**: specs
/// 026/027 deliberately defer ingredient placement and food
/// production, and the recipe pipeline is unwired (see that
/// module's docs). `SlicedTomato` and `CookedPatty` are the
/// processed kinds the plate recipe (spec 044) requires; no
/// system produces them yet — processing is deferred to specs
/// 045/046.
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
    SlicedTomato,
    CookedPatty,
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
        IngredientKind::SlicedTomato => Color::srgb(0.95, 0.3, 0.3),
        IngredientKind::CookedPatty => Color::srgb(0.25, 0.12, 0.06),
    }
}

/// Top-layer shape and color per ingredient kind, drawn above the
/// 32x32 `ingredient_color` base. Circles are disc meshes (`Circle`),
/// rectangles are `Rectangle` meshes.
pub fn ingredient_top_layer(kind: IngredientKind) -> (Mesh, Color) {
    match kind {
        IngredientKind::Tomato => (
            Circle::new(11.0).mesh().build(),
            Color::srgb(0.9, 0.15, 0.15),
        ),
        IngredientKind::Cheese => (
            Rectangle::new(20.0, 20.0).mesh().build(),
            Color::srgb(1.0, 0.9, 0.2),
        ),
        IngredientKind::Lettuce => (Circle::new(12.0).mesh().build(), Color::srgb(0.3, 0.8, 0.3)),
        IngredientKind::Bun => (Circle::new(11.0).mesh().build(), Color::srgb(0.9, 0.7, 0.4)),
        IngredientKind::Patty => (
            Rectangle::new(28.0, 14.0).mesh().build(),
            Color::srgb(0.4, 0.2, 0.1),
        ),
        IngredientKind::Shell => (
            Rectangle::new(28.0, 20.0).mesh().build(),
            Color::srgb(0.95, 0.88, 0.6),
        ),
        IngredientKind::GroundBeef => (
            Rectangle::new(26.0, 18.0).mesh().build(),
            Color::srgb(0.5, 0.3, 0.2),
        ),
        IngredientKind::Crust => (Circle::new(12.0).mesh().build(), Color::srgb(0.9, 0.7, 0.3)),
        IngredientKind::TomatoSauce => (
            Circle::new(11.0).mesh().build(),
            Color::srgb(0.7, 0.05, 0.05),
        ),
        IngredientKind::SlicedTomato => (
            Rectangle::new(22.0, 12.0).mesh().build(),
            Color::srgb(0.9, 0.25, 0.25),
        ),
        IngredientKind::CookedPatty => (
            Rectangle::new(28.0, 12.0).mesh().build(),
            Color::srgb(0.3, 0.16, 0.08),
        ),
    }
}

/// Spawns the kind-specific top layer as a child of the ingredient
/// entity, offset +4 in y so it follows the ingredient and despawns
/// with the parent.
pub fn spawn_ingredient_top_layer(
    parent: &mut bevy::ecs::relationship::RelatedSpawnerCommands<bevy::ecs::hierarchy::ChildOf>,
    kind: IngredientKind,
    mesh_assets: &mut Assets<Mesh>,
    material_assets: &mut Assets<ColorMaterial>,
) {
    let (mesh, color) = ingredient_top_layer(kind);
    parent.spawn((
        Mesh2d(mesh_assets.add(mesh)),
        MeshMaterial2d(material_assets.add(color)),
        Transform::from_xyz(0.0, 4.0, 0.0),
    ));
}
