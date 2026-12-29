//! Tests for the work station concept (spec 043): the shared "in front
//! of" geometry — cardinal facing, 32px facing-edge band, side check —
//! plus component presence in the scene and idle routing to a work
//! station's front spot. Geometry cases are pure-function tests;
//! scene cases use the headless harness.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Movement, Position, Role};
use ten_top::cooler::Cooler;
use ten_top::cutting_board::CuttingBoard;
use ten_top::griddle::Griddle;
use ten_top::plate::Plate;
use ten_top::register::Register;
use ten_top::worker::Worker;
use ten_top::workstation::{WorkStation, WorkStationSide, is_in_front, station_front_spot};

/// A 64x64 station, centered at the origin (pure-geometry cases).
fn dims() -> Dimensions {
    Dimensions {
        width: 64.0,
        height: 64.0,
    }
}

/// The station's standing spot is 32px beyond the facing edge along
/// the facing normal, on every cardinal side.
#[test]
fn test_front_spot_all_sides() {
    let d = dims();
    let pos = Vec2::ZERO;
    // Edges at ±32 on each axis; front spot 32px beyond each.
    assert_eq!(
        station_front_spot(pos, &d, WorkStationSide::South),
        Vec2::new(0.0, -64.0)
    );
    assert_eq!(
        station_front_spot(pos, &d, WorkStationSide::North),
        Vec2::new(0.0, 64.0)
    );
    assert_eq!(
        station_front_spot(pos, &d, WorkStationSide::East),
        Vec2::new(64.0, 0.0)
    );
    assert_eq!(
        station_front_spot(pos, &d, WorkStationSide::West),
        Vec2::new(-64.0, 0.0)
    );
}

/// "In front of" is inclusive at exactly 32px from the facing edge
/// (the idle standing spot sits exactly there) and excludes 32.001px.
#[test]
fn test_in_front_boundary_inclusive() {
    let d = dims();
    let station = Vec2::ZERO; // South edge at y = -32.
    // Exactly 32px below the bottom edge: in front.
    assert!(is_in_front(
        Vec2::new(0.0, -64.0),
        station,
        &d,
        WorkStationSide::South
    ));
    // 32.001px below: not in front.
    assert!(!is_in_front(
        Vec2::new(0.0, -64.001),
        station,
        &d,
        WorkStationSide::South
    ));
    // On the edge line itself (distance 0): in front.
    assert!(is_in_front(
        Vec2::new(0.0, -32.0),
        station,
        &d,
        WorkStationSide::South
    ));
}

/// A worker on the wrong side of the facing edge line is never in
/// front, even within 32px (spec 043, decision 3): the station is
/// accessible from a cardinal direction only.
#[test]
fn test_wrong_side_not_in_front() {
    let d = dims();
    let station = Vec2::ZERO; // South-facing.
    // 10px north of the bottom edge (inside the station body).
    assert!(!is_in_front(
        Vec2::new(0.0, -22.0),
        station,
        &d,
        WorkStationSide::South
    ));
    // At the station center: 32px from the edge but wrong side.
    assert!(!is_in_front(
        Vec2::new(0.0, 0.0),
        station,
        &d,
        WorkStationSide::South
    ));
    // Far north of the station.
    assert!(!is_in_front(
        Vec2::new(0.0, 100.0),
        station,
        &d,
        WorkStationSide::South
    ));
}

/// Corner access keeps spec 042's nearest-endpoint semantics: a worker
/// south of a South-facing station near a bottom-edge corner is in
/// front when the nearest endpoint is within 32px; horizontally far
/// outside the span is not.
#[test]
fn test_corner_and_overshoot() {
    let d = dims();
    let station = Vec2::ZERO; // span x in [-32, 32], bottom edge y = -32.
    // 30px down, within the span: in front.
    assert!(is_in_front(
        Vec2::new(10.0, -62.0),
        station,
        &d,
        WorkStationSide::South
    ));
    // 30px down but 100px east of the span: nearest endpoint ~104px
    // away, outside the band.
    assert!(!is_in_front(
        Vec2::new(132.0, -62.0),
        station,
        &d,
        WorkStationSide::South
    ));
    // Near the corner, inside the endpoint band (~20px): in front.
    assert!(is_in_front(
        Vec2::new(40.0, -50.0),
        station,
        &d,
        WorkStationSide::South
    ));
}

/// The scene's four work stations are the cooler, the cutting board,
/// the plate (spec 044), and the griddle (spec 046), all facing
/// South; the register and every other entity carry no component
/// (spec 043).
#[test]
fn test_workstation_component_presence() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut q = app.world_mut().query::<(
        &WorkStation,
        Option<&Cooler>,
        Option<&CuttingBoard>,
        Option<&Plate>,
        Option<&Griddle>,
    )>();
    let stations: Vec<_> = q.iter(app.world()).collect();
    assert_eq!(
        stations.len(),
        4,
        "the cooler, the cutting board, the plate, and the griddle are the work stations"
    );
    let cooler_station = stations
        .iter()
        .find(|(_, cooler, _, _, _)| cooler.is_some())
        .expect("the cooler is a work station");
    let board_station = stations
        .iter()
        .find(|(_, _, board, _, _)| board.is_some())
        .expect("the cutting board is a work station");
    let plate_station = stations
        .iter()
        .find(|(_, _, _, plate, _)| plate.is_some())
        .expect("the plate is a work station");
    let griddle_station = stations
        .iter()
        .find(|(_, _, _, _, griddle)| griddle.is_some())
        .expect("the griddle is a work station");
    assert_eq!(cooler_station.0.side, WorkStationSide::South);
    assert_eq!(board_station.0.side, WorkStationSide::South);
    assert_eq!(plate_station.0.side, WorkStationSide::South);
    assert_eq!(griddle_station.0.side, WorkStationSide::South);

    // Service points are not work stations.
    let mut reg = app.world_mut().query::<(&Register, &WorkStation)>();
    assert!(
        reg.iter(app.world()).next().is_none(),
        "the register is not a work station"
    );
}

