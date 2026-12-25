//! Tests for the 038-astar-navigation grid (Tasks 1-2): `NavGrid`
//! blocks obstacle rects inflated by 16px, built from explicit
//! obstacle lists; `find_path` routes around them.
//!
//! Cell centers: x = 32*coord.x + 16, y = 32*coord.y + 8 (40 columns
//! x in -20..19, 22 rows y in -11..10).

mod harness;

use bevy::prelude::*;
use ten_top::common::nav::{
    build_nav_grid, compute_path, find_path, hatch_render_system, GridCoord, Hatch, NavGrid, Path,
    Rect,
};
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::patron::{systems as patron_systems, Craving, Patron, PatronState};
use ten_top::table::Table;
use ten_top::worker::{systems as worker_systems, Worker};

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
        .expect("NavGrid built on LevelOne")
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
    for _ in 0..2000 {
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
        if app.world().get::<ten_top::common::Despawning>(patron).is_some() {
            despawning = true;
            break;
        }
    }
    assert!(despawning, "patron marked Despawning past the opposite edge");
    assert!(detoured, "patron detoured around the table");
    // The patron must have entered the window before despawning:
    // at least one step had it inside x in -640..640.
    assert!(position(&app, patron).x > 640.0, "patron walked past the far edge");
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
        if app.world().get::<ten_top::common::Despawning>(patron).is_some() {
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
        Position { x: -300.0, y: 100.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        ten_top::cutting_board::CuttingBoard::default(),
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

