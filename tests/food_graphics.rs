//! Tests for the food top-layer graphics (040-graphics): each
//! craving renders a distinct child mesh above the base 32x32
//! layer, and the spawner path wires the child in.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::food::{Food, FoodSpawner, FoodSpawnerTimer, craving_color, spawn_food_top_layer};
use ten_top::patron::Craving;
use ten_top::register::Register;

fn bounds(app: &mut App, entity: Entity) -> (f32, f32, f32, f32) {
    let handle = app
        .world()
        .get::<Mesh2d>(entity)
        .expect("entity has Mesh2d")
        .0
        .clone();
    let mesh = app
        .world()
        .get_resource::<Assets<Mesh>>()
        .expect("mesh assets")
        .get(&handle)
        .expect("mesh exists");
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions") {
        bevy::mesh::VertexAttributeValues::Float32x3(values) => {
            let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
            let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
            for [x, y, _] in values {
                min_x = min_x.min(*x);
                min_y = min_y.min(*y);
                max_x = max_x.max(*x);
                max_y = max_y.max(*y);
            }
            (min_x, min_y, max_x, max_y)
        }
        _ => panic!("expected Float32x3 positions"),
    }
}

fn material_color(app: &mut App, entity: Entity) -> Color {
    let handle = app
        .world()
        .get::<MeshMaterial2d<ColorMaterial>>(entity)
        .expect("entity has MeshMaterial2d")
        .0
        .clone();
    app.world()
        .get_resource::<Assets<ColorMaterial>>()
        .expect("material assets")
        .get(&handle)
        .expect("material exists")
        .color
}

fn only_child(app: &mut App, parent: Entity) -> Entity {
    let children: Vec<Entity> = app
        .world()
        .get::<Children>(parent)
        .map(|c| c.iter().collect())
        .expect("parent has children");
    assert_eq!(children.len(), 1, "exactly one child");
    children[0]
}

/// Resource carrying the craving/position for the test spawn system.
#[derive(Resource)]
struct SpawnFoodRequest {
    craving: Craving,
    pos: Vec2,
}

fn spawn_food_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    request: Res<SpawnFoodRequest>,
) {
    let food_id = commands
        .spawn((
            Position {
                x: request.pos.x,
                y: request.pos.y,
            },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Food {
                craving: request.craving,
            },
            Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
            MeshMaterial2d(material_assets.add(craving_color(request.craving))),
            Transform::from_xyz(request.pos.x, request.pos.y, 0.0),
        ))
        .id();
    commands.entity(food_id).with_children(|parent| {
        spawn_food_top_layer(
            parent,
            request.craving,
            &mut mesh_assets,
            &mut material_assets,
        );
    });
}

/// Spawns one food (base + top layer via `spawn_food_top_layer`)
/// and returns its entity id.
fn spawn_food_with_top_layer(app: &mut App, x: f32, y: f32, craving: Craving) -> Entity {
    app.insert_resource(SpawnFoodRequest {
        craving,
        pos: Vec2::new(x, y),
    });
    app.add_systems(Startup, spawn_food_system);
    app.update();
    let mut q = app.world_mut().query_filtered::<Entity, With<Food>>();
    let foods: Vec<Entity> = q.iter(&app.world()).collect();
    assert_eq!(foods.len(), 1, "one food spawned");
    foods[0]
}

fn assert_top_layer(
    app: &mut App,
    parent: Entity,
    craving: Craving,
    expected_bounds: (f32, f32, f32, f32),
    expected_color: Color,
) {
    assert_eq!(
        material_color(app, parent),
        craving_color(craving),
        "base color for {craving:?}"
    );
    assert_eq!(
        bounds(app, parent),
        (-16.0, -16.0, 16.0, 16.0),
        "32x32 base"
    );
    let child = only_child(app, parent);
    assert_eq!(
        bounds(app, child),
        expected_bounds,
        "top layer for {craving:?}"
    );
    assert_eq!(
        material_color(app, child),
        expected_color,
        "top color for {craving:?}"
    );
    let t = app
        .world()
        .get::<Transform>(child)
        .expect("child transform");
    assert_eq!(
        t.translation,
        Vec3::new(0.0, 4.0, 0.0),
        "top layer offset +4 y"
    );
    assert_eq!(
        app.world().get::<ChildOf>(child).unwrap().parent(),
        parent,
        "top layer is a child of the food"
    );
}

#[test]
fn test_food_top_layer_per_craving() {
    let cases: [(Craving, (f32, f32, f32, f32), Color); 4] = [
        (
            Craving::Hamburger,
            (-12.0, -12.0, 12.0, 12.0),
            Color::srgb(0.9, 0.75, 0.5),
        ),
        (
            Craving::Taco,
            (-14.0, -10.0, 14.0, 10.0),
            Color::srgb(0.95, 0.88, 0.6),
        ),
        (
            Craving::Pizza,
            (-13.0, -13.0, 13.0, 13.0),
            Color::srgb(0.9, 0.7, 0.3),
        ),
        (
            Craving::Fries,
            (-12.0, -8.0, 12.0, 8.0),
            Color::srgb(0.95, 0.88, 0.6),
        ),
    ];
    for (craving, expected_bounds, expected_color) in cases {
        let mut app = harness::build_app();
        let id = spawn_food_with_top_layer(&mut app, 0.0, 200.0, craving);
        assert_top_layer(&mut app, id, craving, expected_bounds, expected_color);
    }
}

#[test]
fn test_food_spawner_adds_top_layer() {
    let mut app = harness::build_app();
    // Single-craving register so the spawned food is deterministic.
    app.world_mut().spawn((
        Position { x: 0.0, y: 0.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Register {
            cravings: vec![Craving::Pizza],
        },
    ));
    app.world_mut().spawn((
        Position { x: 0.0, y: 200.0 },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        FoodSpawner,
    ));
    app.insert_resource(FoodSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(Update, ten_top::food::systems::food_spawner_system);
    harness::step(&mut app);

    let mut q = app.world_mut().query_filtered::<Entity, With<Food>>();
    let foods: Vec<Entity> = q.iter(&app.world()).collect();
    assert_eq!(foods.len(), 1, "one food spawned");
    assert_top_layer(
        &mut app,
        foods[0],
        Craving::Pizza,
        (-13.0, -13.0, 13.0, 13.0),
        Color::srgb(0.9, 0.7, 0.3),
    );
}
