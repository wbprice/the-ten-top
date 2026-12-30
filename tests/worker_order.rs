//! Tests for spec 052: worker order fulfillment (hamburger).

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::cooler::Cooler;
use ten_top::ingredient::{Ingredient, IngredientKind};
use ten_top::patron::{Craving, FoodRequest, Patron, PatronState};
use ten_top::plate::Plate;
use ten_top::register::{Register, RegisterQueue, WaitingQueue};
use ten_top::worker::{
    Carrying, FulfillingOrder, OrderStep, needed_ingredient, next_step, systems as worker_systems,
};
use ten_top::workstation::{WorkStation, WorkStationSide};

fn spawn_worker(app: &mut App, x: f32, y: f32) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            ten_top::worker::Worker {
                role: Role::Server,
                is_busy: false,
                home: Vec2::new(x, y),
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
        ))
        .id()
}

fn spawn_patron(app: &mut App, x: f32, y: f32) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::Waiting,
                hunger: 90.0,
                patience: 50.0,
                craving: Craving::Hamburger,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
        ))
        .id()
}

fn spawn_cooler(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 384.0, y: 200.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
            Cooler {
                stock: vec![
                    (IngredientKind::Patty, 50),
                    (IngredientKind::Bun, 50),
                    (IngredientKind::Tomato, 50),
                ],
            },
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

fn spawn_register(app: &mut App, waiting: Vec<Entity>) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 0.0, y: 0.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Register {
                cravings: vec![Craving::Hamburger],
            },
            RegisterQueue {
                queue: Vec::new(),
                spacing: 24.0,
            },
            WaitingQueue {
                queue: waiting,
                spacing: 24.0,
            },
        ))
        .id()
}

#[test]
fn test_order_assignment() {
    let mut app = harness::build_app();
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut().entity_mut(patron).insert(FoodRequest {
        craving: Craving::Hamburger,
    });
    let worker = spawn_worker(&mut app, -100.0, 100.0);
    spawn_cooler(&mut app);
    spawn_register(&mut app, vec![patron]);
    app.add_systems(Update, worker_systems::worker_order_assignment_system);
    harness::step(&mut app);

    let order = app
        .world()
        .get::<FulfillingOrder>(worker)
        .expect("worker assigned an order");
    assert_eq!(order.patron, patron);
    assert_eq!(order.step, OrderStep::PullBun);
    assert!(
        app.world()
            .get::<ten_top::worker::Worker>(worker)
            .unwrap()
            .is_busy
    );
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(384.0, 200.0 - 32.0 - 32.0)),
        "worker targets the cooler front spot"
    );
}

#[test]
fn test_order_assignment_one_per_patron() {
    let mut app = harness::build_app();
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut().entity_mut(patron).insert(FoodRequest {
        craving: Craving::Hamburger,
    });
    let worker_a = spawn_worker(&mut app, -100.0, 100.0);
    let worker_b = spawn_worker(&mut app, 100.0, 100.0);
    spawn_cooler(&mut app);
    spawn_register(&mut app, vec![patron]);
    app.add_systems(Update, worker_systems::worker_order_assignment_system);
    harness::step(&mut app);

    let assigned = [worker_a, worker_b]
        .iter()
        .filter(|&w| app.world().get::<FulfillingOrder>(*w).is_some())
        .count();
    assert_eq!(assigned, 1, "only one worker claims the patron");
}

#[test]
fn test_idle_worker_returns_home() {
    let mut app = harness::build_app();
    // A worker away from home, with a station present (cooler).
    let worker = spawn_worker(&mut app, 0.0, 0.0);
    // Home is where the worker spawned; move them away and record home.
    {
        let mut ent = app.world_mut().entity_mut(worker);
        if let Some(mut pos) = ent.get_mut::<Position>() {
            pos.x = 100.0;
            pos.y = 100.0;
        }
        if let Some(mut w) = ent.get_mut::<ten_top::worker::Worker>() {
            w.home = Vec2::new(0.0, 0.0);
        }
    }
    spawn_cooler(&mut app);
    app.add_systems(Update, worker_systems::worker_idle_system);
    harness::step(&mut app);

    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(0.0, 0.0)),
        "idle worker targets home, not a station"
    );
}

fn spawn_plate(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 512.0, y: 200.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Plate::default(),
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

fn spawn_cooler_with_stock(app: &mut App, stock: Vec<(IngredientKind, u32)>) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 384.0, y: 200.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
            Cooler { stock },
            WorkStation {
                side: WorkStationSide::South,
            },
        ))
        .id()
}

