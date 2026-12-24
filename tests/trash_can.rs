//! Deterministic tests for the 034-trash-can behavior, using the headless
//! harness with `MessSpawnChance(1.0)` / `(0.0)` to control the mess/carry
//! split, and direct state setup (placed positions, finished `Timer`s).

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
use ten_top::trash_can::{TakingOut, TakingOutPhase, TrashCan, TrashLevel};
use ten_top::worker::{Worker, systems as worker_systems};

const CAN_POS: (f32, f32) = (320.0, -120.0);

fn set_mess_chance(app: &mut App, chance: f32) {
    app.insert_resource(MessSpawnChance(chance));
}

fn set_level(app: &mut App, level: u32) {
    app.insert_resource(TrashLevel(level));
}

fn level(app: &App) -> u32 {
    app.world().get_resource::<TrashLevel>().unwrap().0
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

fn spawn_can(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Position {
                x: CAN_POS.0,
                y: CAN_POS.1,
            },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
            TrashCan,
        ))
        .id()
}

fn spawn_seated_patron(app: &mut App, table: Entity, seat_index: usize) -> Entity {
    let seat = app.world().get::<Table>(table).unwrap().seat_positions[seat_index];
    app.world_mut()
        .spawn((
            Position {
                x: seat.x,
                y: seat.y,
            },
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
                target: Some(seat),
            },
        ))
        .id()
}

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

fn count_messes(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Mess>();
    q.iter(&app.world()).count()
}

#[test]
fn test_mess_vs_carry_split() {
    // 30% roll: mess-leaver walks offscreen, no trash target.
    let mut app = harness::build_app();
    set_mess_chance(&mut app, 1.0);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let table = spawn_table(&mut app, 0.0, -140.0, 4);
    let patron = spawn_seated_patron(&mut app, table, 0);

    app.add_systems(Update, patron_systems::patron_leaving_system);
    app.update();

    assert_eq!(count_messes(&mut app), 1, "mess spawned on leaving");
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::Leaving
    );

    // 0% roll: carrier targets the trash can, no mess.
    let mut app = harness::build_app();
    set_mess_chance(&mut app, 0.0);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let table = spawn_table(&mut app, 0.0, -140.0, 4);
    let patron = spawn_seated_patron(&mut app, table, 0);

    app.add_systems(Update, patron_systems::patron_leaving_system);
    app.update();

    assert_eq!(count_messes(&mut app), 0, "no mess for a carrier");
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::ToTrashCan
    );
    let movement = app.world().get::<Movement>(patron).unwrap();
    assert_eq!(movement.target, Some(Vec2::new(CAN_POS.0, CAN_POS.1)));
}

#[test]
fn test_deposit_increments_and_caps() {
    let mut app = harness::build_app();
    set_level(&mut app, 90);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);

    // Carrier adjacent to the can: +10, capped at 100, then leaves.
    let patron = app
        .world_mut()
        .spawn((
            Position {
                x: CAN_POS.0,
                y: CAN_POS.1,
            },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::ToTrashCan,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: Some(Vec2::new(CAN_POS.0, CAN_POS.1)),
            },
        ))
        .id();
    app.add_systems(Update, patron_systems::patron_leaving_system);
    app.update();
    assert_eq!(level(&app), 100, "deposit caps at 100");
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::Leaving
    );

    // Carrier 10px away: no increment.
    let mut app = harness::build_app();
    set_level(&mut app, 50);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let patron = app
        .world_mut()
        .spawn((
            Position {
                x: CAN_POS.0 + 10.0,
                y: CAN_POS.1,
            },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::ToTrashCan,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: Some(Vec2::new(CAN_POS.0, CAN_POS.1)),
            },
        ))
        .id();
    app.add_systems(Update, patron_systems::patron_leaving_system);
    app.update();
    assert_eq!(level(&app), 50, "no deposit until adjacent");
    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::ToTrashCan
    );
}