/// The plate is a separate entity from the cutting board: it spawns
/// at (512, 200) as a 32x32 circle, while the board stays at
/// (256, 200) 64x64 (spec 044).
#[test]
fn test_plate_scene_presence() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);

    let mut plate_q = app.world_mut().query::<(
        Entity,
        &Position,
        &Dimensions,
        &Plate,
        &WorkStation,
        &Mesh2d,
    )>();
    let plates: Vec<_> = plate_q.iter(app.world()).collect();
    assert_eq!(plates.len(), 1, "exactly one plate in the scene");
    let (plate_entity, pos, dims, _plate, ws, mesh2d) = plates[0];
    assert_eq!((pos.x, pos.y), (512.0, 200.0), "plate placement");
    assert_eq!(
        (dims.width, dims.height),
        (32.0, 32.0),
        "plate footprint is 32x32"
    );
    assert_eq!(ws.side, WorkStationSide::South);
    assert_eq!(
        station_front_spot(Vec2::new(pos.x, pos.y), dims, ws.side),
        Vec2::new(512.0, 152.0),
        "plate front spot"
    );

    // The mesh is a circle of radius 16: bounds ±16, no corner
    // vertices at (±16, ±16).
    let mesh = app
        .world()
        .get_resource::<Assets<Mesh>>()
        .expect("mesh assets")
        .get(&mesh2d.0)
        .expect("plate mesh exists")
        .clone();
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    if let bevy::mesh::VertexAttributeValues::Float32x3(values) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION).expect("positions")
    {
        for [x, y, _] in values {
            min_x = min_x.min(*x);
            min_y = min_y.min(*y);
            max_x = max_x.max(*x);
            max_y = max_y.max(*y);
            assert!(
                !((*x == 16.0 || *x == -16.0) && (*y == 16.0 || *y == -16.0)),
                "plate mesh has a corner vertex at ({x}, {y})"
            );
        }
    } else {
        panic!("expected Float32x3 positions");
    }
    assert_eq!(
        (min_x, min_y, max_x, max_y),
        (-16.0, -16.0, 16.0, 16.0),
        "plate mesh bounds are ±16"
    );
    let _ = plate_entity;

    let mut board_q = app
        .world_mut()
        .query::<(&Position, &Dimensions, &CuttingBoard, &WorkStation)>();
    let boards: Vec<_> = board_q.iter(app.world()).collect();
    assert_eq!(boards.len(), 1, "exactly one cutting board in the scene");
    let (bpos, bdims, _board, bws) = boards[0];
    assert_eq!((bpos.x, bpos.y), (256.0, 200.0), "cutting board placement");
    assert_eq!(
        (bdims.width, bdims.height),
        (64.0, 64.0),
        "cutting board footprint is 64x64"
    );
    assert_eq!(bws.side, WorkStationSide::South);
}

/// The idle system routes an idle worker to a work station's front
/// spot — the shared `station_front_spot`, not a hand-rolled copy
/// (spec 043, task 6 equivalence pin).
#[test]
fn test_idle_targets_cutting_board_front() {
    let mut app = harness::build_app();
    // A cutting board and one idle worker; nothing else in the world.
    app.world_mut().spawn((
        Position { x: 256.0, y: 200.0 },
        Dimensions {
            width: 64.0,
            height: 64.0,
        },
        CuttingBoard::default(),
        WorkStation {
            side: WorkStationSide::South,
        },
    ));
    let worker = app
        .world_mut()
        .spawn((
            Position { x: 0.0, y: 0.0 },
            Worker {
                role: Role::Server,
                is_busy: false,
                home: Vec2::new(0.0, 0.0),
            },
            Movement {
                speed: 100.0,
                direction: 0.0,
                target: None,
            },
        ))
        .id();
    app.add_systems(Update, ten_top::worker::systems::worker_idle_system);
    harness::step(&mut app);

    let front = station_front_spot(
        Vec2::new(256.0, 200.0),
        &Dimensions {
            width: 64.0,
            height: 64.0,
        },
        WorkStationSide::South,
    );
    assert_eq!(
        app.world().get::<Movement>(worker).unwrap().target,
        Some(front),
        "the idle worker targets the cutting board front spot"
    );
}

/// Non-South sides work: East-facing geometry is measured against the
/// right edge with the worker east of it.
#[test]
fn test_east_facing_geometry() {
    let d = dims();
    let station = Vec2::ZERO; // right edge at x = 32, spans y in [-32, 32].
    // 30px east of the right edge, within the vertical span: in front.
    assert!(is_in_front(
        Vec2::new(62.0, 0.0),
        station,
        &d,
        WorkStationSide::East
    ));
    // 30px north of the top edge: wrong side for East.
    assert!(!is_in_front(
        Vec2::new(0.0, 62.0),
        station,
        &d,
        WorkStationSide::East
    ));
    // 32.001px east of the right edge: outside the band.
    assert!(!is_in_front(
        Vec2::new(64.001, 0.0),
        station,
        &d,
        WorkStationSide::East
    ));
}
