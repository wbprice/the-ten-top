use bevy::prelude::*;

pub mod systems;

/// Registers the countertop component. Countertop modules are
/// spawned by `spawn_countertops` in `main.rs` / the harness.
pub struct CountertopPlugin;

impl Plugin for CountertopPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<Countertop>();
    }
}

/// One 32x32 countertop module. The top is gray and rounded at
/// its outer corners; the bottom is a slate-blue square child
/// with no `Position`/`Dimensions`, so it never enters the nav
/// obstacle set. Carrying `Position` + `Dimensions` makes the
/// top impassable: `build_nav_grid` blocks its cell.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Countertop {
    /// Bitmask of rounded corners: 1 = NE, 2 = SE, 4 = SW, 8 = NW.
    /// Inner corners of an L-shape heal (not rounded) when a
    /// neighboring module sits in that direction.
    pub rounded_corners: u8,
}

pub const MODULE_SIZE: f32 = 32.0;
pub const GRAY_TOP: Color = Color::srgb(0.5, 0.5, 0.5);
pub const SLATE_BLUE_BOTTOM: Color = Color::srgb(0.35, 0.45, 0.65);

/// Rounded corners for a module at `pos` given the centers of
/// neighboring countertop modules. A corner is rounded only
/// when neither orthogonal neighbor in that corner's
/// directions is present; when a neighbor is present the
/// edge continues and the corner heals. In an L-shape the
/// inner corners therefore heal, leaving only the outer
/// corners rounded.
pub fn corner_mask(pos: Vec2, neighbors: &[Vec2]) -> u8 {
    let has = |dir: Vec2| neighbors.iter().any(|n| *n == pos + dir);
    let east = has(Vec2::new(MODULE_SIZE, 0.0));
    let west = has(Vec2::new(-MODULE_SIZE, 0.0));
    let north = has(Vec2::new(0.0, MODULE_SIZE));
    let south = has(Vec2::new(0.0, -MODULE_SIZE));
    let mut mask = 0u8;
    if !east && !north {
        mask |= 1; // NE
    }
    if !east && !south {
        mask |= 2; // SE
    }
    if !west && !south {
        mask |= 4; // SW
    }
    if !west && !north {
        mask |= 8; // NW
    }
    mask
}

/// True when an entity at `pos` is placed on the countertop
/// module at `countertop_pos` (within half a module).
pub fn is_on_countertop(pos: Vec2, countertop_pos: Vec2) -> bool {
    pos.distance(countertop_pos) <= MODULE_SIZE / 2.0
}