#[test]
fn test_worker_assigned_only_above_80() {
    // Level exactly 80: no assignment.
    let mut app = harness::build_app();
    set_level(&mut app, 80);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    app.add_systems(Update, worker_systems::worker_take_out_system);
    app.update();
    assert!(
        app.world().get::<TakingOut>(worker).is_none(),
        "80 is not above 80"
    );

    // Level 90: exactly one of two free workers is assigned.
    let mut app = harness::build_app();
    set_level(&mut app, 90);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let w1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let w2 = spawn_worker(&mut app, 0.0, 100.0, Vec2::new(0.0, 100.0));
    app.add_systems(Update, worker_systems::worker_take_out_system);
    app.update();
    let assigned = [w1, w2]
        .iter()
        .filter(|e| app.world().get::<TakingOut>(**e).is_some())
        .count();
    assert_eq!(assigned, 1, "exactly one worker takes out the trash");
    let taken = [w1, w2]
        .into_iter()
        .find(|e| app.world().get::<TakingOut>(*e).is_some())
        .unwrap();
    assert_eq!(
        app.world().get::<Movement>(taken).unwrap().target,
        Some(Vec2::new(CAN_POS.0, CAN_POS.1))
    );
    assert!(app.world().get::<Worker>(taken).unwrap().is_busy);
}

#[test]
fn test_take_out_resets_only_when_adjacent() {
    // Adjacent: reset to 0 and walk offscreen.
    let mut app = harness::build_app();
    set_level(&mut app, 100);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let worker = spawn_worker(&mut app, CAN_POS.0, CAN_POS.1, Vec2::new(-100.0, 100.0));
    app.world_mut()
        .entity_mut(worker)
        .insert(TakingOut {
            phase: TakingOutPhase::ToCan,
            wait: Timer::from_seconds(3.0, TimerMode::Once),
        });
    app.add_systems(Update, worker_systems::worker_take_out_system);
    app.update();
    assert_eq!(level(&app), 0, "adjacent pickup resets the level");
    assert_eq!(
        app.world().get::<TakingOut>(worker).unwrap().phase,
        TakingOutPhase::Offscreen
    );

    // 10px away: no reset.
    let mut app = harness::build_app();
    set_level(&mut app, 100);
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    let worker = spawn_worker(&mut app, CAN_POS.0 + 10.0, CAN_POS.1, Vec2::new(-100.0, 100.0));
    app.world_mut()
        .entity_mut(worker)
        .insert(TakingOut {
            phase: TakingOutPhase::ToCan,
            wait: Timer::from_seconds(3.0, TimerMode::Once),
        });
    app.add_systems(Update, worker_systems::worker_take_out_system);
    app.update();
    assert_eq!(level(&app), 100, "no reset until adjacent");
    assert_eq!(
        app.world().get::<TakingOut>(worker).unwrap().phase,
        TakingOutPhase::ToCan
    );
}

#[test]
fn test_offscreen_wait_then_home() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    spawn_can(&mut app);
    // Worker past the despawn threshold, wait already finished.
    let worker = spawn_worker(&mut app, 680.0, 100.0, Vec2::new(-100.0, 100.0));
    app.world_mut().entity_mut(worker).insert(TakingOut {
        phase: TakingOutPhase::Offscreen,
        wait: Timer::from_seconds(0.0, TimerMode::Once),
    });
    app.world_mut()
        .entity_mut(worker)
        .get_mut::<Worker>()
        .unwrap()
        .is_busy = true;
    app.add_systems(Update, worker_systems::worker_take_out_system);
    app.update();

    assert_eq!(
        app.world().get::<TakingOut>(worker).unwrap().phase,
        TakingOutPhase::ReturningHome
    );
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(-100.0, 100.0)),
        "headed home"
    );
    assert!(app.world().get::<Worker>(worker).unwrap().is_busy);

    // Arrive home: TakingOut cleared, is_busy false.
    app.world_mut().entity_mut(worker).insert(Position {
        x: -100.0,
        y: 100.0,
    });
    app.update();
    assert!(
        app.world().get::<TakingOut>(worker).is_none(),
        "TakingOut cleared on arrival home"
    );
    assert!(!app.world().get::<Worker>(worker).unwrap().is_busy);
    assert_eq!(app.world().get::<Movement>(worker).unwrap().target, None);
}
