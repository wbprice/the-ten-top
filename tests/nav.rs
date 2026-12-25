//! Tests for the 038-astar-navigation grid (Task 1): `NavGrid` blocks
//! obstacle rects inflated by 16px, built from explicit obstacle lists.
//!
//! Cell centers: x = 32*coord.x + 16, y = 32*coord.y + 8 (40 columns
//! x in -20..19, 22 rows y in -11..10).

use ten_top::common::nav::{GridCoord, NavGrid, Rect, find_path};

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

fn wall_grid() -> NavGrid {
    // A vertical wall (x in [-16, 16]) covering every row except the
    // single gap cell (0, 0) with center (16, 8): the south rect's
    // inflated top is -19, blocking (0, -1) at cy=-24 but not (0, 0);
    // the north rect's inflated bottom is 19, blocking (0, 1) at cy=40
    // but not (0, 0).
    NavGrid::from_obstacles(&[
        Rect {
            center: (0.0, -200.0),
            half_extents: (16.0, 165.0),
        },
        Rect {
            center: (0.0, 200.0),
            half_extents: (16.0, 165.0),
        },
    ])
}

#[test]
fn test_astar_avoids_obstacle() {
    let grid = wall_grid();
    // Wall blocks the direct row y=0; the only gap is at (0, 0) cell.
    assert!(grid.is_blocked(GridCoord { x: 0, y: -1 }), "wall south of gap");
    assert!(grid.is_blocked(GridCoord { x: 0, y: 1 }), "wall north of gap");
    assert!(!grid.is_blocked(GridCoord { x: 0, y: 0 }), "gap cell");

    let path = find_path(&grid, (-300.0, 0.0), (300.0, 0.0)).expect("path through gap");
    // The path must detour: some waypoint has y != 0.
    assert!(
        path.iter().any(|w| w.1 != 0.0),
        "path detours around the wall"
    );
    // Final waypoint is the exact target.
    assert_eq!(*path.last().unwrap(), (300.0, 0.0), "goal is exact target");
    // Every waypoint is a walkable cell center (or the goal).
    for w in &path[..path.len() - 1] {
        let (coord, in_bounds) = NavGrid::world_to_grid(*w);
        assert!(in_bounds, "waypoint {} in bounds", w.0);
        assert!(!grid.is_blocked(coord), "waypoint {:?} walkable", w);
    }
}

#[test]
fn test_astar_no_path_when_goal_blocked() {
    let grid = NavGrid::from_obstacles(&[Rect {
        center: (0.0, 0.0),
        half_extents: (48.0, 32.0),
    }]);
    assert!(grid.is_blocked(GridCoord { x: 0, y: 0 }), "goal cell blocked");
    assert!(find_path(&grid, (-300.0, 0.0), (0.0, 0.0)).is_none());
}

#[test]
fn test_astar_no_path_when_enclosed() {
    // Goal ringed by blocked cells on all four sides.
    let grid = NavGrid::from_obstacles(&[
        Rect {
            center: (16.0, 40.0),
            half_extents: (16.0, 16.0),
        },
        Rect {
            center: (16.0, -24.0),
            half_extents: (16.0, 16.0),
        },
        Rect {
            center: (48.0, 8.0),
            half_extents: (16.0, 16.0),
        },
        Rect {
            center: (-16.0, 8.0),
            half_extents: (16.0, 16.0),
        },
    ]);
    assert!(find_path(&grid, (-300.0, 0.0), (16.0, 8.0)).is_none());
}

#[test]
fn test_astar_straight_line_no_obstacles() {
    let grid = NavGrid::from_obstacles(&[]);
    let path = find_path(&grid, (0.0, 0.0), (160.0, 0.0)).expect("open path");
    assert!(!path.is_empty());
    assert_eq!(*path.last().unwrap(), (160.0, 0.0));
    // Straight east: every cell waypoint has y == 8 (the y=0 row's
    // center); the final waypoint is the exact goal.
    assert!(
        path[..path.len() - 1].iter().all(|w| w.1 == 8.0),
        "waypoints on the start row"
    );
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
