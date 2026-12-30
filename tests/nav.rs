//! Tests for the 038-astar-navigation grid (Tasks 1-2): `NavGrid`
//! blocks obstacle rects inflated by 16px, built from explicit
//! obstacle lists; `find_path` routes around them.
//!
//! Cell centers: x = 32*coord.x + 16, y = 32*coord.y + 8 (40 columns
//! x in -20..19, 22 rows y in -11..10).

mod harness;

use bevy::prelude::*;
use ten_top::common::nav::{
    GridCoord, Hatch, NavGrid, Path, Rect, build_nav_grid, compute_path, find_path,
    hatch_render_system,
};
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::patron::{Craving, Patron, PatronState, systems as patron_systems};
use ten_top::table::Table;
use ten_top::worker::{Worker, systems as worker_systems};
use ten_top::workstation::{WorkStation, WorkStationSide};

#[test]
fn test_nav_grid_blocks_obstacle_rect() {
    // Table at (0, -140), 96x64 (as spawned in main.rs).
    let grid = NavGrid::from_obstacles(&[Rect {
        center: (0.0, -140.0),
        half_extents: (48.0, 32.0),
    }]);

    // Inflated half-extents: (64, 48). Cell centers inside are blocked.
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -4 }),
        "center of table"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 1, y: -4 }),
        "cx=48 within inflated 64"
    );
    assert!(
        grid.is_blocked(GridCoord { x: -1, y: -4 }),
        "cx=-16 within inflated 64"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -5 }),
        "cy=-152 within inflated 48"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -6 }),
        "cy=-184 within inflated 48"
    );
    assert!(
        grid.is_blocked(GridCoord { x: -2, y: -4 }),
        "cx=-48 within inflated 64"
    );

    // Cells just outside the inflated rect are walkable.
    assert!(
        !grid.is_blocked(GridCoord { x: 2, y: -4 }),
        "cx=80 outside inflated 64"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -3 }),
        "cy=-88 outside inflated 48"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -7 }),
        "cy=-216 outside inflated 48"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -2 }),
        "cy=-56 outside inflated 48"
    );
}

#[test]
fn test_nav_grid_bounds() {
    let grid = NavGrid::from_obstacles(&[]);
    // Corners of the 1280x720 window.
    assert!(
        !grid.is_blocked(GridCoord { x: -20, y: -11 }),
        "bottom-left corner"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 19, y: 10 }),
        "top-right corner"
    );
    // One cell past each edge is blocked.
    assert!(
        grid.is_blocked(GridCoord { x: -21, y: -11 }),
        "west of window"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 20, y: 10 }),
        "east of window"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: 11 }),
        "north of window"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -12 }),
        "south of window"
    );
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
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -1 }),
        "wall south of gap"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: 1 }),
        "wall north of gap"
    );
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
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: 0 }),
        "goal cell blocked"
    );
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
    assert_eq!(
        NavGrid::grid_to_world(GridCoord { x: 0, y: 0 }),
        (16.0, 8.0)
    );

    // Cell centers step by 32 in each axis.
    assert_eq!(
        NavGrid::grid_to_world(GridCoord { x: 1, y: -1 }),
        (48.0, -24.0)
    );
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

// ------------------------------------------------------------------
// System-level tests (Tasks 3-8): real systems over the headless
// harness, ManualDuration(1/60s).
// ------------------------------------------------------------------

fn spawn_patron(app: &mut App, x: f32, y: f32, speed: f32) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::Idle,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Taco,
            },
            Movement {
                speed,
                direction: 0.0,
                target: None,
            },
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
        ))
        .id()
}

fn spawn_worker(app: &mut App, x: f32, y: f32, home: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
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
            Transform::from_xyz(x, y, 0.0),
            Visibility::default(),
        ))
        .id()
}

fn set_target(app: &mut App, entity: Entity, target: Vec2) {
    app.world_mut()
        .entity_mut(entity)
        .get_mut::<Movement>()
        .unwrap()
        .target = Some(target);
}

