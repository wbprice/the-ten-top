//! Tests for the griddle exchange (spec 046): assignment,
//! execution, non-patty gating, and day-close clearing. The
//! system is added ungated, as in `tests/plate.rs`.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::day::DayPhase;
use ten_top::day::systems::day_close_workers_system;
use ten_top::griddle::Griddle;
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::plate::Plate;
use ten_top::worker::{Carrying, Cooking, FulfillingOrder, OrderStep, Worker};
use ten_top::workstation::{WorkStation, WorkStationSide};

fn spawn_griddle(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 640.0, y: 200.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
            Griddle {},
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

/// Spawns an ingredient entity at `(x, y)` and a worker carrying
/// it there, with `home` at (0, 0).
fn spawn_worker_carrying(app: &mut App, x: f32, y: f32, kind: IngredientKind) -> (Entity, Entity) {
    let ingredient_id = app
        .world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Ingredient { kind },
        ))
        .id();
    let patron = app.world_mut().spawn_empty().id();
    let worker_id = app
        .world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Worker {
                role: Role::Server,
                is_busy: false,
                home: Vec2::new(0.0, 0.0),
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
            Carrying {
                ingredient: ingredient_id,
            },
            FulfillingOrder {
                patron,
                step: OrderStep::GrillPatty,
            },
        ))
        .id();
    (worker_id, ingredient_id)
}

#[test]
fn test_exchange_assignment() {
    let mut app = harness::build_app();
    spawn_griddle(&mut app);
    // Worker away from the griddle, carrying a Patty.
    let (worker_id, _) = spawn_worker_carrying(&mut app, 0.0, 0.0, IngredientKind::Patty);
    app.add_systems(Update, ten_top::griddle::systems::griddle_exchange_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Cooking>(worker_id).is_some(),
        "Cooking is assigned"
    );
    assert!(app.world().get::<Worker>(worker_id).unwrap().is_busy);
    assert_eq!(
        app.world().get::<Movement>(worker_id).unwrap().target,
        Some(Vec2::new(640.0, 136.0)),
        "target is the griddle front spot"
    );
}

#[test]
fn test_exchange_execution() {
    let mut app = harness::build_app();
    spawn_griddle(&mut app);
    // Plate present so the order worker targets its front after cooking.
    app.world_mut().spawn((
        Position { x: 512.0, y: 200.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        Plate::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
    ));
    // Worker in front of the griddle (640, 136), carrying a Patty.
    let (worker_id, patty_id) =
        spawn_worker_carrying(&mut app, 640.0, 136.0, IngredientKind::Patty);
    app.add_systems(Update, ten_top::griddle::systems::griddle_exchange_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Ingredient>(patty_id).is_none(),
        "the Patty entity is despawned"
    );
    let carrying = app
        .world()
        .get::<Carrying>(worker_id)
        .expect("still carrying after exchange");
    let new_ingredient = app
        .world()
        .get::<Ingredient>(carrying.ingredient)
        .expect("new ingredient exists");
    assert_eq!(new_ingredient.kind, IngredientKind::CookedPatty);
    let pos = app.world().get::<Position>(carrying.ingredient).unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (640.0, 136.0),
        "new ingredient at the worker"
    );
    assert!(
        app.world().get::<Cooking>(worker_id).is_none(),
        "Cooking is removed"
    );
    let worker = app.world().get::<Worker>(worker_id).unwrap();
    assert!(worker.is_busy, "order worker stays busy after cooking");
    assert_eq!(
        app.world().get::<Movement>(worker_id).unwrap().target,
        Some(Vec2::new(512.0, 200.0 - 16.0 - 32.0)),
        "order worker targets the plate front after cooking"
    );
}

#[test]
fn test_non_patty_no_exchange() {
    let mut app = harness::build_app();
    spawn_griddle(&mut app);
    let (worker_id, ingredient_id) =
        spawn_worker_carrying(&mut app, 640.0, 136.0, IngredientKind::Cheese);
    app.add_systems(Update, ten_top::griddle::systems::griddle_exchange_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Cooking>(worker_id).is_none(),
        "no Cooking for a non-Patty"
    );
    assert_eq!(
        app.world().get::<Ingredient>(ingredient_id).unwrap().kind,
        IngredientKind::Cheese,
        "still carrying Cheese"
    );
    assert!(!app.world().get::<Worker>(worker_id).unwrap().is_busy);
    assert_eq!(app.world().get::<Movement>(worker_id).unwrap().target, None);
}

#[test]
fn test_day_close_clears_cooking() {
    let mut app = harness::build_app();
    let (worker_id, ingredient_id) =
        spawn_worker_carrying(&mut app, 0.0, 0.0, IngredientKind::Patty);
    let griddle_id = app.world_mut().spawn_empty().id();
    app.world_mut().entity_mut(worker_id).insert(Cooking {
        griddle: griddle_id,
        ingredient: ingredient_id,
    });
    app.insert_resource(DayPhase::Closing);
    app.add_systems(Update, day_close_workers_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Cooking>(worker_id).is_none(),
        "day close clears Cooking"
    );
}
