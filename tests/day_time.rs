//! Deterministic tests for the 035-day-time behavior, using the headless
//! harness with `ManualDuration(1/60s)` and direct state setup.

use std::time::Duration;

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::day::systems::{
    announce_system, day_banner_system, day_clock_system, day_close_patrons_system,
    day_close_workers_system, fade_overlay_system, reset_scene_system, summary_continue_system,
};
use ten_top::day::{
    ANNOUNCE_DURATION, ContinueRequest, DAY_LENGTH, DayBanner, DayClock, DayLedger, DayPhase,
    FADE_DURATION, FadeOverlay, day_summary_text, format_clock,
};
use ten_top::food::{Food, FoodSpawnerTimer};
use ten_top::game_state::{MessSpawnChance, PatronSpawnerTimer};
use ten_top::ingredient::{Ingredient, IngredientKind, IngredientSpawnerTimer};
use ten_top::mess::Mess;
use ten_top::patron::{
    Craving, MealChoice, MealChoiceKind, Patron, PatronState, systems as patron_systems,
};
use ten_top::register::{Register, RegisterQueue, WaitingQueue};
use ten_top::table::{Seated, Table};
use ten_top::trash_can::TrashLevel;
use ten_top::worker::{Delivery, Worker, systems as worker_systems};

fn set_clock(app: &mut App, day: u32, elapsed: f32) {
    app.insert_resource(DayClock { day, elapsed });
}

fn set_phase(app: &mut App, phase: DayPhase) {
    app.insert_resource(phase);
}

/// Requests continue and steps until the day opens: `Summary` ->
/// continue -> `Announce` (the `ANNOUNCE_DURATION` hold, run by
/// `announce_system`, which must already be in the caller's chain)
/// -> `Open`.
fn open_next_day(app: &mut App) {
    app.insert_resource(ContinueRequest(true));
    app.add_systems(Update, summary_continue_system);
    for _ in 0..(ANNOUNCE_DURATION * 60.0) as usize + 2 {
        if phase(app) == DayPhase::Open {
            break;
        }
        harness::step(app);
    }
    assert_eq!(phase(app), DayPhase::Open, "the day opens");
}

fn clock(app: &App) -> DayClock {
    *app.world().get_resource::<DayClock>().unwrap()
}

fn phase(app: &App) -> DayPhase {
    *app.world().get_resource::<DayPhase>().unwrap()
}

