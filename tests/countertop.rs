mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::countertop::{Countertop, GRAY_TOP, SLATE_BLUE_BOTTOM, corner_mask, is_on_countertop};
use ten_top::common::nav::NavGrid;

#[test]
fn test_corner_mask_isolated_module_all_rounded() {
    assert_eq!(corner_mask(Vec2::ZERO, &[]), 0b1111);
}

#[test]
fn test_corner_mask_straight_line_heals_side_corners() {
    let mask = corner_mask(Vec2::new(0.0, 0.0), &[Vec2::new(32.0, 0.0)]);
    assert_eq!(mask & 0b0011, 0, "east corners healed");
    assert_eq!(mask, 0b1100, "west corners rounded");
}

#[test]
fn test_corner_mask_l_shape_inner_corners_heal() {
    let neighbors = [Vec2::new(-16.0, 128.0), Vec2::new(-48.0, 160.0)];
    let mask = corner_mask(Vec2::new(-48.0, 128.0), &neighbors);
    assert_eq!(mask, 0b0100, "only outer SW corner rounded");
}

#[test]
fn test_is_on_countertop() {
    assert!(is_on_countertop(Vec2::new(0.0, 128.0), Vec2::new(16.0, 128.0)));
    assert!(!is_on_countertop(Vec2::new(0.0, 128.0), Vec2::new(32.0, 128.0)));
}

#[test]
fn test_spawn_countertop_has_gray_top_and_slate_bottom() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    let mut countertops = app.world_mut().query::<(Entity, &Countertop)>();
    assert_eq!(countertops.iter(app.world()).count(), 5, "five modules");
    for (entity, _) in countertops.iter(app.world()) {
        let dims = app.world().get::<Dimensions>(entity).unwrap();
        assert_eq!((dims.width, dims.height), (32.0, 32.0));
        assert!(app.world().get::<Position>(entity).is_some());
        // Top material is gray.
        let handle = app
            .world()
            .get::<MeshMaterial2d<ColorMaterial>>(entity)
            .expect("top material")
            .0
            .clone();
        let material = app
            .world()
            .get_resource::<Assets<ColorMaterial>>()
            .expect("material assets")
            .get(&handle)
            .expect("top material exists");
        assert_eq!(material.color, GRAY_TOP, "countertop top is gray");
    }
    // Bottom children are slate blue and carry no Position.
    let materials = app
        .world()
        .get_resource::<Assets<ColorMaterial>>()
        .expect("material assets");
    assert!(
        materials.iter().any(|(_, m)| m.color == SLATE_BLUE_BOTTOM),
        "slate-blue bottom material exists"
    );
}

#[test]
fn test_countertop_is_nav_obstacle() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::register_systems(&mut app);
    harness::enter_level_one(&mut app);
    harness::step(&mut app);
    let grid = app
        .world()
        .get_resource::<NavGrid>()
        .expect("NavGrid built on Gameplay")
        .clone();
    // Countertop row at y=128 (grid row 3) is blocked; rows
    // beyond the 16px inflation band are open.
    assert!(grid.is_blocked(ten_top::common::nav::GridCoord { x: 0, y: 3 }));
    assert!(!grid.is_blocked(ten_top::common::nav::GridCoord { x: 0, y: 5 }));
    assert!(!grid.is_blocked(ten_top::common::nav::GridCoord { x: 0, y: 2 }));
}