fn position(app: &App, entity: Entity) -> Vec2 {
    let pos = app.world().get::<Position>(entity).unwrap();
    Vec2::new(pos.x, pos.y)
}

#[test]
fn test_nav_grid_built_from_scene() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::register_systems(&mut app);
    harness::enter_level_one(&mut app);
    let grid = app
        .world()
        .get_resource::<NavGrid>()
        .expect("NavGrid built on Gameplay")
        .clone();
    // The 96x64 table at (0, -140) blocks its inflated rect.
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: -4 }),
        "table center blocked"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 1, y: -4 }),
        "inflated table edge blocked"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: -3, y: -4 }),
        "outside inflated table"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 3, y: -4 }),
        "6-seat table at (160, -120) blocks"
    );
    // The register at (0, 0) blocks its own cell.
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: 0 }),
        "register cell blocked"
    );
}

fn wall_rects() -> Vec<Rect> {
    // The five 32px wall segments spawned by main.rs / harness.
    // The west/east walls stop at the top of the sidewalk
    // (y = -232) and never extend onto the sidewalk band.
    vec![
        Rect {
            center: (0.0, 344.0),
            half_extents: (640.0, 16.0),
        },
        Rect {
            center: (-624.0, 64.0),
            half_extents: (16.0, 296.0),
        },
        Rect {
            center: (624.0, 64.0),
            half_extents: (16.0, 296.0),
        },
        Rect {
            center: (-348.0, -248.0),
            half_extents: (312.0, 16.0),
        },
        Rect {
            center: (348.0, -248.0),
            half_extents: (312.0, 16.0),
        },
    ]
}

#[test]
fn test_wall_blocks_perimeter_with_entrance_gap() {
    let grid = NavGrid::from_obstacles(&wall_rects());
    // The front entrance is the two gap cells (-1, -8) at (-16, -248)
    // and (0, -8) at (16, -248): the 32px gap in the wall, widened
    // to 64px by the 16px inflation on each segment.
    assert!(
        !grid.is_blocked(GridCoord { x: -1, y: -8 }),
        "entrance gap west cell"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -8 }),
        "entrance gap east cell"
    );
    // Every other cell of the south wall's row is blocked.
    assert!(
        grid.is_blocked(GridCoord { x: -2, y: -8 }),
        "south wall west"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 1, y: -8 }),
        "south wall east"
    );
    assert!(
        grid.is_blocked(GridCoord { x: -20, y: -8 }),
        "south wall west end"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 19, y: -8 }),
        "south wall east end"
    );
    // The wall's 32px thickness + 16px inflation blocks only the
    // wall's center row: the rows above and below are walkable.
    assert!(
        !grid.is_blocked(GridCoord { x: -1, y: -7 }),
        "row above wall"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: -1, y: -9 }),
        "row below wall"
    );
    assert!(!grid.is_blocked(GridCoord { x: 0, y: -7 }), "row above gap");
    assert!(!grid.is_blocked(GridCoord { x: 0, y: -9 }), "row below gap");
    // North, west and east walls block their center rows/columns.
    assert!(grid.is_blocked(GridCoord { x: 0, y: 10 }), "north wall");
    assert!(grid.is_blocked(GridCoord { x: -20, y: 0 }), "west wall");
    assert!(grid.is_blocked(GridCoord { x: 19, y: 0 }), "east wall");
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: 9 }),
        "row below north wall"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: -19, y: 0 }),
        "column east of west wall"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 18, y: 0 }),
        "column west of east wall"
    );
    // The interior is open away from the walls.
    assert!(!grid.is_blocked(GridCoord { x: 0, y: 0 }), "interior open");
    assert!(
        !grid.is_blocked(GridCoord { x: -10, y: -5 }),
        "interior open west"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 10, y: -5 }),
        "interior open east"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -10 }),
        "sidewalk open"
    );
    // West/east walls stop at the sidewalk: their columns are
    // walkable on the sidewalk rows (y = -10, -11), so patrons
    // can cross the full bottom band.
    assert!(
        !grid.is_blocked(GridCoord { x: -20, y: -10 }),
        "west wall off sidewalk"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: -20, y: -11 }),
        "west wall off sidewalk bottom"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 19, y: -10 }),
        "east wall off sidewalk"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 19, y: -11 }),
        "east wall off sidewalk bottom"
    );
}

