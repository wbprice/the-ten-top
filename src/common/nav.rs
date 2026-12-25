use bevy::prelude::*;

/// Cell size of the navigation grid, in pixels.
pub const CELL_SIZE: f32 = 32.0;

/// Half-width of the walkable window (1280 / 2).
pub const HALF_WIDTH: f32 = 640.0;

/// Half-height of the walkable window (720 / 2).
pub const HALF_HEIGHT: f32 = 360.0;

/// Margin added to obstacle rects so characters do not clip corners.
pub const INFLATE: f32 = 16.0;

/// Number of grid columns (1280 / 32).
pub const COLS: usize = 40;

/// Number of grid rows (720 / 32).
pub const ROWS: usize = 22;

/// An axis-aligned rectangle in world space, by center and half extents.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub center: (f32, f32),
    pub half_extents: (f32, f32),
}

/// A cell coordinate in grid space. `x` runs -20..19 (west to east),
/// `y` runs -11..10 (south to north); cell (0, 0) center is (16, 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridCoord {
    pub x: i32,
    pub y: i32,
}

/// The navigation grid: blocked cells over the 1280x720 window.
#[derive(Resource, Reflect, Clone, Debug)]
pub struct NavGrid {
    /// Row-major blocked flags, `rows * cols`, index = (y + 11) * 40 + (x + 20).
    blocked: Vec<bool>,
}

impl NavGrid {
    /// Builds a grid from obstacle rects. A cell is blocked when its
    /// center falls inside the rect inflated by `INFLATE` on each side.
    /// Cells outside the window are blocked by construction (see
    /// `is_blocked`).
    pub fn from_obstacles(obstacles: &[Rect]) -> Self {
        let mut blocked = vec![false; COLS * ROWS];
        for rect in obstacles {
            let (cx, cy) = rect.center;
            let (hx, hy) = rect.half_extents;
            let min_x = cx - hx - INFLATE;
            let max_x = cx + hx + INFLATE;
            let min_y = cy - hy - INFLATE;
            let max_y = cy + hy + INFLATE;
            for row in 0..ROWS {
                for col in 0..COLS {
                    let (wx, wy) = Self::grid_to_world(GridCoord {
                        x: col as i32 - 20,
                        y: row as i32 - 11,
                    });
                    if wx > min_x && wx < max_x && wy > min_y && wy < max_y {
                        blocked[row * COLS + col] = true;
                    }
                }
            }
        }
        Self { blocked }
    }

    /// Returns `true` when the cell is outside the window or blocked.
    pub fn is_blocked(&self, coord: GridCoord) -> bool {
        if coord.x < -20 || coord.x > 19 || coord.y < -11 || coord.y > 10 {
            return true;
        }
        self.blocked[(coord.y + 11) as usize * COLS + (coord.x + 20) as usize]
    }

    /// Converts a world position to its grid cell. Returns the cell and
    /// whether it lies inside the window.
    pub fn world_to_grid(world: (f32, f32)) -> (GridCoord, bool) {
        let x = ((world.0 + HALF_WIDTH) / CELL_SIZE).floor() as i32 - 20;
        let y = ((world.1 + HALF_HEIGHT) / CELL_SIZE).floor() as i32 - 11;
        let in_bounds = x >= -20 && x <= 19 && y >= -11 && y <= 10;
        (GridCoord { x, y }, in_bounds)
    }

    /// Returns the world-space center of a grid cell.
    pub fn grid_to_world(coord: GridCoord) -> (f32, f32) {
        (
            coord.x as f32 * CELL_SIZE + 16.0,
            coord.y as f32 * CELL_SIZE + 8.0,
        )
    }
}
