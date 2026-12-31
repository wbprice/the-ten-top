//! Tests for moveable entities (spec 047): the scene marks
//! tables as moveable, the pick/snap helpers, and click-and-drag
//! with a ghost. Cursor position is set via
//! `Window::set_cursor_position` and buttons via
//! `ButtonInput<MouseButton>` — no picking needed. The system is
//! added ungated, as in `tests/plate.rs`.

mod harness;

use bevy::prelude::*;
use ten_top::common::{Dimensions, Position};
use ten_top::moveable::{
    DragGhost, Moveable, cursor_to_world, grid_cells, pick_moveable, snap_to_grid,
};
use ten_top::table::{Table, seat_positions};

fn window_dims(app: &mut App) -> Vec2 {
    let mut q = app.world_mut().query::<&Window>();
    let w = q.iter(app.world()).next().expect("fake window exists");
    Vec2::new(w.width(), w.height())
}

fn set_cursor(app: &mut App, world: Vec2) {
    let dims = window_dims(app);
    let logical = Vec2::new(world.x + dims.x / 2.0, dims.y / 2.0 - world.y);
    let mut q = app.world_mut().query::<&mut Window>();
    for mut w in q.iter_mut(app.world_mut()) {
        w.set_cursor_position(Some(logical));
    }
}

fn press_left(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
}

fn release_left(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
}

fn add_drag_system(app: &mut App) {
    app.insert_resource(ButtonInput::<MouseButton>::default());
    app.add_systems(Update, ten_top::moveable::systems::moveable_drag_system);
}

#[test]
fn test_scene_tables_have_moveable() {
    let mut app = harness::build_app();
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    let mut q = app.world_mut().query::<(&Table, &Moveable)>();
    assert_eq!(
        q.iter(app.world()).count(),
        3,
        "all three tables are moveable"
    );
}

#[test]
fn test_pick_moveable() {
    let mut app = harness::build_app();
    let first = app
        .world_mut()
        .spawn((
            Position { x: 0.0, y: 0.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
        ))
        .id();
    let second = app
        .world_mut()
        .spawn((
            Position { x: 100.0, y: 0.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
        ))
        .id();
    let tables = [
        (
            first,
            Position { x: 0.0, y: 0.0 },
            Dimensions {
                width: 64.0,
                height: 64.0,
            },
        ),
        (
            second,
            Position { x: 100.0, y: 0.0 },
            Dimensions {
                width: 32.0,
                height: 32.0,
            },
        ),
    ];
    assert_eq!(pick_moveable(Vec2::new(10.0, -5.0), &tables), Some(first));
    assert_eq!(pick_moveable(Vec2::new(100.0, 0.0), &tables), Some(second));
    assert_eq!(pick_moveable(Vec2::new(50.0, 100.0), &tables), None);
}

#[test]
fn test_snap_to_grid() {
    assert_eq!(snap_to_grid(Vec2::new(33.0, 65.0)), Vec2::new(32.0, 64.0));
    assert_eq!(snap_to_grid(Vec2::new(47.0, -48.0)), Vec2::new(32.0, -64.0));
    assert_eq!(snap_to_grid(Vec2::new(-17.0, 0.0)), Vec2::new(-32.0, 0.0));
    assert_eq!(
        grid_cells(&Dimensions {
            width: 64.0,
            height: 64.0,
        }),
        (2, 2)
    );
    assert_eq!(
        grid_cells(&Dimensions {
            width: 96.0,
            height: 64.0,
        }),
        (3, 2)
    );
}

#[test]
fn test_cursor_to_world() {
    let mut app = harness::build_app();
    harness::step(&mut app);
    harness::spawn_scene(&mut app);
    harness::enter_level_one(&mut app);
    let dims = window_dims(&mut app);
    let w = app
        .world_mut()
        .query::<&Window>()
        .iter(app.world())
        .next()
        .expect("window");
    assert_eq!(
        cursor_to_world(Vec2::new(0.0, 0.0), w),
        Vec2::new(-dims.x / 2.0, dims.y / 2.0)
    );
    assert_eq!(
        cursor_to_world(Vec2::new(dims.x, dims.y), w),
        Vec2::new(dims.x / 2.0, -dims.y / 2.0)
    );
}

fn spawn_table(app: &mut App, x: f32, y: f32, seats: usize, width: f32, height: f32) -> Entity {
    app.world_mut()
        .spawn((
            Position { x, y },
            Dimensions { width, height },
            Table {
                seats,
                seat_positions: seat_positions(Vec2::new(x, y), seats),
            },
            Moveable {},
            Transform::from_xyz(x, y, 0.0),
        ))
        .id()
}

#[test]
fn test_drag_start() {
    let mut app = harness::build_app();
    harness::step(&mut app);
    let table_id = spawn_table(&mut app, 0.0, 0.0, 2, 64.0, 64.0);
    add_drag_system(&mut app);
    set_cursor(&mut app, Vec2::new(0.0, 0.0));
    press_left(&mut app);
    harness::step(&mut app);

    assert!(
        app.world()
            .get::<ten_top::moveable::Dragging>(table_id)
            .is_some()
    );
    let mut q = app.world_mut().query::<&DragGhost>();
    assert_eq!(q.iter(app.world()).count(), 1, "a ghost spawns on press");
    // Original table stays put until release.
    let pos = *app.world().get::<Position>(table_id).unwrap();
    assert_eq!((pos.x, pos.y), (0.0, 0.0));
}

#[test]
fn test_drag_release() {
    let mut app = harness::build_app();
    harness::step(&mut app);
    let table_id = spawn_table(&mut app, 0.0, 0.0, 2, 64.0, 64.0);
    add_drag_system(&mut app);
    set_cursor(&mut app, Vec2::new(0.0, 0.0));
    press_left(&mut app);
    harness::step(&mut app);
    assert!(
        app.world()
            .get::<ten_top::moveable::Dragging>(table_id)
            .is_some()
    );
    set_cursor(&mut app, Vec2::new(-96.0, -64.0));
    release_left(&mut app);
    harness::step(&mut app);

    let pos = *app.world().get::<Position>(table_id).unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (-96.0, -64.0),
        "table moves to the snapped cursor position on release"
    );
    assert!(
        app.world()
            .get::<ten_top::moveable::Dragging>(table_id)
            .is_none()
    );
    let mut q = app.world_mut().query::<&DragGhost>();
    assert_eq!(q.iter(app.world()).count(), 0, "ghost despawns on release");
    let table = app.world().get::<Table>(table_id).unwrap();
    assert_eq!(
        table.seat_positions,
        seat_positions(Vec2::new(-96.0, -64.0), table.seats),
        "seat positions recomputed for the new center"
    );
    // The mesh is driven by Transform, not Position: it must move too,
    // or the table visually remains in place after a drag.
    let transform = app.world().get::<Transform>(table_id).unwrap();
    assert_eq!(
        (transform.translation.x, transform.translation.y),
        (-96.0, -64.0),
        "table Transform moves to the snapped cursor position on release"
    );
}

#[test]
fn test_no_drag_on_empty_space() {
    let mut app = harness::build_app();
    harness::step(&mut app);
    let table_id = spawn_table(&mut app, 0.0, 0.0, 2, 64.0, 64.0);
    add_drag_system(&mut app);
    set_cursor(&mut app, Vec2::new(500.0, 500.0));
    press_left(&mut app);
    harness::step(&mut app);

    assert!(
        app.world()
            .get::<ten_top::moveable::Dragging>(table_id)
            .is_none()
    );
    let mut q = app.world_mut().query::<&DragGhost>();
    assert_eq!(q.iter(app.world()).count(), 0);
}