#[test]
fn test_wall_routes_through_entrance_gap() {
    let grid = NavGrid::from_obstacles(&wall_rects());
    // From the sidewalk (0, -300) to the register's doorstep
    // (0, -56): the only route crosses the south wall through the
    // entrance gap cells (-16, -248) and (16, -248).
    let path = find_path(&grid, (0.0, -300.0), (0.0, -56.0)).expect("route through entrance");
    assert!(
        path.iter()
            .any(|w| *w == (16.0, -248.0) || *w == (-16.0, -248.0)),
        "path uses the entrance gap cell"
    );
    for w in &path[..path.len() - 1] {
        let (coord, in_bounds) = NavGrid::world_to_grid(*w);
        assert!(in_bounds, "waypoint {} in bounds", w.0);
        assert!(!grid.is_blocked(coord), "waypoint {:?} walkable", w);
    }
    assert_eq!(*path.last().unwrap(), (0.0, -56.0), "goal is exact target");
    // The reverse route exits through the same gap.
    let exit = find_path(&grid, (0.0, -56.0), (0.0, -300.0)).expect("exit route");
    assert!(
        exit.iter()
            .any(|w| *w == (16.0, -248.0) || *w == (-16.0, -248.0)),
        "exit uses the entrance gap cell"
    );
}

#[test]
fn test_wall_blocks_sideways_crossing() {
    let grid = NavGrid::from_obstacles(&wall_rects());
    // Traffic on the sidewalk stays on the sidewalk: a west-to-east
    // crossing along the sidewalk row is allowed and never enters
    // the interior (the south wall row y = -248 is blocked except
    // at the entrance, and the interior detour is longer).
    let crossing =
        find_path(&grid, (-300.0, -300.0), (300.0, -300.0)).expect("sidewalk crossing allowed");
    assert!(
        crossing
            .iter()
            .all(|w| w.1 <= -264.0 || *w == (16.0, -248.0) || *w == (-16.0, -248.0)),
        "crossing stays on the sidewalk or uses the entrance"
    );
    // A patron on the sidewalk cannot reach the interior without
    // entering through the gap: the route must pass an entrance
    // cell.
    let path = find_path(&grid, (-300.0, -300.0), (0.0, -56.0)).expect("sidewalk to interior");
    assert!(
        path.iter()
            .any(|w| *w == (16.0, -248.0) || *w == (-16.0, -248.0)),
        "sidewalk to interior via entrance only"
    );
    // The reverse (leaving the restaurant) exits through the gap.
    let exit = find_path(&grid, (0.0, -56.0), (300.0, -300.0)).expect("interior to sidewalk");
    assert!(
        exit.iter()
            .any(|w| *w == (16.0, -248.0) || *w == (-16.0, -248.0)),
        "interior to sidewalk via entrance only"
    );
}

