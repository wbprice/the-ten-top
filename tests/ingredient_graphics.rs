//! Tests for the ingredient top-layer graphics (040-graphics):
//! each kind renders a distinct child mesh above the base 32x32
//! layer, and the spawner path wires the child in.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::ingredient::{
    Ingredient, IngredientKind, IngredientSpawner, IngredientSpawnerTimer, ingredient_color,
    spawn_ingredient_top_layer,
};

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

/// Resource carrying the kind/position for the test spawn system.
#[derive(Resource)]
struct SpawnIngredientRequest {
    kind: IngredientKind,
    pos: Vec2,
}

fn spawn_ingredient_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    request: Res<SpawnIngredientRequest>,
) {
    let ingredient_id = commands
        .spawn((
            Position {
                x: request.pos.x,
                y: request.pos.y,
            },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Ingredient { kind: request.kind },
            Mesh2d(mesh_assets.add(Rectangle::new(32.0, 32.0))),
            MeshMaterial2d(material_assets.add(ingredient_color(request.kind))),
            Transform::from_xyz(request.pos.x, request.pos.y, 0.0),
        ))
        .id();
    commands.entity(ingredient_id).with_children(|parent| {
        spawn_ingredient_top_layer(parent, request.kind, &mut mesh_assets, &mut material_assets);
    });
}

/// Spawns one ingredient (base + top layer via
/// `spawn_ingredient_top_layer`) and returns its entity id.
fn spawn_ingredient_with_top_layer(app: &mut App, x: f32, y: f32, kind: IngredientKind) -> Entity {
    app.insert_resource(SpawnIngredientRequest {
        kind,
        pos: Vec2::new(x, y),
    });
    app.add_systems(Startup, spawn_ingredient_system);
    app.update();
    let mut q = app.world_mut().query_filtered::<Entity, With<Ingredient>>();
    let ingredients: Vec<Entity> = q.iter(&app.world()).collect();
    assert_eq!(ingredients.len(), 1, "one ingredient spawned");
    ingredients[0]
}

fn assert_top_layer(
    app: &mut App,
    parent: Entity,
    kind: IngredientKind,
    expected_bounds: (f32, f32, f32, f32),
    expected_color: Color,
) {
    assert_eq!(
        material_color(app, parent),
        ingredient_color(kind),
        "base color for {kind:?}"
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
        "top layer for {kind:?}"
    );
    assert_eq!(
        material_color(app, child),
        expected_color,
        "top color for {kind:?}"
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
        "top layer is a child of the ingredient"
    );
}

#[test]
fn test_ingredient_top_layer_per_kind() {
    let cases: [(IngredientKind, (f32, f32, f32, f32), Color); 9] = [
        (
            IngredientKind::Tomato,
            (-11.0, -11.0, 11.0, 11.0),
            Color::srgb(0.9, 0.15, 0.15),
        ),
        (
            IngredientKind::Cheese,
            (-10.0, -10.0, 10.0, 10.0),
            Color::srgb(1.0, 0.9, 0.2),
        ),
        (
            IngredientKind::Lettuce,
            (-12.0, -12.0, 12.0, 12.0),
            Color::srgb(0.3, 0.8, 0.3),
        ),
        (
            IngredientKind::Bun,
            (-11.0, -11.0, 11.0, 11.0),
            Color::srgb(0.9, 0.7, 0.4),
        ),
        (
            IngredientKind::Patty,
            (-14.0, -7.0, 14.0, 7.0),
            Color::srgb(0.4, 0.2, 0.1),
        ),
        (
            IngredientKind::Shell,
            (-14.0, -10.0, 14.0, 10.0),
            Color::srgb(0.95, 0.88, 0.6),
        ),
        (
            IngredientKind::GroundBeef,
            (-13.0, -9.0, 13.0, 9.0),
            Color::srgb(0.5, 0.3, 0.2),
        ),
        (
            IngredientKind::Crust,
            (-12.0, -12.0, 12.0, 12.0),
            Color::srgb(0.9, 0.7, 0.3),
        ),
        (
            IngredientKind::TomatoSauce,
            (-11.0, -11.0, 11.0, 11.0),
            Color::srgb(0.7, 0.05, 0.05),
        ),
    ];
    for (kind, expected_bounds, expected_color) in cases {
        let mut app = harness::build_app();
        let id = spawn_ingredient_with_top_layer(&mut app, 128.0, 200.0, kind);
        assert_top_layer(&mut app, id, kind, expected_bounds, expected_color);
    }
}

#[test]
fn test_ingredient_spawner_adds_top_layer() {
    let mut app = harness::build_app();
    app.world_mut().spawn((
        Position { x: 128.0, y: 200.0 },
        Dimensions {
            width: 48.0,
            height: 48.0,
        },
        IngredientSpawner,
    ));
    app.insert_resource(IngredientSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(
        Update,
        ten_top::ingredient::systems::ingredient_spawner_system,
    );
    harness::step(&mut app);

    let mut q = app.world_mut().query_filtered::<Entity, With<Ingredient>>();
    let ingredients: Vec<Entity> = q.iter(&app.world()).collect();
    assert_eq!(ingredients.len(), 1, "one ingredient spawned");
    // The spawner picks one of the first four kinds at random; assert
    // the child matches whatever kind was spawned.
    let kind = app
        .world()
        .get::<Ingredient>(ingredients[0])
        .expect("ingredient component")
        .kind;
    let child = only_child(&mut app, ingredients[0]);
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
        ingredients[0],
        "top layer is a child of the ingredient"
    );
    assert_eq!(
        material_color(&mut app, ingredients[0]),
        ingredient_color(kind),
        "base color matches kind"
    );
    // Bounds must be one of the four spawnable kinds' top layers.
    let expected: &[(IngredientKind, (f32, f32, f32, f32))] = &[
        (IngredientKind::Tomato, (-11.0, -11.0, 11.0, 11.0)),
        (IngredientKind::Cheese, (-10.0, -10.0, 10.0, 10.0)),
        (IngredientKind::Lettuce, (-12.0, -12.0, 12.0, 12.0)),
        (IngredientKind::Bun, (-11.0, -11.0, 11.0, 11.0)),
    ];
    let (_, expected_bounds) = expected
        .iter()
        .find(|(k, _)| *k == kind)
        .expect("spawned kind has a top layer");
    assert_eq!(bounds(&mut app, child), *expected_bounds);
}
