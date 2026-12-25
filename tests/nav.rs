//! Tests for the 038-astar-navigation grid (Task 1): `NavGrid` blocks
//! obstacle rects inflated by 16px, built from explicit obstacle lists.
//!
//! Cell centers: x = 32*coord.x + 16, y = 32*coord.y + 8 (40 columns
//! x in -20..19, 22 rows y in -11..10).

use ten_top::common::nav::{GridCoord, NavGrid, Rect};

#[test]
fn test_nav_grid_blocks_obstacle_rect() {
    // Table at (0, -140), 96x64 (as spawned in main.rs).
    let grid = NavGrid::from_obstacles(&[Rect {
        center: (0.0, -140.0),
        half_extents: (48.0, 32.0),
    }]);

    // Inflated half-extents: (64, 48). Cell centers inside are blocked.
    assert!(grid.is_blocked(GridCoord { x: 0, y: -4 }), "center of table");
    assert!(grid.is_blocked(GridCoord { x: 1, y: -4 }), "cx=48 within inflated 64");
    assert!(grid.is_blocked(GridCoord { x: -1, y: -4 }), "cx=-16 within inflated 64");
    assert!(grid.is_blocked(GridCoord { x: 0, y: -5 }), "cy=-152 within inflated 48");
    assert!(grid.is_blocked(GridCoord { x: 0, y: -6 }), "cy=-184 within inflated 48");
    assert!(grid.is_blocked(GridCoord { x: -2, y: -4 }), "cx=-48 within inflated 64");

    // Cells just outside the inflated rect are walkable.
    assert!(!grid.is_blocked(GridCoord { x: 2, y: -4 }), "cx=80 outside inflated 64");
    assert!(!grid.is_blocked(GridCoord { x: 0, y: -3 }), "cy=-88 outside inflated 48");
    assert!(!grid.is_blocked(GridCoord { x: 0, y: -7 }), "cy=-216 outside inflated 48");
    assert!(!grid.is_blocked(GridCoord { x: 0, y: -2 }), "cy=-56 outside inflated 48");
}

#[test]
fn test_nav_grid_bounds() {
    let grid = NavGrid::from_obstacles(&[]);
    // Corners of the 1280x720 window.
    assert!(!grid.is_blocked(GridCoord { x: -20, y: -11 }), "bottom-left corner");
    assert!(!grid.is_blocked(GridCoord { x: 19, y: 10 }), "top-right corner");
    // One cell past each edge is blocked.
    assert!(grid.is_blocked(GridCoord { x: -21, y: -11 }), "west of window");
    assert!(grid.is_blocked(GridCoord { x: 20, y: 10 }), "east of window");
    assert!(grid.is_blocked(GridCoord { x: 0, y: 11 }), "north of window");
    assert!(grid.is_blocked(GridCoord { x: 0, y: -12 }), "south of window");
}

#[test]
fn test_grid_world_conversion() {
    // Cell (0, 0) center is (16, 8).
    let (coord, in_bounds) = NavGrid::world_to_grid((16.0, 8.0));
    assert_eq!(coord, GridCoord { x: 0, y: 0 });
    assert!(in_bounds);
    assert_eq!(NavGrid::grid_to_world(GridCoord { x: 0, y: 0 }), (16.0, 8.0));

    // Cell centers step by 32 in each axis.
    assert_eq!(NavGrid::grid_to_world(GridCoord { x: 1, y: -1 }), (48.0, -24.0));
    let (coord, in_bounds) = NavGrid::world_to_grid((48.0, -24.0));
    assert_eq!(coord, GridCoord { x: 1, y: -1 });
    assert!(in_bounds);

    // Origin (0, 0) belongs to cell (0, 0) but is not its center.
    let (coord, in_bounds) = NavGrid::world_to_grid((0.0, 0.0));
    assert_eq!(coord, GridCoord { x: 0, y: 0 });
    assert!(in_bounds);

    // Outside the window: out of bounds.
    let (_, in_bounds) = NavGrid::world_to_grid((700.0, 0.0));
    assert!(!in_bounds);
    let (_, in_bounds) = NavGrid::world_to_grid((0.0, 400.0));
    assert!(!in_bounds);
}