#[test]
fn test_wall_in_scene_blocks_traffic() {
    // The full scene (walls + obstacles) built by build_nav_grid
    // blocks the perimeter and leaves the entrance open.
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::register_systems(&mut app);
    harness::enter_level_one(&mut app);
    let grid = app
        .world()
        .get_resource::<NavGrid>()
        .expect("NavGrid built on Gameplay")
        .clone();
    assert!(
        !grid.is_blocked(GridCoord { x: -1, y: -8 }),
        "entrance gap open"
    );
    assert!(
        !grid.is_blocked(GridCoord { x: 0, y: -8 }),
        "entrance gap open"
    );
    assert!(
        grid.is_blocked(GridCoord { x: -2, y: -8 }),
        "south wall sealed"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 1, y: -8 }),
        "south wall sealed"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 0, y: 10 }),
        "north wall sealed"
    );
    assert!(
        grid.is_blocked(GridCoord { x: -20, y: 0 }),
        "west wall sealed"
    );
    assert!(
        grid.is_blocked(GridCoord { x: 19, y: 0 }),
        "east wall sealed"
    );
    // Count the wall entities spawned by the scene.
    let mut walls = app.world_mut().query::<&ten_top::scene::Wall>();
    assert_eq!(walls.iter(&app.world()).count(), 5, "five wall segments");
}

#[test]
fn test_patrons_walk_around_table() {
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[Rect {
        center: (0.0, -140.0),
        half_extents: (48.0, 32.0),
    }]));
    let patron = spawn_patron(&mut app, -300.0, -140.0, 100.0);
    set_target(&mut app, patron, Vec2::new(300.0, -140.0));
    app.add_systems(
        Update,
        (compute_path, patron_systems::patron_movement_system).chain(),
    );

    // 1/60s steps: 10s of walking covers the detour around the table.
    let mut saw_detour = false;
    for _ in 0..600 {
        harness::step(&mut app);
        if (position(&app, patron).y + 140.0).abs() > 1.0 {
            saw_detour = true;
        }
    }
    // 600 steps at 100px/s is 10s — enough for the detour; the
    // final waypoint pop clears the Path on the arrival step.
    assert!(saw_detour, "patron detours around the table");
    assert!(
        position(&app, patron).distance(Vec2::new(300.0, -140.0)) <= 1.0,
        "patron eventually reaches the target"
    );
    assert!(
        app.world().get::<Path>(patron).is_none(),
        "path cleared on arrival"
    );
}

#[test]
fn test_worker_movement_system_moves() {
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[]));
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    set_target(&mut app, worker, Vec2::new(100.0, 100.0));
    app.add_systems(
        Update,
        (compute_path, worker_systems::worker_movement_system).chain(),
    );

    for _ in 0..240 {
        harness::step(&mut app);
        if position(&app, worker).distance(Vec2::new(100.0, 100.0)) <= 1.0 {
            break;
        }
    }
    assert!(
        position(&app, worker).distance(Vec2::new(100.0, 100.0)) <= 1.0,
        "worker reaches the target"
    );
}

#[test]
fn test_path_recomputed_only_on_target_change() {
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[]));
    let patron = spawn_patron(&mut app, -300.0, 0.0, 100.0);
    set_target(&mut app, patron, Vec2::new(300.0, 0.0));
    app.add_systems(Update, compute_path);

    harness::step(&mut app);
    let path = app.world().get::<Path>(patron).expect("path computed");
    assert_eq!(path.target, Vec2::new(300.0, 0.0));
    assert!(!path.waypoints.is_empty());

    // Same target: no recompute (waypoints unchanged).
    harness::step(&mut app);
    let path = app.world().get::<Path>(patron).expect("path still present");
    assert_eq!(path.target, Vec2::new(300.0, 0.0));

    // New target: recompute from the current position.
    set_target(&mut app, patron, Vec2::new(0.0, 200.0));
    harness::step(&mut app);
    let path = app.world().get::<Path>(patron).expect("path recomputed");
    assert_eq!(path.target, Vec2::new(0.0, 200.0));
    assert!(!path.waypoints.is_empty());
    assert_eq!(
        *path.waypoints.last().unwrap(),
        Vec2::new(0.0, 200.0),
        "final waypoint is the exact new target"
    );
}

