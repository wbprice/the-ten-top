use crate::common::{Dimensions, Position};
use crate::moveable::{
    DragGhost, Dragging, Moveable, cursor_to_world, pick_moveable, snap_to_grid,
};
use crate::table::{Table, seat_positions};
use bevy::prelude::*;

/// Click-and-drag movement for moveable entities (spec 047).
/// On left-press over a `Moveable` entity: insert `Dragging` and
/// spawn a solid `DragGhost` rectangle of the entity's
/// dimensions at the snapped cursor position. While pressed, the
/// ghost follows the snapped cursor; on left-release the entity
/// moves to the snapped cursor position (tables get their seat
/// positions recomputed), `Dragging` is removed and the ghost
/// despawned. Input is `ButtonInput<MouseButton>` +
/// `Window::cursor_position` — no picking needed.
pub fn moveable_drag_system(
    mut commands: Commands,
    button_input: Option<Res<ButtonInput<MouseButton>>>,
    window_query: Query<&Window>,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    mut moveable_query: Query<(
        Entity,
        &mut Position,
        &Dimensions,
        &Moveable,
        Option<&mut Table>,
        Option<&Dragging>,
    )>,
    mut ghost_query: Query<(Entity, &mut Transform), With<DragGhost>>,
) {
    let Some(window) = window_query.iter().next() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Some(button_input) = button_input else {
        // No input plugin (headless harness): nothing to drag with.
        return;
    };
    let cursor_world = cursor_to_world(cursor, window);
    let snapped = snap_to_grid(cursor_world);

    // Release first: a just-released press cannot start a new
    // drag, and `just_pressed` may still be set from the frame
    // that started the drag (no input plugin clears it in the
    // harness).
    if button_input.just_released(MouseButton::Left) {
        for (entity, mut pos, _dims, _, mut table, dragging) in moveable_query.iter_mut() {
            let Some(dragging) = dragging else {
                continue;
            };
            *pos = Position {
                x: snapped.x,
                y: snapped.y,
            };
            if let Some(mut table) = table {
                table.seat_positions = seat_positions(Vec2::new(snapped.x, snapped.y), table.seats);
            }
            commands.entity(entity).remove::<Dragging>();
            commands.entity(dragging.ghost).despawn();
        }
        return;
    }

    if button_input.just_pressed(MouseButton::Left) {
        // Already dragging: do not start a second drag.
        if moveable_query
            .iter()
            .any(|(_, _, _, _, _, dragging)| dragging.is_some())
        {
            return;
        }
        let tables: Vec<(Entity, Position, Dimensions)> = moveable_query
            .iter()
            .map(|(entity, pos, dims, _, _, _)| (entity, *pos, *dims))
            .collect();
        let Some(entity) = pick_moveable(cursor_world, &tables) else {
            return;
        };
        let Ok((_, _, dims, _, _, _)) = moveable_query.get(entity) else {
            return;
        };
        let ghost_id = commands
            .spawn((
                Position {
                    x: snapped.x,
                    y: snapped.y,
                },
                Dimensions {
                    width: dims.width,
                    height: dims.height,
                },
                DragGhost {},
                Mesh2d(mesh_assets.add(Rectangle::new(dims.width, dims.height))),
                MeshMaterial2d(material_assets.add(Color::srgb(0.4, 0.4, 0.4))),
                Transform::from_xyz(snapped.x, snapped.y, 1.0),
            ))
            .id();
        commands.entity(entity).insert(Dragging { ghost: ghost_id });
        return;
    }

    // Dragging: ghost follows the snapped cursor.
    if button_input.pressed(MouseButton::Left) {
        for (_, _, _, _, _, dragging) in moveable_query.iter() {
            if let Some(dragging) = dragging {
                if let Ok((_, mut transform)) = ghost_query.get_mut(dragging.ghost) {
                    transform.translation = Vec3::new(snapped.x, snapped.y, 1.0);
                }
            }
        }
    }
}
