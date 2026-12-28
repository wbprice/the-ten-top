//! Tests for the cooler entity (spec 042): bulk patty stock spawned
//! with the scene, worker pulls from in front of it, the carried
//! ingredient follows the worker, idle routing to the cooler front,
//! and the day-boundary stock reset.

mod harness;

use bevy::prelude::*;
use ten_top::common::nav::{NavGrid, Path};
use ten_top::common::{Dimensions, Movement, Position};
use ten_top::cooler::Cooler;
use ten_top::ingredient::IngredientKind;

/// Cooler geometry fixed by spec 042.
const COOLER_X: f32 = 384.0;
const COOLER_Y: f32 = 200.0;
const COOLER_SIZE: f32 = 64.0;

#[test]
fn test_cooler_blocks_nav() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    harness::step(&mut app);

    let grid = app.world().resource::<NavGrid>();
    let (coord, in_bounds) = NavGrid::world_to_grid((COOLER_X, COOLER_Y));
    assert!(in_bounds);
    assert!(
        grid.is_blocked(coord),
        "the cooler's center cell should be blocked"
    );
    let (front, _) = NavGrid::world_to_grid((COOLER_X, COOLER_Y - 64.0));
    assert!(
        !grid.is_blocked(front),
        "the cell in front of the cooler stays walkable"
    );

    // A route crossing the cooler's column must detour around it
    // instead of being cleared as unreachable.
    let walker = app
        .world_mut()
        .spawn((
            Position {
                x: COOLER_X,
                y: 100.0,
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: Some(Vec2::new(COOLER_X, 300.0)),
            },
        ))
        .id();
    harness::step(&mut app);
    let path = app
        .world()
        .get::<Path>(walker)
        .expect("the route should detour around the cooler, not be cleared");
    assert!(
        path.waypoints
            .iter()
            .any(|w| (w.x - COOLER_X).abs() > 1.0),
        "waypoints should bend around the cooler"
    );
}
#[test]
fn test_cooler_spawns_with_patty_stock() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut q = app.world_mut().query::<(&Cooler, &Position, &Dimensions)>();
    let (cooler, pos, dims) = q
        .iter(app.world())
        .next()
        .expect("the scene should spawn a cooler");
    assert_eq!((pos.x, pos.y), (COOLER_X, COOLER_Y));
    assert_eq!((dims.width, dims.height), (COOLER_SIZE, COOLER_SIZE));
    assert_eq!(cooler.stock, vec![(IngredientKind::Patty, 50)]);
}