#[test]
fn test_unattracted_patron_crosses_screen() {
    // Spawned offscreen west with a target east, like
    // `patron_spawning_system` / `spawn_initial_scene`: compute_path
    // must leave the out-of-window target alone so the patron
    // actually walks in instead of freezing at x = -740.
    // A table blocks the direct row (inflated rect x in [-64, 64],
    // y in [-188, -92]), so the crossing must detour around it.
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[Rect {
        center: (0.0, -140.0),
        half_extents: (48.0, 32.0),
    }]));
    // Half the previous default pace.
    let patron = spawn_patron(&mut app, -740.0, -100.0, 50.0);
    // Target past the 790 despawn threshold, as in spawn code.
    set_target(&mut app, patron, Vec2::new(840.0, -100.0));
    app.add_systems(
        Update,
        (
            compute_path,
            patron_systems::patron_movement_system,
            patron_systems::patron_leaving_system,
        )
            .chain(),
    );

    harness::step(&mut app);
    assert!(
        app.world()
            .get::<Movement>(patron)
            .unwrap()
            .target
            .is_some(),
        "out-of-window target is preserved"
    );
    // 33s at 50px/s covers the 1580px crossing; the patron is
    // marked Despawning once past x = 790.
    let mut despawning = false;
    let mut detoured = false;
    // The detour via the bottom row is longer than the direct
    // crossing (south to -344, east along the bottom, then NE to
    // the target), so allow more steps than the 1580px direct
    // distance would suggest.
    for _ in 0..3000 {
        harness::step(&mut app);
        let p = position(&app, patron);
        // Never inside the inflated table rect.
        assert!(
            !(p.x >= -64.0 && p.x <= 64.0 && p.y >= -188.0 && p.y <= -92.0),
            "patron walked through the table at {:?}",
            p
        );
        // The detour: y deviates from the -100 spawn row while
        // crossing the table's x range.
        if p.x > -64.0 && p.x < 64.0 && (p.y + 100.0).abs() > 1.0 {
            detoured = true;
        }
        if app
            .world()
            .get::<ten_top::common::Despawning>(patron)
            .is_some()
        {
            despawning = true;
            break;
        }
    }
    assert!(
        despawning,
        "patron marked Despawning past the opposite edge"
    );
    assert!(detoured, "patron detoured around the table");
    // The patron must have entered the window before despawning:
    // at least one step had it inside x in -640..640.
    assert!(
        position(&app, patron).x > 640.0,
        "patron walked past the far edge"
    );
}

#[test]
fn test_idle_patron_stays_in_bottom_128px() {
    // Idle patrons render only in the bottom 128px of the screen
    // (y in [-360, -232)); the crossing target keeps them on their
    // spawn row, and the A* detour around the table stays inside
    // the band.
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[Rect {
        center: (0.0, -140.0),
        half_extents: (48.0, 32.0),
    }]));
    // Half the previous default pace; spawn row inside the band.
    let patron = spawn_patron(&mut app, -740.0, -300.0, 50.0);
    set_target(&mut app, patron, Vec2::new(840.0, -300.0));
    app.add_systems(
        Update,
        (
            compute_path,
            patron_systems::patron_movement_system,
            patron_systems::patron_leaving_system,
        )
            .chain(),
    );

    let mut despawning = false;
    for _ in 0..2000 {
        harness::step(&mut app);
        let p = position(&app, patron);
        assert!(
            p.y >= -360.0 && p.y < -232.0,
            "Idle patron left the bottom 128px band at {:?}",
            p
        );
        if app
            .world()
            .get::<ten_top::common::Despawning>(patron)
            .is_some()
        {
            despawning = true;
            break;
        }
    }
    assert!(
        despawning,
        "patron crossed the screen within the bottom 128px band"
    );
}

