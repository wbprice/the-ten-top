//! Deterministic tests for the 041-daily-transitions behavior: the
//! day-end ledger summary, daily paydays, and the
//! continue/announce flow, using the headless harness with
//! `ManualDuration(1/60s)` and direct state setup.

use std::time::Duration;

mod harness;

use bevy::prelude::*;
use ten_top::common::{Movement, Position, Role};
use ten_top::day::systems::{
    AnnounceTimer, announce_system, day_banner_system, day_clock_system, fade_overlay_system,
    summary_continue_system,
};
use ten_top::day::{
    ANNOUNCE_DURATION, ContinueRequest, DAY_LENGTH, DayBanner, DayClock, DayLedger, DayPhase,
    FadeOverlay, day_announce_text, day_summary_text,
};
use ten_top::game_state::Money;
use ten_top::wages::WageLedger;
use ten_top::worker::Worker;

fn set_clock(app: &mut App, day: u32, elapsed: f32) {
    app.insert_resource(DayClock { day, elapsed });
}

fn set_phase(app: &mut App, phase: DayPhase) {
    app.insert_resource(phase);
}

fn phase(app: &App) -> DayPhase {
    *app.world().get_resource::<DayPhase>().unwrap()
}

fn ledger(app: &App) -> DayLedger {
    *app.world().get_resource::<DayLedger>().unwrap()
}

fn money(app: &App) -> u32 {
    app.world().get_resource::<Money>().unwrap().0
}

fn overlay_alpha(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<bevy::ui::BackgroundColor>(entity)
        .unwrap()
        .0
        .alpha()
}

fn spawn_worker(app: &mut App, x: f32, y: f32, home: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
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

/// Spawns the banner (a centered flex container with a text child,
/// as in `setup_day_clock`) and returns both entities.
fn spawn_banner(app: &mut App, text: &str) -> (Entity, Entity) {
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
            Text::new(text.to_string()),
            TextFont {
                font_size: FontSize::Px(48.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        ))
        .id();
    app.world_mut().entity_mut(banner).add_child(banner_text);
    (banner, banner_text)
}

#[test]
fn test_day_summary_text_basic() {
    assert_eq!(
        day_summary_text(
            3,
            &DayLedger {
                income: 120,
                labor: 50
            }
        ),
        "Day 3\nIncome:  $120\nLabor:   -$50\nNet:     $70\n\nPress any key to continue"
    );
}

#[test]
fn test_day_summary_text_negative_net() {
    assert_eq!(
        day_summary_text(
            1,
            &DayLedger {
                income: 10,
                labor: 25
            }
        ),
        "Day 1\nIncome:  $10\nLabor:   -$25\nNet:     -$15\n\nPress any key to continue"
    );
}

#[test]
fn test_day_summary_text_zero_expenses() {
    assert_eq!(
        day_summary_text(
            2,
            &DayLedger {
                income: 0,
                labor: 0
            }
        ),
        "Day 2\nIncome:  $0\nLabor:   $0\nNet:     $0\n\nPress any key to continue"
    );
}

#[test]
fn test_day_announce_text() {
    assert_eq!(
        day_announce_text(5, 100),
        "Day 5",
        "rent beyond the current month shows no countdown"
    );
    assert_eq!(day_announce_text(5, 30), "Day 5 — Rent due in 25 days");
    assert_eq!(day_announce_text(29, 30), "Day 29 — Rent due in 1 day");
}

#[test]
fn test_advance_enters_summary() {
    // Day end: everyone is home, so the day advances, rent (none due)
    // and wages (payday) run, and the screen holds black in `Summary`
    // with the ended day's ledger final.
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, DAY_LENGTH);
    set_phase(&mut app, DayPhase::Closing);
    // Income accrued during the day; wages pay out on the advance.
    app.insert_resource(DayLedger {
        income: 30,
        labor: 0,
    });
    app.insert_resource(Money(100));
    app.insert_resource(WageLedger {
        next_payday: 1,
        wage: 25,
    });
    // Worker home, not busy, no target.
    spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    // Screen already black, as after the fade-in.
    let overlay = spawn_overlay(&mut app);
    app.world_mut()
        .entity_mut(overlay)
        .get_mut::<bevy::ui::BackgroundColor>()
        .unwrap()
        .0 = Color::srgba(0.0, 0.0, 0.0, 1.0);

    app.add_systems(
        Update,
        (day_clock_system, announce_system, fade_overlay_system).chain(),
    );
    app.update();

    assert_eq!(
        app.world().get_resource::<DayClock>().unwrap().day,
        2,
        "day advanced"
    );
    assert_eq!(phase(&app), DayPhase::Summary, "summary waits for continue");
    assert_eq!(ledger(&app).income, 30, "day income kept");
    assert_eq!(ledger(&app).labor, 25, "payday wage recorded as labor");
    assert_eq!(ledger(&app).net(), 5);
    assert_eq!(money(&app), 75, "wage paid");
    assert_eq!(overlay_alpha(&app, overlay), 1.0, "screen stays black");
}

#[test]
fn test_banner_hidden_while_closing() {
    // `Closing`: the screen fades to black first and the banner
    // stays hidden — the day is displayed only once the screen is
    // black and the day has advanced (spec 041 §8).
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Closing);
    let (banner, banner_text) = spawn_banner(&mut app, "stale");

    app.add_systems(Update, day_banner_system);
    app.update();

    assert_eq!(
        app.world().get::<Visibility>(banner).unwrap(),
        &Visibility::Hidden,
        "banner hidden while the screen fades to black"
    );
    assert_eq!(
        app.world().get::<Text>(banner_text).unwrap().0,
        "stale",
        "no banner text is written during Closing"
    );
}

#[test]
fn test_continue_advances_to_announce() {
    // A continue request fires only during `Summary`: it is consumed,
    // a fresh `AnnounceTimer` is inserted, and the phase becomes
    // `Announce`. A request set while `Open` cannot reach the hold.
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_clock(&mut app, 1, 0.0);
    app.world_mut().remove_resource::<AnnounceTimer>();
    app.insert_resource(ContinueRequest(true));
    app.add_systems(Update, summary_continue_system);

    set_phase(&mut app, DayPhase::Open);
    app.update();
    assert_eq!(phase(&app), DayPhase::Open, "no hold while Open");
    assert!(
        app.world().get_resource::<ContinueRequest>().unwrap().0,
        "request waits for Summary"
    );

    set_phase(&mut app, DayPhase::Summary);
    app.update();
    assert_eq!(phase(&app), DayPhase::Announce);
    assert!(
        !app.world().get_resource::<ContinueRequest>().unwrap().0,
        "request consumed"
    );
    let timer = app.world().get_resource::<AnnounceTimer>().unwrap();
    assert!(
        timer.0.remaining() > Duration::from_secs_f32(ANNOUNCE_DURATION - 0.1),
        "fresh announce hold inserted"
    );
}

#[test]
fn test_ledger_resets_when_day_opens() {
    // The announce hold ends: the day opens with a clean ledger.
    let mut app = harness::build_app();
    harness::enter_level_one(&mut app);
    set_phase(&mut app, DayPhase::Announce);
    app.insert_resource(DayLedger {
        income: 30,
        labor: 25,
    });
    // A timer finished on the first tick ends the hold.
    app.insert_resource(AnnounceTimer(Timer::from_seconds(0.0, TimerMode::Once)));

    app.add_systems(Update, announce_system);
    app.update();

    assert_eq!(phase(&app), DayPhase::Open, "hold ended, day open");
    assert_eq!(ledger(&app).income, 0, "income reset");
    assert_eq!(ledger(&app).labor, 0, "labor reset");
}
