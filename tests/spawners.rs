//! Tests for the food/ingredient spawner single-item limit: the
//! limit is "one item *on the spawner*", not "one item anywhere".
//! A food carried by a worker is no longer on the spawner, so the
//! next tick may spawn a second food — otherwise the second worker
//! starves while the first worker is still carrying.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::food::{Food, FoodSpawner, FoodSpawnerTimer};
use ten_top::ingredient::{Ingredient, IngredientKind, IngredientSpawner, IngredientSpawnerTimer};
use ten_top::patron::Craving;
use ten_top::register::Register;

fn spawn_register(app: &mut App) {
    app.world_mut().spawn((
        Position { x: 0.0, y: 0.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Register {
            cravings: vec![Craving::Taco, Craving::Pizza],
        },
    ));
}

fn spawn_food_spawner(app: &mut App, x: f32, y: f32) {
    app.world_mut().spawn((
        Position { x, y },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        FoodSpawner,
    ));
}

fn spawn_ingredient_spawner(app: &mut App, x: f32, y: f32) {
    app.world_mut().spawn((
        Position { x, y },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        IngredientSpawner,
    ));
}

fn spawn_food(app: &mut App, x: f32, y: f32, craving: Craving) {
    app.world_mut().spawn((
        Food { craving },
        Position { x, y },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Transform::from_xyz(x, y, 0.0),
    ));
}

fn spawn_ingredient(app: &mut App, x: f32, y: f32, kind: IngredientKind) {
    app.world_mut().spawn((
        Ingredient { kind },
        Position { x, y },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Transform::from_xyz(x, y, 0.0),
    ));
}

fn count_food(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Food>();
    q.iter(app.world()).count()
}

fn count_ingredients(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Ingredient>();
    q.iter(app.world()).count()
}

#[test]
fn test_food_spawner_blocks_when_food_on_spawner() {
    let mut app = harness::build_app();
    spawn_register(&mut app);
    spawn_food_spawner(&mut app, 0.0, 200.0);
    spawn_food(&mut app, 0.0, 200.0, Craving::Taco);
    app.insert_resource(FoodSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(Update, ten_top::food::systems::food_spawner_system);
    app.update();
    assert_eq!(
        count_food(&mut app),
        1,
        "food already on spawner blocks spawn"
    );
}

#[test]
fn test_food_spawner_allows_when_food_carried_off_spawner() {
    let mut app = harness::build_app();
    spawn_register(&mut app);
    spawn_food_spawner(&mut app, 0.0, 200.0);
    // Carried food: carried to the patron at (64, 0), far from the spawner.
    spawn_food(&mut app, 64.0, 0.0, Craving::Taco);
    app.insert_resource(FoodSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(Update, ten_top::food::systems::food_spawner_system);
    app.update();
    assert_eq!(
        count_food(&mut app),
        2,
        "spawner should spawn when previous food is carried off"
    );
}

#[test]
fn test_ingredient_spawner_blocks_when_ingredient_on_spawner() {
    let mut app = harness::build_app();
    spawn_ingredient_spawner(&mut app, 128.0, 200.0);
    spawn_ingredient(&mut app, 128.0, 200.0, IngredientKind::Tomato);
    app.insert_resource(IngredientSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(
        Update,
        ten_top::ingredient::systems::ingredient_spawner_system,
    );
    app.update();
    assert_eq!(
        count_ingredients(&mut app),
        1,
        "ingredient on spawner blocks spawn"
    );
}

#[test]
fn test_ingredient_spawner_allows_when_ingredient_off_spawner() {
    let mut app = harness::build_app();
    spawn_ingredient_spawner(&mut app, 128.0, 200.0);
    // Taken off the spawner (e.g. on a cutting board).
    spawn_ingredient(&mut app, 256.0, 200.0, IngredientKind::Tomato);
    app.insert_resource(IngredientSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(
        Update,
        ten_top::ingredient::systems::ingredient_spawner_system,
    );
    app.update();
    assert_eq!(
        count_ingredients(&mut app),
        2,
        "spawner should spawn when previous ingredient is off the spawner"
    );
}
