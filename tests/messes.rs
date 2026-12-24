//! Deterministic tests for the 032-messes behavior, using the headless
//! harness with `MessSpawnChance(1.0)` so the mess roll is never random.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::game_state::MessSpawnChance;
use ten_top::mess::Mess;
use ten_top::patron::{
    Craving, DiningTimer, MealChoice, MealChoiceKind, Patron, PatronState,
    systems as patron_systems,
};
use ten_top::table::{Seated, Table};
use ten_top::worker::{Cleaning, Worker, systems as worker_systems};

fn set_mess_chance(app: &mut App, chance: f32) {
    app.insert_resource(MessSpawnChance(chance));
}

fn spawn_table(app: &mut App, x: f32, y: f32, seats: usize) -> Entity {
    let seat_positions = ten_top::table::seat_positions(Vec2::new(x, y), seats);
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 96.0,
                height: 64.0,
            },
            Table {
                seats,
                seat_positions,
            },
        ))
        .id()
}

fn spawn_seated_patron(app: &mut App, table: Entity, seat_index: usize, pos: Position) -> Entity {
    app.world_mut()
        .spawn((
            Position { x: pos.x, y: pos.y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::Dining,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            MealChoice(MealChoiceKind::EatIn),
            DiningTimer(Timer::from_seconds(0.0, TimerMode::Once)),
            Seated { table, seat_index },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id()
}

fn count_messes(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Mess>();
    q.iter(&app.world()).count()
}

#[test]
fn test_mess_spawns_when_seated_patron_leaves() {
    let mut app = harness::build_app();
    set_mess_chance(&mut app, 1.0);
    harness::enter_level_one(&mut app);

    let table = spawn_table(&mut app, 0.0, -140.0, 4);
    // Seated, arrived (target = seat position, within 1.0), finished timer.
    let seat = app.world().get::<Table>(table).unwrap().seat_positions[0];
    let patron = spawn_seated_patron(
        &mut app,
        table,
        0,
        Position {
            x: seat.x,
            y: seat.y,
        },
    );
    app.world_mut().entity_mut(patron).insert(Movement {
        speed: 100.0,
        direction: 0.0,
        target: Some(seat),
    });

    assert_eq!(
        count_messes(&mut app),
        0,
        "no mess before the patron leaves"
    );

    app.add_systems(Update, patron_systems::patron_leaving_system);
    app.update();

    assert_eq!(
        count_messes(&mut app),
        1,
        "a mess should spawn at the table center"
    );
    let mut q = app.world_mut().query::<(&Mess, &Position)>();
    let (_, mess_pos) = q.iter(&app.world()).next().unwrap();
    assert_eq!(
        (mess_pos.x, mess_pos.y),
        (0.0, -140.0),
        "mess at the table center"
    );
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::Leaving
    );
}

#[test]
fn test_worker_cleans_mess() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);

    // Worker already at the mess position, free, no Delivery/Serving.
    let worker = app
        .world_mut()
        .spawn((
            Position { x: 0.0, y: -140.0 },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Worker {
                role: Role::Server,
                is_busy: false,
                home: Vec2::new(-100.0, 100.0),
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id();
    let mess = app
        .world_mut()
        .spawn((
            Mess::default(),
            Position { x: 0.0, y: -140.0 },
            Dimensions {
                width: 16.0,
                height: 16.0,
            },
        ))
        .id();
    // Pre-assign Cleaning so the worker is in the "arrived" branch; the
    // system despawns the mess and removes Cleaning on the same frame.
    app.world_mut().entity_mut(worker).insert(Cleaning { mess });

    app.add_systems(Update, worker_systems::worker_cleaning_system);
    app.update();

    assert!(
        app.world().get_entity(mess).is_err(),
        "mess should be despawned"
    );
    assert!(
        app.world().get::<Cleaning>(worker).is_none(),
        "Cleaning should be removed"
    );
}

#[test]
fn test_no_seating_at_messy_table() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);

    let table = spawn_table(&mut app, 0.0, -140.0, 4);
    let mess = app
        .world_mut()
        .spawn((
            Mess::default(),
            Position { x: 0.0, y: -140.0 },
            Dimensions {
                width: 16.0,
                height: 16.0,
            },
        ))
        .id();

    // Dining EatIn patron, not seated.
    let patron = app
        .world_mut()
        .spawn((
            Position { x: 0.0, y: -100.0 },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::Dining,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            MealChoice(MealChoiceKind::EatIn),
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id();

    app.add_systems(Update, patron_systems::seat_assignment_system);
    app.update();

    assert!(
        app.world().get::<Seated>(patron).is_none(),
        "patron should not be seated at a messy table"
    );

    // Clean the mess: the next run seats the patron.
    app.world_mut().despawn(mess);
    app.update();

    assert!(
        app.world().get::<Seated>(patron).is_some(),
        "patron should be seated after the mess is cleaned"
    );
    let seated = app.world().get::<Seated>(patron).unwrap();
    assert_eq!(seated.table, table);
}
