//! Deterministic tests for the 037-month-rent behavior, using the
//! headless harness with `ManualDuration(1/60s)` and direct state setup.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::day::systems::{DayClockText, day_clock_system, day_clock_ui_system};
use ten_top::day::{DAY_LENGTH, DayClock, DayPhase};
use ten_top::game_state::{GameStates, Money};
use ten_top::rent::{GameOverScreen, RentLedger};
use ten_top::wages::{Paid, WageLedger};
use ten_top::worker::Worker;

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

fn ledger(app: &App) -> RentLedger {
    *app.world().get_resource::<RentLedger>().unwrap()
}

fn money(app: &App) -> u32 {
    app.world().get_resource::<Money>().unwrap().0
}

fn state(app: &App) -> GameStates {
    app.world()
        .get_resource::<State<GameStates>>()
        .unwrap()
        .get()
        .clone()
}

fn count_game_over_screens(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&GameOverScreen>();
    q.iter(&app.world()).count()
}

fn count_clock_text(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&DayClockText>();
    q.iter(&app.world()).count()
}

fn clock_text(app: &mut App) -> String {
    let mut q = app.world_mut().query::<(&Text, &DayClockText)>();
    q.iter(&app.world()).next().unwrap().0.0.clone()
}

#[test]
fn test_rent_paid_when_funded() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(200));
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 30;

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 0, "rent deducted in full");
    assert_eq!(ledger(&app).next_rent_due, 61);
    assert_eq!(ledger(&app).month, 2);
    assert_eq!(state(&app), GameStates::LevelOne);
    assert_eq!(count_game_over_screens(&mut app), 0);
}

#[test]
fn test_rent_seizes_when_short() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(199));
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 30;

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);
    // One more frame so `StateTransition` applies the `NextState`.
    app.update();

    assert_eq!(state(&app), GameStates::GameOver);
    assert_eq!(money(&app), 199, "no deduction on seizure");
    assert_eq!(ledger(&app).next_rent_due, 31, "due unchanged on seizure");
    assert_eq!(
        count_game_over_screens(&mut app),
        1,
        "one seizure screen spawned"
    );
}

#[test]
fn test_no_rent_before_due() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(200));
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 29;

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    assert_eq!(money(&app), 200, "no rent before day 31");
    assert_eq!(ledger(&app).next_rent_due, 31);
    assert_eq!(ledger(&app).month, 1);
    assert_eq!(state(&app), GameStates::LevelOne);
}

#[test]
fn test_rent_before_wages_on_same_day() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(200));
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.insert_resource(WageLedger {
        next_payday: 31,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 30;
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);

    // Rent takes the money first, leaving nothing for the payday, so
    // the worker quits without being paid.
    assert_eq!(money(&app), 0);
    assert_eq!(ledger(&app).next_rent_due, 61);
    assert!(app.world().get::<Paid>(worker).is_none());
    assert!(
        app.world().get_entity(worker).is_err(),
        "worker quits (despawned) on unpaid payday"
    );
}

#[test]
fn test_rent_seizure_preempts_wages() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    app.insert_resource(Money(199));
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.insert_resource(WageLedger {
        next_payday: 31,
        wage: 25,
    });
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 30;
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));

    app.add_systems(Update, day_clock_system);
    advance_day(&mut app);
    // One more frame so `StateTransition` applies the `NextState`.
    app.update();

    assert_eq!(state(&app), GameStates::GameOver);
    assert_eq!(money(&app), 199);
    assert!(
        app.world().get_entity(worker).is_ok(),
        "seizure takes precedence: worker is not paid, not quit"
    );
}

#[test]
fn test_clock_shows_time_only() {
    let mut app = harness::build_app();
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.insert_resource(WageLedger {
        next_payday: 35,
        wage: 25,
    });
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 29;
    assert_eq!(count_clock_text(&mut app), 1);

    app.add_systems(Update, day_clock_ui_system);
    app.update();

    // The HUD clock shows time only: no day number, no rent
    // countdown (those live on the intermission banner).
    assert_eq!(clock_text(&mut app), "08:00");
}

#[test]
fn test_clock_shows_time_only_regardless_of_rent() {
    let mut app = harness::build_app();
    app.insert_resource(RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    app.insert_resource(WageLedger {
        next_payday: 35,
        wage: 25,
    });
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    app.world_mut().get_resource_mut::<DayClock>().unwrap().day = 27;

    app.add_systems(Update, day_clock_ui_system);
    app.update();

    assert_eq!(clock_text(&mut app), "08:00");
}