#[test]
fn test_idle_worker_goes_to_station() {
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[]));
    let worker = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    // Register is the farthest station from the worker's home.
    // Front-of-station spot: (300, 100 - 16 - 32) = (300, 52).
    app.world_mut().spawn((
        Position { x: 300.0, y: 100.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        ten_top::register::Register {
            cravings: vec![Craving::Taco],
        },
        ten_top::register::RegisterQueue {
            queue: Vec::new(),
            spacing: 24.0,
        },
    ));
    app.add_systems(
        Update,
        (
            worker_systems::worker_idle_system,
            compute_path,
            worker_systems::worker_movement_system,
        )
            .chain(),
    );

    harness::step(&mut app);
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(Vec2::new(300.0, 52.0)),
        "idle worker assigned the front of the farthest station"
    );
    // 7s at 100px/s covers the ~524px A* detour to (300, 52).
    for _ in 0..420 {
        harness::step(&mut app);
        if position(&app, worker).distance(Vec2::new(300.0, 52.0)) <= 1.0 {
            break;
        }
    }
    assert!(
        position(&app, worker).distance(Vec2::new(300.0, 52.0)) <= 1.0,
        "idle worker reaches the front of the station"
    );
}

#[test]
fn test_idle_workers_take_distinct_stations() {
    let mut app = harness::build_app();
    app.insert_resource(NavGrid::from_obstacles(&[]));
    let worker1 = spawn_worker(&mut app, -100.0, 100.0, Vec2::new(-100.0, 100.0));
    let worker2 = spawn_worker(&mut app, 0.0, 100.0, Vec2::new(0.0, 100.0));
    // Two stations: register at (300, 100) and cutting board at
    // (-300, 100). Front spots: (300, 52) and (-300, 36).
    app.world_mut().spawn((
        Position { x: 300.0, y: 100.0 },
        Dimensions {
            width: 32.0,
            height: 32.0,
        },
        ten_top::register::Register {
            cravings: vec![Craving::Taco],
        },
        ten_top::register::RegisterQueue {
            queue: Vec::new(),
            spacing: 24.0,
        },
    ));
    app.world_mut().spawn((
        Position {
            x: -300.0,
            y: 100.0,
        },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        ten_top::cutting_board::CuttingBoard::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
    ));
    app.add_systems(
        Update,
        (
            worker_systems::worker_idle_system,
            compute_path,
            worker_systems::worker_movement_system,
        )
            .chain(),
    );

    harness::step(&mut app);
    let t1 = app.world().get::<Movement>(worker1).unwrap().target;
    let t2 = app.world().get::<Movement>(worker2).unwrap().target;
    assert!(t1.is_some() && t2.is_some(), "both workers assigned");
    assert_ne!(t1, t2, "workers take distinct stations");
    assert!(
        t1.unwrap().distance(Vec2::new(300.0, 52.0)) < 1.0
            || t1.unwrap().distance(Vec2::new(-300.0, 36.0)) < 1.0,
        "worker1 at a front-of-station spot"
    );
    assert!(
        t2.unwrap().distance(Vec2::new(300.0, 52.0)) < 1.0
            || t2.unwrap().distance(Vec2::new(-300.0, 36.0)) < 1.0,
        "worker2 at a front-of-station spot"
    );
}

fn spawn_character_with_path(app: &mut App, waypoints: Vec<Vec2>) -> Entity {
    let patron = spawn_patron(app, -100.0, 0.0, 100.0);
    // Hatch tests need a non-Idle patron (Idle gets no hatch).
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Patron>()
        .unwrap()
        .state = PatronState::SeekingRegister;
    app.world_mut().entity_mut(patron).insert(Path {
        target: *waypoints.last().unwrap(),
        waypoints,
    });
    patron
}

#[test]
fn test_hatch_not_drawn_for_idle_patron() {
    let mut app = harness::build_app();
    // spawn_character_with_path sets SeekingRegister; reset to Idle.
    let patron = spawn_character_with_path(
        &mut app,
        vec![Vec2::new(-100.0, 0.0), Vec2::new(100.0, 0.0)],
    );
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Patron>()
        .unwrap()
        .state = PatronState::Idle;
    app.add_systems(Update, hatch_render_system);
    harness::step(&mut app);

    let mut q = app.world_mut().query::<&Hatch>();
    assert_eq!(
        q.iter(&app.world()).count(),
        0,
        "no hatch for an Idle patron"
    );
    // Non-Idle patrons still get hatches.
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Patron>()
        .unwrap()
        .state = PatronState::SeekingRegister;
    harness::step(&mut app);
    assert_eq!(
        q.iter(&app.world()).count(),
        1,
        "hatch appears once the patron is no longer Idle"
    );
}

