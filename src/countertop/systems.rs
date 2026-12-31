use crate::common::{Dimensions, Position};
use crate::countertop::{Countertop, GRAY_TOP, MODULE_SIZE, SLATE_BLUE_BOTTOM, corner_mask};
use bevy::prelude::*;

/// Spawn one countertop module at `pos`, with a gray top,
/// slate-blue bottom child, and corner circles for each
/// rounded corner. `all_positions` is the full countertop
/// layout, used to heal inner corners in L-shapes.
pub fn spawn_countertop(
    commands: &mut Commands,
    mesh_assets: &mut Assets<Mesh>,
    material_assets: &mut Assets<ColorMaterial>,
    pos: Vec2,
    all_positions: &[Vec2],
) -> Entity {
    let mask = corner_mask(pos, all_positions);
    let id = commands
        .spawn((
            Position { x: pos.x, y: pos.y },
            Dimensions {
                width: MODULE_SIZE,
                height: MODULE_SIZE,
            },
            Countertop {
                rounded_corners: mask,
            },
            Mesh2d(mesh_assets.add(Rectangle::new(MODULE_SIZE, MODULE_SIZE))),
            MeshMaterial2d(material_assets.add(GRAY_TOP)),
            Transform::from_xyz(pos.x, pos.y, 0.0),
        ))
        .id();
    commands.entity(id).with_children(|parent| {
        parent.spawn((
            Mesh2d(mesh_assets.add(Rectangle::new(MODULE_SIZE, MODULE_SIZE))),
            MeshMaterial2d(material_assets.add(SLATE_BLUE_BOTTOM)),
            Transform::from_xyz(pos.x, pos.y, -1.0),
        ));
        // Rounded corners: a small circle at each rounded corner,
        // in the same gray as the top.
        let corners: [(Vec2, u8); 4] = [
            (Vec2::new(16.0, 16.0), 1),
            (Vec2::new(16.0, -16.0), 2),
            (Vec2::new(-16.0, -16.0), 4),
            (Vec2::new(-16.0, 16.0), 8),
        ];
        for (offset, bit) in corners {
            if mask & bit != 0 {
                parent.spawn((
                    Mesh2d(mesh_assets.add(Circle::new(8.0))),
                    MeshMaterial2d(material_assets.add(GRAY_TOP)),
                    Transform::from_xyz(pos.x + offset.x, pos.y + offset.y, 0.5),
                ));
            }
        }
    });
    id
}
