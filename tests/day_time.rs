//! Deterministic tests for the 035-day-time behavior, using the headless
//! harness with `ManualDuration(1/60s)` and direct state setup.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::day::systems::{
    day_clock_system, day_close_patrons_system, day_close_workers_system, fade_overlay_system,
};
use ten_top::day::{DAY_LENGTH, FADE_DURATION, DayClock, DayPhase, FadeOverlay, format_clock};
use ten_top::game_state::{MessSpawnChance, PatronSpawnerTimer};
use ten_top::mess::Mess;
use ten_top::patron::{
    Craving, MealChoice, MealChoiceKind, Patron, PatronState, systems as patron_systems,
};
use ten_top::table::{Seated, Table};
use ten_top::trash_can::TrashLevel;
use ten_top::worker::{Delivery, Worker};

fn set_clock(app: &mut App, day: u32, elapsed: f32) {
    app.insert_resource(DayClock { day, elapsed });
}

fn set_phase(app: &mut App, phase: DayPhase) {
    app.insert_resource(phase);
}

fn clock(app: &App) -> DayClock {
    *app.world().get_resource::<DayClock>().unwrap()
}

fn phase(app: &App) -> DayPhase {
    *app.world().get_resource::<DayPhase>().unwrap()
}

fn spawn_patron(app: &mut App, x: f32, y: f32, state: PatronState) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id()
}

fn spawn_worker(app: &mut App, x: f32, y: f32, home: Vec2, is_busy: bool) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Worker {
                role: Role::Server,
                is_busy,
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

fn count_patrons(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Patron>();
    q.iter(&app.world()).count()
}

fn count_messes(app: &mut App) -> usize {
    let mut q = app.world_mut().query::<&Mess>();
    q.iter(&app.world()).count()
}

#[test]
fn test_clock_ticks_and_closes() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH - 1.0 / 60.0);
    app.add_systems(Update, day_clock_system);
    app.update();

    let c = clock(&app);
    assert_eq!(c.elapsed, DAY_LENGTH, "elapsed frozen at DAY_LENGTH");
    assert_eq!(phase(&app), DayPhase::Closing);
    assert_eq!(c.day, 1, "day does not advance until everyone leaves");
}

#[test]
fn test_close_sends_everyone_home() {
    let mut app = harness::build_app();
    app.insert_resource(MessSpawnChance(0.0));
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Closing);

    let patron = spawn_patron(&mut app, 0.0, -100.0, PatronState::Queuing);
    let worker = spawn_worker(&mut app, -50.0, 100.0, Vec2::new(-100.0, 100.0), true);
    let food = app.world_mut().spawn((Position { x: 0.0, y: 200.0 },)).id();
    app.world_mut().entity_mut(worker).insert(Delivery {
        food,
        patron,
        carried: false,
    });

    app.add_systems(
        Update,
        (day_close_patrons_system, day_close_workers_system).chain(),
    );
    app.update();

    assert_eq!(
        app.world().get::<Patron>(patron).unwrap().state,
        PatronState::Leaving
    );
    assert_eq!(
        app.world().get::<Movement>(patron).unwrap().target,
        Some(Vec2::new(740.0, -100.0)),
        "patron heads offscreen"
    );
    assert!(
        app.world().get::<Delivery>(worker).is_none(),
        "delivery cleared"
    );
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(-100.0, 100.0)),
        "worker heads home"
    );
}

#[test]
fn test_next_day_starts_when_empty() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);
    app.insert_resource(TrashLevel(90));
    // Worker already home, not busy, no target.
    spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0), false);

    app.add_systems(Update, day_clock_system);
    app.update();

    let c = clock(&app);
    assert_eq!(c.day, 2, "day advanced");
    assert_eq!(c.elapsed, 0.0, "clock reset");
    assert_eq!(phase(&app), DayPhase::Open);
    assert_eq!(app.world().get_resource::<TrashLevel>().unwrap().0, 0);
}

fn spawn_overlay(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            bevy::ui::Node {
                width: bevy::ui::Val::Percent(100.0),
                height: bevy::ui::Val::Percent(100.0),
                ..Default::default()
            },
            bevy::ui::BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            FadeOverlay,
        ))
        .id()
}

fn overlay_alpha(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<bevy::ui::BackgroundColor>(entity)
        .unwrap()
        .0
        .alpha()
}

#[test]
fn test_fade_in_on_closing() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Closing);
    let overlay = spawn_overlay(&mut app);
    app.add_systems(Update, fade_overlay_system);

    // 120 frames at 1/60s = FADE_DURATION (2s).
    for _ in 0..120 {
        harness::step(&mut app);
    }
    assert_eq!(
        overlay_alpha(&app, overlay),
        1.0,
        "overlay fully black after FADE_DURATION"
    );
    harness::step(&mut app);
    assert_eq!(overlay_alpha(&app, overlay), 1.0, "alpha clamps at 1.0");
}

#[test]
fn test_fade_out_on_next_day() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Open);
    let overlay = spawn_overlay(&mut app);
    app.world_mut()
        .entity_mut(overlay)
        .get_mut::<bevy::ui::BackgroundColor>()
        .unwrap()
        .0 = Color::srgba(0.0, 0.0, 0.0, 1.0);
    app.add_systems(Update, fade_overlay_system);

    for _ in 0..120 {
        harness::step(&mut app);
    }
    assert_eq!(
        overlay_alpha(&app, overlay),
        0.0,
        "overlay transparent after FADE_DURATION"
    );
    harness::step(&mut app);
    assert_eq!(overlay_alpha(&app, overlay), 0.0, "alpha clamps at 0.0");
}

#[test]
fn test_fade_does_not_start_while_open() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Open);
    let overlay = spawn_overlay(&mut app);
    app.add_systems(Update, fade_overlay_system);

    for _ in 0..120 {
        harness::step(&mut app);
    }
    assert_eq!(overlay_alpha(&app, overlay), 0.0, "no fade while Open");
}

#[test]
fn test_clock_format() {
    assert_eq!(format_clock(1, 0.0), "Day 1 — 08:00");
    assert_eq!(format_clock(1, DAY_LENGTH), "Day 1 — 20:00");
    assert_eq!(format_clock(1, DAY_LENGTH / 2.0), "Day 1 — 14:00");
    assert_eq!(format_clock(3, 150.0), "Day 3 — 14:00");
}

#[test]
fn test_spawning_gated_when_closing() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Closing);
    // A timer that fires immediately if it were allowed to tick.
    app.insert_resource(PatronSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.add_systems(
        Update,
        patron_systems::patron_spawning_system.run_if(resource_equals::<DayPhase>(DayPhase::Open)),
    );
    app.update();
    assert_eq!(count_patrons(&mut app), 0, "no patrons spawn while Closing");
}
