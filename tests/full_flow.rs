//! End-to-end hamburger flow: patrons queue for hamburgers, workers
//! claim tasks from the shared queue, pull/process/place ingredients,
//! and deliver. Exercises the real `register_systems` chain, unlike
//! the stage-isolated unit tests.

mod harness;

use bevy::prelude::*;
use ten_top::day::DayPhase;
use ten_top::food::Food;
use ten_top::patron::{Patron, PatronState};

#[test]
fn test_full_hamburger_flow_end_to_end() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    app.insert_resource(DayPhase::Open);

    let mut saw_food = false;
    let mut saw_dining = false;
    for _ in 0..3600 {
        harness::step(&mut app);
        let mut fq = app.world_mut().query::<&Food>();
        if fq.iter(app.world()).count() > 0 {
            saw_food = true;
        }
        let mut pq = app.world_mut().query::<&Patron>();
        if pq.iter(app.world()).any(|p| p.state == PatronState::Dining) {
            saw_dining = true;
            break;
        }
    }
    assert!(saw_food, "no hamburger Food was ever spawned at the plate");
    assert!(saw_dining, "no patron ever reached Dining");
}

#[test]
fn test_two_hamburgers_made() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    app.insert_resource(DayPhase::Open);

    let mut dining_count = 0usize;
    let mut seen_dining: Vec<Entity> = Vec::new();
    for _ in 0..7200 {
        harness::step(&mut app);
        let mut pq = app.world_mut().query::<(Entity, &Patron)>();
        for (entity, patron) in pq.iter(app.world()) {
            if patron.state == PatronState::Dining && !seen_dining.contains(&entity) {
                seen_dining.push(entity);
                dining_count += 1;
            }
        }
        if dining_count >= 2 {
            break;
        }
    }
    assert!(
        dining_count >= 2,
        "expected at least 2 hamburgers delivered, got {} dining patrons",
        dining_count
    );
}