#[test]
fn test_hatch_draws_for_path() {
    let mut app = harness::build_app();
    let waypoints = vec![
        Vec2::new(-100.0, 0.0),
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
    ];
    let patron = spawn_character_with_path(&mut app, waypoints);
    app.add_systems(Update, hatch_render_system);
    harness::step(&mut app);

    // One hatch parent recording its owner and waypoints; two 100px
    // segments get 7 dashes each (8px dash + 8px gap) as children.
    let mut q = app.world_mut().query::<&Hatch>();
    let hatches: Vec<_> = q.iter(&app.world()).collect();
    assert_eq!(hatches.len(), 1, "one hatch per character");
    assert_eq!(hatches[0].owner, patron, "hatch belongs to the character");
    assert_eq!(hatches[0].waypoints.len(), 3, "hatch records its waypoints");

    let mut mq = app.world_mut().query::<&Mesh2d>();
    assert_eq!(
        mq.iter(&app.world()).count(),
        14,
        "one dash per 16px along each segment"
    );
}

#[test]
fn test_hatch_rebuilt_on_new_path() {
    let mut app = harness::build_app();
    let patron = spawn_character_with_path(
        &mut app,
        vec![
            Vec2::new(-100.0, 0.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 0.0),
        ],
    );
    app.add_systems(Update, hatch_render_system);
    harness::step(&mut app);

    // Change the path: the hatch must be rebuilt with new waypoints.
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Path>()
        .unwrap()
        .waypoints = vec![Vec2::new(-100.0, 0.0), Vec2::new(100.0, 50.0)];
    harness::step(&mut app);

    let mut q = app.world_mut().query::<&Hatch>();
    let hatches: Vec<_> = q.iter(&app.world()).collect();
    assert_eq!(hatches.len(), 1, "exactly one hatch after rebuild");
    assert_eq!(hatches[0].waypoints.len(), 2, "hatch matches new waypoints");
}

/// True when the point lies inside a wall mesh rect: the south wall
/// segments (y in [-264, -232], x in [-660, -36] or [36, 660]) or
/// the west/east walls (x in [-640, -608] or [608, 640], y >= -232).
fn in_wall_mesh(x: f32, y: f32) -> bool {
    if y >= -264.0 && y <= -232.0 && ((x >= -660.0 && x <= -36.0) || (x >= 36.0 && x <= 660.0)) {
        return true;
    }
    if y >= -232.0 && ((x >= -640.0 && x <= -608.0) || (x >= 608.0 && x <= 640.0)) {
        return true;
    }
    false
}

fn spawn_idle_patron(app: &mut App, x: f32, y: f32, target: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions {
                width: 32.0,
                height: 64.0,
            },
            Patron {
                state: PatronState::Idle,
                hunger: 50.0,
                patience: 50.0,
                craving: Craving::Hamburger,
            },
            Movement {
                speed: 50.0,
                direction: 1.0,
                target: Some(target),
            },
            Transform::from_xyz(x, y, 0.0),
        ))
        .id()
}

