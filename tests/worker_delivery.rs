//! End-to-end tests for worker food delivery (spec 018):
//! a free worker picks up matching food, carries it to a waiting
//! patron, the patron transitions to Dining, and the worker
//! returns home.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::food::Food;
use ten_top::game_state::Money;
use ten_top::patron::{Craving, FoodRequest, MealChoice, Patron, PatronState};
use ten_top::register::{Register, RegisterQueue, WaitingQueue};
use ten_top::worker::{Delivery, Worker, systems as worker_systems};

fn spawn_worker(app: &mut App, x: f32, y: f32) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Worker {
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
                craving: Craving::Taco,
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

fn spawn_food(app: &mut App, x: f32, y: f32, craving: Craving) -> Entity {
    app.world_mut()
        .spawn((
            Food { craving },
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Transform::from_xyz(x, y, 0.0),
        ))
        .id()
}

fn spawn_register(app: &mut App, queue: Vec<Entity>) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: 0.0, y: 0.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            Register {
                cravings: vec![Craving::Taco],
            },
            RegisterQueue {
                queue: Vec::new(),
                spacing: 24.0,
            },
            WaitingQueue {
                queue,
                spacing: 24.0,
            },
        ))
        .id()
}

fn position(app: &App, entity: Entity) -> Vec2 {
    let pos = app.world().get::<Position>(entity).unwrap();
    Vec2::new(pos.x, pos.y)
}

#[test]
fn test_delivery_end_to_end() {
    let mut app = harness::build_app();
    // The delivery system increments Money; the harness already
    // inserts Money::default() in build_app.
    let patron = spawn_patron(&mut app, 64.0, 0.0);
    app.world_mut()
        .entity_mut(patron)
        .insert(FoodRequest { craving: Craving::Taco });
    let worker = spawn_worker(&mut app, -100.0, 100.0);
    let food = spawn_food(&mut app, 0.0, 200.0, Craving::Taco);
    let _register = spawn_register(&mut app, vec![patron]);

    app.add_systems(
        Update,
        (
            worker_systems::worker_delivery_system,
            worker_systems::worker_movement_system,
            worker_systems::worker_carry_sync_system,
            ten_top::patron::systems::patron_movement_system,
            ten_top::common::nav::compute_path,
            worker_systems::worker_idle_system,
        )
            .chain(),
    );
    app.insert_resource(ten_top::common::nav::NavGrid::from_obstacles(&[]));

    // Step until the delivery completes: worker returns home and
    // frees itself. The patron is at (64, 0), food at (0, 200),
    // worker starts at (-100, 100) — 10s of walking is plenty.
    for _ in 0..600 {
        harness::step(&mut app);
        let w = app.world().get::<Worker>(worker).unwrap();
        if !w.is_busy && app.world().get::<Delivery>(worker).is_none() {
            break;
        }
    }

    let patron_state = app.world().get::<Patron>(patron).unwrap().state;
    assert_eq!(
        patron_state,
        PatronState::Dining,
        "patron transitions to Dining on delivery"
    );
    assert!(
        app.world().get::<FoodRequest>(patron).is_none(),
        "FoodRequest cleared"
    );
    assert!(
        app.world().get::<MealChoice>(patron).is_some(),
        "patron got a meal choice"
    );
    assert!(
        app.world().get::<Food>(food).is_none(),
        "food despawned on delivery"
    );
    assert!(
        !app.world().get::<Worker>(worker).unwrap().is_busy,
        "worker free after delivery"
    );
    // The worker returns home first (is_busy stays true until
    // arrival), then may pick a new wander destination.
    assert!(
        position(&app, worker).distance(Vec2::new(-100.0, 100.0)) <= 1.0
            || app.world().get::<Movement>(worker).unwrap().target.is_some(),
        "worker is home or has a new destination"
    );
    assert_eq!(app.world().get_resource::<Money>().unwrap().0, 10, "money +10");
}
