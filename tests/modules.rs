mod harness;

use bevy::prelude::*;
use ten_top::common::Dimensions;
use ten_top::patron::Patron;
use ten_top::worker::Worker;

fn is_module(value: f32) -> bool {
    (value / 32.0).fract().abs() < f32::EPSILON && value > 0.0
}

#[test]
fn test_initial_scene_dimensions_are_32x32_modules() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut q = app.world_mut().query::<&Dimensions>();
    let count = q.iter(app.world()).count();
    assert!(count > 0, "initial scene should spawn entities with Dimensions");
    for dims in q.iter(app.world()) {
        assert!(
            is_module(dims.width) && is_module(dims.height),
            "Dimensions {}x{} must be whole multiples of 32x32 modules",
            dims.width,
            dims.height
        );
    }
}

#[test]
fn test_patrons_and_workers_are_two_modules_tall_one_wide() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut wq = app.world_mut().query::<(&Worker, &Dimensions)>();
    let workers = wq.iter(app.world()).count();
    assert!(workers > 0, "initial scene should spawn workers");
    for (_, dims) in wq.iter(app.world()) {
        assert_eq!(
            (dims.width, dims.height),
            (32.0, 64.0),
            "workers must be one module wide, two modules tall"
        );
    }

    let mut pq = app.world_mut().query::<(&Patron, &Dimensions)>();
    let patrons = pq.iter(app.world()).count();
    assert!(patrons > 0, "initial scene should spawn patrons");
    for (_, dims) in pq.iter(app.world()) {
        assert_eq!(
            (dims.width, dims.height),
            (32.0, 64.0),
            "patrons must be one module wide, two modules tall"
        );
    }
}
