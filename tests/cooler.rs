//! Tests for the cooler entity (spec 042): bulk patty stock spawned
//! with the scene, worker pulls from in front of it, the carried
//! ingredient follows the worker, idle routing to the cooler front,
//! and the day-boundary stock reset.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::cooler::Cooler;
use ten_top::ingredient::IngredientKind;

/// Cooler geometry fixed by spec 042.
const COOLER_X: f32 = 384.0;
const COOLER_Y: f32 = 200.0;
const COOLER_SIZE: f32 = 64.0;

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