#[test]
fn test_full_hamburger_order_sequence() {
    let mut app = harness::build_app();
    spawn_cooler_with_stock(
        &mut app,
        vec![
            (IngredientKind::Patty, 50),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
            (IngredientKind::Cheese, 50),
        ],
    );
    spawn_plate(&mut app);
    // Griddle at the window edge (640) would be unreachable in
    // the nav grid; place it inward so the order can complete.
    app.world_mut().spawn((
        Position { x: 560.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        ten_top::griddle::Griddle {},
        WorkStation {
            side: WorkStationSide::South,
        },
    ));
    app.world_mut().spawn((
        Position { x: 256.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        ten_top::cutting_board::CuttingBoard::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
    ));
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut().entity_mut(patron).insert(FoodRequest {
        craving: Craving::Hamburger,
    });
    spawn_register(&mut app, vec![patron]);
    let worker = spawn_worker(&mut app, -100.0, 100.0);
    app.add_systems(
        Update,
        (
            worker_systems::worker_order_assignment_system,
            ten_top::cooler::systems::cooler_pull_system,
            ten_top::griddle::systems::griddle_exchange_system,
            ten_top::cutting_board::systems::cutting_exchange_system,
            ten_top::plate::systems::plate_place_system,
            worker_systems::worker_delivery_system,
            worker_systems::worker_movement_system,
            worker_systems::worker_carry_sync_system,
            ten_top::patron::systems::patron_movement_system,
            ten_top::common::nav::compute_path,
        )
            .chain(),
    );
    app.insert_resource(ten_top::common::nav::NavGrid::from_obstacles(&[]));
    app.insert_resource(ten_top::day::DayLedger::default());

    for _ in 0..3000 {
        harness::step(&mut app);
        if app.world().get::<Patron>(patron).unwrap().state == PatronState::Dining {
            break;
        }
    }
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::Dining,
        "patron receives the hamburger the order worker fulfilled"
    );
    // Worker returns home after delivery; wait for that.
    for _ in 0..600 {
        harness::step(&mut app);
        if !app
            .world()
            .get::<ten_top::worker::Worker>(worker)
            .unwrap()
            .is_busy
        {
            break;
        }
    }
    assert!(app.world().get::<FulfillingOrder>(worker).is_none());
    assert!(
        !app.world()
            .get::<ten_top::worker::Worker>(worker)
            .unwrap()
            .is_busy
    );
    assert_eq!(
        app.world()
            .get_resource::<ten_top::game_state::Money>()
            .unwrap()
            .0,
        510,
        "delivery income recorded on top of the $500 starting amount"
    );
}

#[test]
fn test_cooler_pulls_needed_kind() {
    let mut app = harness::build_app();
    // Patty first in stock: a first-stock pull would grab Patty.
    spawn_cooler_with_stock(
        &mut app,
        vec![
            (IngredientKind::Patty, 50),
            (IngredientKind::Bun, 50),
            (IngredientKind::Tomato, 50),
        ],
    );
    spawn_plate(&mut app);
    let worker = spawn_worker(&mut app, 384.0, 200.0 - 32.0 - 32.0);
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut().entity_mut(worker).insert(FulfillingOrder {
        patron,
        step: OrderStep::PullBun,
    });
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);

    let mut q = app.world_mut().query::<&Cooler>();
    assert_eq!(
        q.iter(app.world()).next().unwrap().stock,
        vec![
            (IngredientKind::Patty, 50),
            (IngredientKind::Bun, 49),
            (IngredientKind::Tomato, 50),
        ],
        "pulls Bun for PullBun, not first-stocked Patty"
    );
    let mut ing_q = app.world_mut().query::<&Ingredient>();
    assert_eq!(
        ing_q.iter(app.world()).next().unwrap().kind,
        IngredientKind::Bun
    );
    let order = app
        .world()
        .get::<FulfillingOrder>(worker)
        .expect("order still present");
    assert_eq!(order.step, OrderStep::PlaceBun);
    assert!(
        app.world()
            .get::<ten_top::worker::Worker>(worker)
            .unwrap()
            .is_busy
    );
    // Target: plate front (512, 200 - 16 - 32).
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(512.0, 200.0 - 16.0 - 32.0))
    );
}

#[test]
fn test_cooler_no_pull_wrong_step() {
    let mut app = harness::build_app();
    spawn_cooler_with_stock(&mut app, vec![(IngredientKind::Bun, 50)]);
    let worker = spawn_worker(&mut app, 384.0, 200.0 - 32.0 - 32.0);
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut().entity_mut(worker).insert(FulfillingOrder {
        patron,
        step: OrderStep::PlaceBun,
    });
    app.add_systems(Update, ten_top::cooler::systems::cooler_pull_system);
    harness::step(&mut app);
    let mut q = app.world_mut().query::<&Cooler>();
    assert_eq!(
        q.iter(app.world()).next().unwrap().stock,
        vec![(IngredientKind::Bun, 50)]
    );
    let mut ing_q = app.world_mut().query::<&Ingredient>();
    assert_eq!(ing_q.iter(app.world()).count(), 0);
}

#[test]
fn test_order_step_helpers() {
    assert_eq!(
        needed_ingredient(OrderStep::PullBun),
        Some(IngredientKind::Bun)
    );
    assert_eq!(
        needed_ingredient(OrderStep::PullPatty),
        Some(IngredientKind::Patty)
    );
    assert_eq!(
        needed_ingredient(OrderStep::PullTomato),
        Some(IngredientKind::Tomato)
    );
    assert_eq!(needed_ingredient(OrderStep::PlaceBun), None);
    assert_eq!(needed_ingredient(OrderStep::GrillPatty), None);
    assert_eq!(needed_ingredient(OrderStep::Deliver), None);

    assert_eq!(next_step(OrderStep::PullBun), Some(OrderStep::PlaceBun));
    assert_eq!(next_step(OrderStep::PlaceBun), Some(OrderStep::PullPatty));
    assert_eq!(next_step(OrderStep::PullPatty), Some(OrderStep::GrillPatty));
    assert_eq!(
        next_step(OrderStep::GrillPatty),
        Some(OrderStep::PlacePatty)
    );
    assert_eq!(
        next_step(OrderStep::PlacePatty),
        Some(OrderStep::PullTomato)
    );
    assert_eq!(next_step(OrderStep::PullTomato), Some(OrderStep::CutTomato));
    assert_eq!(
        next_step(OrderStep::CutTomato),
        Some(OrderStep::PlaceTomato)
    );
    assert_eq!(next_step(OrderStep::PlaceTomato), Some(OrderStep::Deliver));
    assert_eq!(next_step(OrderStep::Deliver), None);
}
