//! Deterministic tests for the 036-wages behavior (041: paydays run
//! daily), using the headless harness with `ManualDuration(1/60s)`
//! and direct state setup.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::day::systems::day_clock_system;
use ten_top::day::{DAY_LENGTH, DayClock, DayLedger, DayPhase};
use ten_top::game_state::Money;
use ten_top::wages::{PAY_PERIOD_DAYS, Paid, WageLedger};
use ten_top::worker::{Delivery, Worker};

fn spawn_worker(app: &mut App, x: f32, y: f32, home: Vec2) -> Entity {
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
                home,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id()
}

/// Advances one day: set `Closing` with `elapsed` at `DAY_LENGTH`, run
/// `day_clock_system` once, and let the day advance (no patrons, worker
/// already home).
fn advance_day(app: &mut App) {
    app.insert_resource(DayPhase::Closing);
    app.world_mut()
        .get_resource_mut::<DayClock>()
        .unwrap()
        .elapsed = DAY_LENGTH;
    app.update();
}

fn ledger(app: &App) -> WageLedger {
    *app.world().get_resource::<WageLedger>().unwrap()
}

fn money(app: &App) -> u32 {
    app.world().get_resource::<Money>().unwrap().0
}

fn day_ledger(app: &App) -> DayLedger {
    *app.world().get_resource::<DayLedger>().unwrap()
}

#[test]
fn test_payday_pays_all_when_funded() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(50));
    app.insert_resource(WageLedger {
        next_payday: 7,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 6;
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let w2 = spawn_worker(&mut app, 0.0, 100.0, Vec2::new(0.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 0, "both workers paid $25");
    assert!(app.world().get::<Paid>(w1).is_some());
    assert!(app.world().get::<Paid>(w2).is_some());
    assert_eq!(ledger(&app).next_payday, 7 + PAY_PERIOD_DAYS);
    assert_eq!(day_ledger(&app).labor, 50, "both wages recorded as labor");
    assert_eq!(app.world().get_resource::<DayClock>().unwrap().day, 7);
}

#[test]
fn test_payday_partial_shortfall() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(25));
    app.insert_resource(WageLedger {
        next_payday: 7,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 6;
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let w2 = spawn_worker(&mut app, 0.0, 100.0, Vec2::new(0.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 0, "first worker paid in full");
    assert!(app.world().get::<Paid>(w1).is_some());
    assert!(
        app.world().get_entity(w2).is_err(),
        "second worker quits (despawned)"
    );
    assert_eq!(ledger(&app).next_payday, 7 + PAY_PERIOD_DAYS);
    assert_eq!(day_ledger(&app).labor, 25, "only the paid wage is labor");
}

#[test]
fn test_payday_no_funds() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(10));
    app.insert_resource(WageLedger {
        next_payday: 7,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 6;
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let w2 = spawn_worker(&mut app, 0.0, 100.0, Vec2::new(0.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 10, "no partial payment");
    assert!(app.world().get_entity(w1).is_err());
    assert!(app.world().get_entity(w2).is_err());
    assert_eq!(ledger(&app).next_payday, 7 + PAY_PERIOD_DAYS);
    assert_eq!(day_ledger(&app).labor, 0, "no wages paid, no labor");
}

#[test]
fn test_no_payday_before_day() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(50));
    app.insert_resource(WageLedger {
        next_payday: 7,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 5;
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 50, "no payday before day 7");
    assert!(app.world().get::<Paid>(w1).is_none());
    assert_eq!(ledger(&app).next_payday, 7, "payday not advanced");
    assert_eq!(day_ledger(&app).labor, 0);
}

#[test]
fn test_payday_clears_assignments_on_quit() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(0));
    app.insert_resource(WageLedger {
        next_payday: 7,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 6;
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let patron = app
        .world_mut()
        .spawn((Position { x: 0.0, y: -100.0 },))
        .id();
    let food = app.world_mut().spawn((Position { x: 0.0, y: 200.0 },)).id();
    app.world_mut().entity_mut(worker).insert(Delivery {
        food,
        patron,
        carried: false,
    });

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert!(
        app.world().get_entity(worker).is_err(),
        "worker with a delivery quits and despawns"
    );
}

/// Paydays run every day (spec 041): the default ledger's
/// `next_payday` is `PAY_PERIOD_DAYS` = 1, so each day end pays.
#[test]
fn test_payday_runs_every_day() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(100));
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 1;
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 75, "day 1 wages paid at the first day end");
    assert!(app.world().get::<Paid>(w1).is_some());
    assert_eq!(ledger(&app).next_payday, 2);

    advance_day(&mut app);

    assert_eq!(money(&app), 50, "day 2 wages paid at the next day end");
    assert_eq!(ledger(&app).next_payday, 3);
    assert_eq!(day_ledger(&app).labor, 50, "two paydays, two wages");
}