/// Isolates wages for day-flow tests: no payday fires on the
/// advance, so money and labor stay put.
fn isolate_wages(app: &mut App) {
    app.insert_resource(ten_top::wages::WageLedger {
        next_payday: u32::MAX,
        wage: 25,
    });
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
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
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
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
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
    set_phase(&mut app, DayPhase::Open);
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
    isolate_wages(&mut app);
    // Worker already home, not busy, no target.
    spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0), false);

    app.add_systems(Update, (day_clock_system, announce_system).chain());
    app.update();

    // The day advances behind the black screen into Summary; the
    // player continues, then the day opens after the 3s announce
    // hold.
    let c = clock(&app);
    assert_eq!(c.day, 2, "day advanced");
    assert_eq!(c.elapsed, 0.0, "clock reset");
    assert_eq!(phase(&app), DayPhase::Summary);
    assert_eq!(app.world().get_resource::<TrashLevel>().unwrap().0, 0);
    open_next_day(&mut app);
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
fn test_next_day_resets_scene() {
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);
    app.insert_resource(TrashLevel(90));
    isolate_wages(&mut app);
    app.insert_resource(PatronSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.insert_resource(FoodSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    app.insert_resource(IngredientSpawnerTimer(Timer::from_seconds(
        0.0,
        TimerMode::Repeating,
    )));
    // Worker already home, not busy, no target.
    spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0), false);
    // Seed transient state: food, ingredient, mess, a queue.
    let patron = spawn_patron(&mut app, 0.0, -100.0, PatronState::Leaving);
    app.world_mut().spawn((
        Food {
            craving: Craving::Taco,
        },
        Position { x: 0.0, y: 200.0 },
    ));
    app.world_mut().spawn((
        Ingredient {
            kind: IngredientKind::Tomato,
        },
        Position { x: 128.0, y: 200.0 },
    ));
    app.world_mut()
        .spawn((Mess::default(), Position { x: 0.0, y: -140.0 }));
    app.world_mut().spawn((
        Register {
            cravings: vec![Craving::Taco],
        },
        RegisterQueue {
            queue: vec![patron],
            spacing: 24.0,
        },
        WaitingQueue {
            queue: vec![patron],
            spacing: 24.0,
        },
    ));
    app.insert_resource(ten_top::game_state::Money(500));
    // Patron has left: despawn before the transition (as
    // name_cleanup_system would), leaving no patrons.
    app.world_mut().despawn(patron);

    app.add_systems(
        Update,
        (day_clock_system, announce_system, reset_scene_system).chain(),
    );
    app.update();

    let c = clock(&app);
    assert_eq!(c.day, 2, "day advanced");
    assert_eq!(c.elapsed, 0.0, "clock reset");
    // The reset runs behind the black screen, during Summary.
    assert_eq!(phase(&app), DayPhase::Summary);
    assert_eq!(app.world().get_resource::<TrashLevel>().unwrap().0, 0);
    assert_eq!(
        app.world()
            .get_resource::<ten_top::game_state::Money>()
            .unwrap()
            .0,
        500
    );

    let mut fq = app.world_mut().query::<&Food>();
    assert_eq!(fq.iter(&app.world()).count(), 0, "food despawned");
    let mut iq = app.world_mut().query::<&Ingredient>();
    assert_eq!(iq.iter(&app.world()).count(), 0, "ingredients despawned");
    let mut mq = app.world_mut().query::<&Mess>();
    assert_eq!(mq.iter(&app.world()).count(), 0, "messes despawned");
    let mut rq = app.world_mut().query::<&RegisterQueue>();
    let queues: Vec<_> = rq.iter(&app.world()).collect();
    assert_eq!(queues.len(), 1, "register kept");
    assert!(queues[0].queue.is_empty(), "order queue cleared");
    let mut wq = app.world_mut().query::<&WaitingQueue>();
    let waiting: Vec<_> = wq.iter(&app.world()).collect();
    assert!(waiting[0].queue.is_empty(), "waiting queue cleared");

    // Timers reset to their default durations.
    assert_eq!(
        app.world()
            .get_resource::<PatronSpawnerTimer>()
            .unwrap()
            .0
            .duration(),
        Duration::from_secs_f32(2.0),
        "patron spawner timer reset"
    );
    assert_eq!(
        app.world()
            .get_resource::<FoodSpawnerTimer>()
            .unwrap()
            .0
            .duration(),
        Duration::from_secs_f32(6.0),
        "food spawner timer reset"
    );
    assert_eq!(
        app.world()
            .get_resource::<IngredientSpawnerTimer>()
            .unwrap()
            .0
            .duration(),
        Duration::from_secs_f32(6.0),
        "ingredient spawner timer reset"
    );
}

#[test]
fn test_clock_format() {
    assert_eq!(format_clock(1, 0.0), "Day 1 — 08:00");
    assert_eq!(format_clock(1, DAY_LENGTH), "Day 1 — 20:00");
    assert_eq!(format_clock(1, DAY_LENGTH / 2.0), "Day 1 — 14:00");
    assert_eq!(format_clock(3, 150.0), "Day 3 — 14:00");
}

