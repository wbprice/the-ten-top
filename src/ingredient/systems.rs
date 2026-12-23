use bevy::prelude::*;
use rand::Rng;
use crate::common::{Position, Dimensions};
use crate::ingredient::{Ingredient, IngredientKind, IngredientSpawnerTimer, ingredient_color};

pub fn ingredient_spawner_system(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<IngredientSpawnerTimer>,
    ingredient_query: Query<&Ingredient>,
    spawner_query: Query<&Position, With<crate::ingredient::IngredientSpawner>>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    if !ingredient_query.is_empty() {
        return;
    }
    let Some(spawner_pos) = spawner_query.iter().next() else {
        return;
    };
    let mut rng = rand::thread_rng();
    let kinds = [
        IngredientKind::Tomato,
        IngredientKind::Cheese,
        IngredientKind::Lettuce,
        IngredientKind::Bun,
    ];
    let kind = kinds[rng.gen_range(0..kinds.len())];
    commands.spawn((
        Position { x: spawner_pos.x, y: spawner_pos.y },
        Dimensions { width: 32.0, height: 32.0 },
        Ingredient { kind },
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(ingredient_color(kind))),
        Transform::from_xyz(spawner_pos.x, spawner_pos.y, 0.0),
    ));
}
