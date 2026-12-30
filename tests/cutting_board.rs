//! Tests for the cutting board exchange (spec 045): assignment,
//! execution, non-tomato gating, and day-close clearing. The
//! system is added ungated, as in `tests/plate.rs`.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::cutting_board::CuttingBoard;
use ten_top::day::DayPhase;
use ten_top::day::systems::day_close_workers_system;
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::plate::Plate;
use ten_top::worker::{Carrying, Cutting, FulfillingOrder, OrderStep, Worker};
use ten_top::workstation::{WorkStation, WorkStationSide};

fn spawn_board(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 256.0, y: 200.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
            CuttingBoard::default(),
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
                step: OrderStep::CutTomato,
            },
        ))
        .id();
    (worker_id, ingredient_id)
}

#[test]
fn test_exchange_assignment() {
    let mut app = harness::build_app();
    spawn_board(&mut app);
    // Worker away from the board, carrying a Tomato.
    let (worker_id, _) = spawn_worker_carrying(&mut app, 0.0, 0.0, IngredientKind::Tomato);
    app.add_systems(
        Update,
        ten_top::cutting_board::systems::cutting_exchange_system,
    );
    harness::step(&mut app);

    assert!(
        app.world().get::<Cutting>(worker_id).is_some(),
        "Cutting is assigned"
    );
    assert!(app.world().get::<Worker>(worker_id).unwrap().is_busy);
    assert_eq!(
        app.world().get::<Movement>(worker_id).unwrap().target,
        Some(Vec2::new(256.0, 136.0)),
        "target is the board front spot"
    );
}

#[test]
fn test_exchange_execution() {
    let mut app = harness::build_app();
    spawn_board(&mut app);
    // Plate present so the order worker targets its front after cutting.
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
    // Worker in front of the board (256, 136), carrying a Tomato.
    let (worker_id, tomato_id) =
        spawn_worker_carrying(&mut app, 256.0, 136.0, IngredientKind::Tomato);
    app.add_systems(
        Update,
        ten_top::cutting_board::systems::cutting_exchange_system,
    );
    harness::step(&mut app);

    assert!(
        app.world().get::<Ingredient>(tomato_id).is_none(),
        "the Tomato entity is despawned"
    );
    let carrying = app
        .world()
        .get::<Carrying>(worker_id)
        .expect("still carrying after exchange");
    let new_ingredient = app
        .world()
        .get::<Ingredient>(carrying.ingredient)
        .expect("new ingredient exists");
    assert_eq!(new_ingredient.kind, IngredientKind::SlicedTomato);
    let pos = app.world().get::<Position>(carrying.ingredient).unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (256.0, 136.0),
        "new ingredient at the worker"
    );
    assert!(
        app.world().get::<Cutting>(worker_id).is_none(),
        "Cutting is removed"
    );
    let worker = app.world().get::<Worker>(worker_id).unwrap();
    assert!(worker.is_busy, "order worker stays busy after cutting");
    assert_eq!(
        app.world().get::<Movement>(worker_id).unwrap().target,
        Some(Vec2::new(512.0, 200.0 - 16.0 - 32.0)),
        "order worker targets the plate front after cutting"
    );
}

#[test]
fn test_non_tomato_no_exchange() {
    let mut app = harness::build_app();
    spawn_board(&mut app);
    let (worker_id, ingredient_id) =
        spawn_worker_carrying(&mut app, 256.0, 136.0, IngredientKind::Cheese);
    app.add_systems(
        Update,
        ten_top::cutting_board::systems::cutting_exchange_system,
    );
    harness::step(&mut app);

    assert!(
        app.world().get::<Cutting>(worker_id).is_none(),
        "no Cutting for a non-Tomato"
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
fn test_day_close_clears_cutting() {
    let mut app = harness::build_app();
    let (worker_id, ingredient_id) =
        spawn_worker_carrying(&mut app, 0.0, 0.0, IngredientKind::Tomato);
    let board_id = app.world_mut().spawn_empty().id();
    app.world_mut().entity_mut(worker_id).insert(Cutting {
        board: board_id,
        ingredient: ingredient_id,
    });
    app.insert_resource(DayPhase::Closing);
    app.add_systems(Update, day_close_workers_system);
    harness::step(&mut app);

    assert!(
        app.world().get::<Cutting>(worker_id).is_none(),
        "day close clears Cutting"
    );
}
