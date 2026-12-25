use bevy::prelude::*;
use rand::Rng;
use crate::common::{Position, Dimensions};
use crate::food::{Food, FoodSpawnerTimer, craving_color};
use crate::register::Register;

pub fn food_spawner_system(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<FoodSpawnerTimer>,
    food_query: Query<(&Food, &Position)>,
    register_query: Query<&Register>,
    spawner_query: Query<&Position, With<crate::food::FoodSpawner>>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let Some(spawner_pos) = spawner_query.iter().next() else {
        return;
    };
    // The single-item limit applies to the spawner itself, not to
    // food anywhere: a carried food is no longer on the spawner,
    // so a second food may spawn while the first is in transit.
    if food_query
        .iter()
        .any(|(_, pos)| Vec2::new(pos.x, pos.y).distance(Vec2::new(spawner_pos.x, spawner_pos.y)) <= 24.0)
    {
        return;
    }
    let Some(register) = register_query.iter().next() else {
        return;
    };
    let mut rng = rand::thread_rng();
    let craving = register
        .cravings
        .get(rng.gen_range(0..register.cravings.len()))
        .copied()
        .unwrap_or(crate::patron::Craving::Taco);
    commands.spawn((
        Position { x: spawner_pos.x, y: spawner_pos.y },
        Dimensions { width: 32.0, height: 32.0 },
        Food { craving },
        Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
        MeshMaterial2d(material_assets.add(craving_color(craving))),
        Transform::from_xyz(spawner_pos.x, spawner_pos.y, 0.0),
    ));
}