/// Idle patrons spawned at the allowed rows ([-360, -296)) must
/// never enter a wall mesh while crossing the screen: their 64px
/// body top edge must clear the south wall's bottom edge (-264).
#[test]
fn test_idle_patrons_never_enter_wall_meshes() {
    for y in [-360.0, -344.0, -320.0, -312.0, -300.0, -296.0] {
        let mut app = harness::build_app();
        harness::spawn_scene(&mut app);
        harness::enter_level_one(&mut app);
        let patron = spawn_idle_patron(&mut app, -740.0, y, Vec2::new(840.0, y));
        app.add_systems(
            Update,
            (
                build_nav_grid,
                compute_path,
                patron_systems::patron_movement_system,
            )
                .chain(),
        );
        let mut bad: Vec<(f32, f32)> = Vec::new();
        for _ in 0..600 {
            harness::step(&mut app);
            if let Some(p) = app.world().get::<Position>(patron) {
                if in_wall_mesh(p.x, p.y) {
                    bad.push((p.x, p.y));
                }
            }
        }
        assert!(
            bad.is_empty(),
            "idle patron at y={y} entered wall mesh: {bad:?}"
        );
    }
}

/// An attracted idle patron (hunger >= 75) is retargeted to the
/// register (0, 0): the route must cross the south wall only through
/// the entrance gap, never through a wall mesh, and arrive.
#[test]
fn test_attracted_idle_routes_through_gap() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    let patron = spawn_idle_patron(&mut app, -740.0, -296.0, Vec2::new(840.0, -296.0));
    app.world_mut()
        .entity_mut(patron)
        .get_mut::<Patron>()
        .unwrap()
        .hunger = 80.0;
    app.add_systems(
        Update,
        (
            build_nav_grid,
            compute_path,
            patron_systems::patron_attraction_system,
            patron_systems::patron_movement_system,
        )
            .chain(),
    );
    let mut bad: Vec<(f32, f32)> = Vec::new();
    for _ in 0..3000 {
        harness::step(&mut app);
        if let Some(p) = app.world().get::<Position>(patron) {
            if in_wall_mesh(p.x, p.y) {
                bad.push((p.x, p.y));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "attracted idle patron entered wall mesh: {bad:?}"
    );
    let (fx, fy) = app
        .world()
        .get::<Position>(patron)
        .map(|p| (p.x, p.y))
        .expect("patron still present");
    assert!(
        Vec2::new(fx, fy).distance(Vec2::new(0.0, 0.0)) <= 1.0,
        "arrived at register within tolerance, got ({fx}, {fy})"
    );
}

/// Runs the real game flow (harness-spawned patrons, full system
/// set) and asserts no patron or worker ever enters a wall mesh.
/// Off-window targets (exits, crossings) are pinned to the bottom
/// row and routed through the entrance gap, so a Leaving patron
/// detours south before heading east instead of cutting the wall.
#[test]
fn test_real_flow_no_wall_violations() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    harness::register_systems(&mut app);
    // Open the day so spawners/attraction run.
    app.insert_resource(ten_top::day::DayPhase::Open);

    let mut bad: Vec<(String, f32, f32)> = Vec::new();
    for _ in 0..3600 {
        harness::step(&mut app);
        let mut q = app
            .world_mut()
            .query::<(&Position, Option<&Patron>, Option<&Worker>)>();
        for (pos, patron, worker) in q.iter(&app.world()) {
            if patron.is_none() && worker.is_none() {
                continue;
            }
            if in_wall_mesh(pos.x, pos.y) {
                let kind = if patron.is_some() { "patron" } else { "worker" };
                bad.push((kind.into(), pos.x, pos.y));
            }
        }
    }
    assert!(bad.is_empty(), "wall violations: {bad:?}");
}

#[test]
fn test_hatch_removed_on_arrival() {
    let mut app = harness::build_app();
    let patron =
        spawn_character_with_path(&mut app, vec![Vec2::new(-100.0, 0.0), Vec2::new(0.0, 0.0)]);
    app.add_systems(Update, hatch_render_system);
    harness::step(&mut app);

    // Arrival: clear the path; the hatch must be despawned.
    app.world_mut().entity_mut(patron).remove::<Path>();
    harness::step(&mut app);

    let mut q = app.world_mut().query::<&Hatch>();
    assert_eq!(
        q.iter(&app.world()).count(),
        0,
        "no hatch remains after arrival"
    );
}
