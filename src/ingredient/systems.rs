use crate::common::{Dimensions, Position};
use crate::ingredient::{
    Ingredient, IngredientKind, IngredientSpawnerTimer, ingredient_color,
    spawn_ingredient_top_layer,
};
use bevy::prelude::*;
use rand::Rng;

/// Resets the ingredient spawner timer on `LevelOne` entry.
pub fn init_ingredient_spawner_timer(mut commands: Commands) {
    commands.insert_resource(IngredientSpawnerTimer::default());
}

pub fn ingredient_spawner_system(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<IngredientSpawnerTimer>,
    ingredient_query: Query<(&Ingredient, &Position)>,
    spawner_query: Query<&Position, With<crate::ingredient::IngredientSpawner>>,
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
    // ingredients anywhere: one taken off the spawner (e.g. onto
    // the cutting board) frees it for the next spawn.
    if ingredient_query.iter().any(|(_, pos)| {
        Vec2::new(pos.x, pos.y).distance(Vec2::new(spawner_pos.x, spawner_pos.y)) <= 24.0
    }) {
        return;
    }
    let mut rng = rand::thread_rng();
    // Spawnable kinds only (spec 025). The recipe kinds (Patty, Shell,
    // GroundBeef, Crust, TomatoSauce) are reserved in `IngredientKind`
    // for the unwired spec 026/027 pipeline — see `src/ingredient/mod.rs`
    // and `src/recipe/mod.rs` module docs before changing this list.
    let kinds = [
        IngredientKind::Tomato,
        IngredientKind::Cheese,
        IngredientKind::Lettuce,
        IngredientKind::Bun,
    ];
    let kind = kinds[rng.gen_range(0..kinds.len())];
    let ingredient_id = commands
        .spawn((
            Position {
                x: spawner_pos.x,
                y: spawner_pos.y,
            },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Ingredient { kind },
            Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
            MeshMaterial2d(material_assets.add(ingredient_color(kind))),
            Transform::from_xyz(spawner_pos.x, spawner_pos.y, 0.0),
        ))
        .id();
    commands.entity(ingredient_id).with_children(|parent| {
        spawn_ingredient_top_layer(parent, kind, &mut mesh_assets, &mut material_assets);
    });
}

/// Registers the ingredient spawner.
pub struct IngredientPlugin;

impl Plugin for IngredientPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Ingredient>()
            .register_type::<crate::ingredient::IngredientSpawner>()
            .add_systems(
                OnEnter(crate::game_state::GameStates::LevelOne),
                init_ingredient_spawner_timer,
            )
            .add_systems(
                Update,
                ingredient_spawner_system
                    .run_if(in_state(crate::game_state::GameStates::LevelOne))
                    .run_if(resource_equals::<crate::day::DayPhase>(
                        crate::day::DayPhase::Open,
                    )),
            );
    }
}