#[test]
fn test_closing_advances_when_patron_leaves_and_worker_home() {
    // Full Closing sequence: patron heads offscreen (patron_leaving),
    // worker is sent home (day_close_workers), then both arrive and
    // the day must advance. Repro for "faded out but didn't start
    // the next day".
    let mut app = harness::build_app();
    app.insert_resource(MessSpawnChance(0.0));
    harness::enter_level_one(&mut app);
    isolate_wages(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);

    let patron = spawn_patron(&mut app, 0.0, -100.0, PatronState::Leaving);
    // Movement already points offscreen, as day_close_patrons sets.
    // Target past the 672 despawn threshold so the patron walks out.
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Movement>()
        .unwrap()
        .target = Some(Vec2::new(840.0, -100.0));
    // A mess the idle worker would claim if cleaning ran during Closing.
    app.world_mut()
        .spawn((Mess::default(), Position { x: 0.0, y: -140.0 }));
    // Worker idle at close: is_busy=false, no task — as in the game.
    let worker = spawn_worker(&mut app, -50.0, 100.0, Vec2::new(-100.0, 100.0), false);
    app.world_mut()
        .entity_mut(worker)
        .get_mut::<Movement>()
        .unwrap()
        .target = Some(Vec2::new(-100.0, 100.0));

    // Movement follows `Path` waypoints; compute_path needs the
    // NavGrid built from the scene first, as in main.rs. Without
    // them the patron and worker never move and the day never
    // advances.
    app.add_systems(
        Update,
        (
            ten_top::common::nav::build_nav_grid,
            ten_top::common::nav::compute_path,
            patron_systems::patron_movement_system,
            patron_systems::patron_leaving_system,
            patron_systems::name_cleanup_system,
            worker_systems::worker_movement_system,
            worker_systems::worker_delivery_system,
            worker_systems::worker_cleaning_system
                .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
            worker_systems::worker_take_out_system
                .run_if(resource_equals::<DayPhase>(DayPhase::Open)),
            day_close_patrons_system,
            day_close_workers_system,
            day_clock_system,
            announce_system,
            reset_scene_system,
        )
            .chain(),
    );

    // Patron: 840px at 100px/s ≈ 9s; worker: 50px at 100px/s.
    let mut advanced = false;
    for _ in 0..600 {
        harness::step(&mut app);
        if clock(&app).day == 2 {
            advanced = true;
            break;
        }
    }
    assert!(advanced, "day advanced to 2 after patrons/workers left");
    // The day opens only after continue and the announce hold.
    assert_eq!(phase(&app), DayPhase::Summary);
    open_next_day(&mut app);
}

