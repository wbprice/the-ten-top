use crate::common::{Dimensions, Position};
use bevy::prelude::*;

pub mod systems;

/// Marks an entity as moveable by clicking and dragging (spec 047).
/// Initially only tables carry this component. Moveable entities
/// slot into 32x32 pixel grid spaces; the drag behavior lives in
/// `moveable::systems::moveable_drag_system`.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Moveable {}

/// A moveable entity currently being dragged (spec 047). Inserted
/// by `moveable_drag_system` on left-press over a `Moveable` entity;
/// removed on release. `ghost` is the `DragGhost` entity that
/// follows the cursor while dragging.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Dragging {
    pub ghost: Entity,
}

/// Marker for the solid ghost shape spawned while a moveable entity
/// is being dragged (spec 047). Despawns on release.
#[derive(Component, Reflect, Clone, Debug)]
pub struct DragGhost {}

/// Registers the moveable-entity components and drag system.
/// Tables are spawned by `spawn_initial_scene` in `main.rs`.
pub struct MoveablePlugin;

impl Plugin for MoveablePlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Moveable>()
            .register_type::<Dragging>()
            .register_type::<DragGhost>()
            .add_systems(
                Update,
                systems::moveable_drag_system
                    .run_if(in_state(crate::game_state::GameStates::LevelOne))
                    .run_if(resource_equals::<crate::day::DayPhase>(
                        crate::day::DayPhase::Open,
                    )),
            );
    }
}

/// Grid cells a size takes up, each cell being 32x32 pixels.
/// Ceiling: a 56x64 table takes up 2x2 cells.
pub fn grid_cells(dims: &Dimensions) -> (usize, usize) {
    (
        (dims.width / 32.0).ceil().max(1.0) as usize,
        (dims.height / 32.0).ceil().max(1.0) as usize,
    )
}

/// Snaps a position to the nearest 32px grid line (halves round
/// up, per `f32::round`).
pub fn snap_to_grid(pos: Vec2) -> Vec2 {
    Vec2::new((pos.x / 32.0).round() * 32.0, (pos.y / 32.0).round() * 32.0)
}

/// Converts a cursor position (logical pixels, top-left origin) to
/// world coordinates (center origin, y-up).
pub fn cursor_to_world(cursor: Vec2, window: &Window) -> Vec2 {
    Vec2::new(
        cursor.x - window.width() / 2.0,
        window.height() / 2.0 - cursor.y,
    )
}

/// The first moveable entity whose bounds contain `cursor` (world
/// coordinates), or `None`. Bounds are the `Position` +/- half
/// `Dimensions`.
pub fn pick_moveable(cursor: Vec2, tables: &[(Entity, Position, Dimensions)]) -> Option<Entity> {
    for (entity, pos, dims) in tables {
        let half = Vec2::new(dims.width / 2.0, dims.height / 2.0);
        if (cursor.x - pos.x).abs() <= half.x && (cursor.y - pos.y).abs() <= half.y {
            return Some(*entity);
        }
    }
    None
}