#[test]
fn test_day_banner_shows_summary_then_announce_and_hides_after_fade() {
    // Sequence: day advances -> Summary shows the ended day's
    // ledger -> continue -> Announce shows "Day 2" with the rent
    // countdown -> the 3s hold elapses, the fade lifts, and the
    // banner hides.
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);
    // Rent due on day 31 (the harness default ledger).
    app.insert_resource(ten_top::rent::RentLedger {
        next_rent_due: 31,
        rent: 200,
        month: 1,
    });
    // No payday on the advance: the summary shows zero labor.
    isolate_wages(&mut app);

    // Overlay at full black (as after the fade-in), banner hidden.
    // The banner must appear once the screen is black and the day
    // has advanced, so assert visibility right after the advance.
    let overlay = spawn_overlay(&mut app);
    app.world_mut()
        .entity_mut(overlay)
        .get_mut::<bevy::ui::BackgroundColor>()
        .unwrap()
        .0 = Color::srgba(0.0, 0.0, 0.0, 1.0);
    // Worker home so the transition fires on the first step.
    spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0), false);

    // The banner is a centered flex container whose text is a
    // child, as in `setup_day_clock`; `day_banner_system` updates
    // the child text.
    let banner = app
        .world_mut()
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
            Visibility::Hidden,
            DayBanner,
        ))
        .id();
    let banner_text = app
        .world_mut()
        .spawn((
            Text::new("Day 1"),
            TextFont {
                font_size: FontSize::Px(48.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        ))
        .id();
    app.world_mut().entity_mut(banner).add_child(banner_text);

    app.add_systems(
        Update,
        (
            day_clock_system,
            summary_continue_system,
            announce_system,
            reset_scene_system,
            fade_overlay_system,
            day_banner_system,
        )
            .chain(),
    );

    // First step: the day advances (worker already home) and the
    // banner shows the ended day's summary on the black screen.
    harness::step(&mut app);
    assert_eq!(clock(&app).day, 2, "day advanced");
    assert_eq!(phase(&app), DayPhase::Summary, "summary waits for continue");
    assert_eq!(
        app.world().get::<Visibility>(banner).unwrap(),
        &Visibility::Visible,
        "banner appears once the screen is black"
    );
    assert_eq!(
        app.world().get::<Text>(banner_text).unwrap().0,
        day_summary_text(
            1,
            &DayLedger {
                income: 0,
                labor: 0
            }
        ),
        "banner shows the ended day's ledger"
    );

    // Continue: the summary is replaced by the next day's
    // announcement.
    app.insert_resource(ContinueRequest(true));
    harness::step(&mut app);
    assert_eq!(phase(&app), DayPhase::Announce);
    assert_eq!(
        app.world().get::<Text>(banner_text).unwrap().0,
        "Day 2 — Rent due in 29 days",
        "banner shows the new day and rent countdown"
    );
    assert_eq!(
        app.world().get::<Visibility>(banner).unwrap(),
        &Visibility::Visible,
        "banner visible behind the black screen"
    );

    // Hold: 180 frames at 1/60s = ANNOUNCE_DURATION (3s). The
    // overlay stays black while the hold runs.
    for _ in 0..180 {
        harness::step(&mut app);
    }
    assert_eq!(phase(&app), DayPhase::Open, "hold elapsed, day open");
    // The fade lifts on the same frame the hold ends (the fade
    // system runs after `announce_system` in the chain), so
    // alpha is already slightly below 1.0.
    assert!(overlay_alpha(&app, overlay) > 0.9, "fade just lifting");
    // The banner text fades with the black screen: its alpha
    // tracks the overlay's.
    assert!(
        app.world().get::<TextColor>(banner_text).unwrap().0.alpha() > 0.9,
        "banner text still opaque"
    );

    // Fade-in: 120 frames at 1/60s = FADE_DURATION (2s).
    for _ in 0..120 {
        harness::step(&mut app);
    }
    assert_eq!(overlay_alpha(&app, overlay), 0.0, "fade-in complete");
    assert_eq!(
        app.world().get::<Visibility>(banner).unwrap(),
        &Visibility::Hidden,
        "banner hides once the fade lifts"
    );
    assert_eq!(
        app.world().get::<TextColor>(banner_text).unwrap().0.alpha(),
        0.0,
        "banner text fully faded with the black screen"
    );
}

#[test]
fn test_banner_hidden_while_fading_to_black() {
    // While `Closing` (patrons still present, day not yet
    // advanced), the screen fades to black with the banner hidden:
    // the day is displayed only once the screen is black and the
    // day has advanced (spec 041).
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);
    spawn_patron(&mut app, 0.0, -100.0, PatronState::Queuing);

    let overlay = spawn_overlay(&mut app);
    // Spawned visible: `day_banner_system` must hide it during
    // `Closing`, even though the fade is still in progress.
    let banner = app
        .world_mut()
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..Default::default()
            },
            Visibility::Visible,
            DayBanner,
        ))
        .id();
    let banner_text = app
        .world_mut()
        .spawn((
            Text::new("Day 1"),
            TextFont {
                font_size: FontSize::Px(48.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        ))
        .id();
    app.world_mut().entity_mut(banner).add_child(banner_text);
    app.add_systems(
        Update,
        (day_clock_system, fade_overlay_system, day_banner_system).chain(),
    );

    harness::step(&mut app);
    assert_eq!(clock(&app).day, 1, "day not yet advanced");
    assert_eq!(phase(&app), DayPhase::Closing, "still fading");
    assert_eq!(
        app.world().get::<Visibility>(banner).unwrap(),
        &Visibility::Hidden,
        "banner stays hidden while fading to black"
    );
    assert!(overlay_alpha(&app, overlay) > 0.0, "fade is in progress");
}

#[test]
fn test_first_day_opens_behind_black_screen() {
    // Startup: the harness starts in Announce with the overlay
    // at 1.0, so Day 1 opens behind the black screen with the
    // rent countdown, and only after the 3s hold.
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::register_systems(&mut app);
    harness::enter_level_one(&mut app);

    assert_eq!(phase(&app), DayPhase::Announce, "Day 1 starts in Announce");
    // 180 frames at 1/60s = ANNOUNCE_DURATION (3s).
    for _ in 0..180 {
        harness::step(&mut app);
    }
    assert_eq!(phase(&app), DayPhase::Open, "day opens after the hold");
    // Fade-in: 120 frames at 1/60s = FADE_DURATION (2s).
    for _ in 0..120 {
        harness::step(&mut app);
    }
    let mut q = app.world_mut().query::<(&Visibility, &DayBanner)>();
    let banner = q.iter(&app.world()).next().unwrap();
    assert_eq!(
        banner.0,
        Visibility::Hidden,
        "banner hidden once fade lifts"
    );
}

#[test]
fn test_day_announce_banner_rent_text() {
    use ten_top::day::day_announce_text;
    assert_eq!(day_announce_text(1, 31), "Day 1 — Rent due in 30 days");
    assert_eq!(day_announce_text(30, 31), "Day 30 — Rent due in 1 day");
    assert_eq!(day_announce_text(31, 31), "Day 31 — Rent due in 0 days");
    assert_eq!(
        day_announce_text(32, 31),
        "Day 32",
        "past-due rent shows no countdown"
    );
    assert_eq!(
        day_announce_text(2, 62),
        "Day 2",
        "rent beyond the current month shows no countdown"
    );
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
