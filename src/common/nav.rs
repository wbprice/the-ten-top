use crate::common::{Dimensions, Movement, Position};
use bevy::prelude::*;

/// Registers the A* navigation systems. `build_nav_grid` runs on
/// the first `Update` after `LevelOne` entry, then
/// `worker_idle_system` assigns idle workers, then `compute_path`
/// and `hatch_render_system` follow — the original chain order.
pub struct NavPlugin;

impl Plugin for NavPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<NavGrid>()
            .register_type::<Path>()
            .register_type::<Hatch>()
            .add_systems(
                Update,
                build_nav_grid
                    .run_if(in_state(crate::game_state::GameStates::LevelOne))
                    .chain()
                    .before(crate::worker::systems::worker_idle_system),
            )
            .add_systems(
                Update,
                (
                    compute_path.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                    hatch_render_system.run_if(in_state(crate::game_state::GameStates::LevelOne)),
                )
                    .chain()
                    .after(crate::worker::systems::worker_idle_system),
            );
    }
}

/// Cell size of the navigation grid, in pixels.
pub const CELL_SIZE: f32 = 32.0;

/// World-space center of the front entrance gap cell row: the
/// south wall sits at y = -248, and off-window crossing/exit
/// targets clamp into this row so A* routes through the door
/// instead of cutting across the wall.
pub const DOOR_ROW_Y: f32 = -248.0;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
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

/// A computed route for an entity with a `Movement.target`.
/// `target` records the destination the path was computed for;
/// `waypoints` are world-space points to walk in order, the last
/// being the exact target.
#[derive(Component, Reflect, Clone, Debug, PartialEq)]
pub struct Path {
    pub target: Vec2,
    pub waypoints: Vec<Vec2>,
}

/// Hatch preview for a character's `Path`: dash meshes along the
/// route, rebuilt when the path changes and despawned on arrival.
/// `waypoints` records what the hatch was drawn from.
#[derive(Component, Reflect, Clone, Debug, PartialEq)]
pub struct Hatch {
    pub owner: Entity,
    pub waypoints: Vec<Vec2>,
}

/// Builds the `NavGrid` resource from the spawned scene: every entity
/// with `Position` + `Dimensions` that is impassable (tables,
/// register, food/ingredient spawners, cutting board, cooler, trash
/// can, and the restaurant wall).
/// Seat markers and characters carry `Position` + `Dimensions` too,
/// so they are excluded by filtering on the obstacle components.
/// Runs on the first `Update` after `LevelOne` entry — one frame
/// after the scene's deferred spawns flush — and only once.
/// Obstacles do not move after spawn, so no rebuild is needed.
pub fn build_nav_grid(
    mut commands: Commands,
    grid: Option<Res<NavGrid>>,
    obstacle_query: Query<
        (&Position, &Dimensions),
        Or<(
            With<crate::table::Table>,
            With<crate::register::Register>,
            With<crate::food::FoodSpawner>,
            With<crate::ingredient::IngredientSpawner>,
            With<crate::cutting_board::CuttingBoard>,
            With<crate::cooler::Cooler>,
            With<crate::plate::Plate>,
            With<crate::trash_can::TrashCan>,
            With<crate::scene::Wall>,
        )>,
    >,
) {
    if grid.is_some() {
        return;
    }
    let obstacles: Vec<Rect> = obstacle_query
        .iter()
        .map(|(pos, dims)| Rect {
            center: (pos.x, pos.y),
            half_extents: (dims.width / 2.0, dims.height / 2.0),
        })
        .collect();
    commands.insert_resource(NavGrid::from_obstacles(&obstacles));
}

/// Computes `Path` for entities whose `Movement.target` changed:
/// entities with a target but no `Path`, or a stale `Path` whose
/// stored `target` differs from the current `Movement.target`.
///
/// Off-window starts/targets (crossing patrons, exit walks) are
/// clamped into the window before A* runs, so the route detours
/// around obstacles instead of cutting a straight line through
/// them; the true off-window target is appended as the final
/// waypoint. A `None` result for a clamped route falls back to a
/// direct line; a `None` result for an in-window target clears
/// `Movement.target` instead of walking through obstacles.
pub fn compute_path(
    mut commands: Commands,
    grid: Option<Res<NavGrid>>,
    mut query: Query<
        (Entity, &mut Movement, &Position, Option<&Path>),
        Without<crate::common::Despawning>,
    >,
) {
    let Some(grid) = grid else { return };
    for (entity, mut movement, pos, path) in query.iter_mut() {
        let Some(target) = movement.target else {
            continue;
        };
        // Already there: no path needed (arrival handling is the
        // movement systems' job).
        if Vec2::new(pos.x, pos.y).distance(target) <= 1.0 {
            continue;
        }
        // Replan when the stored path is empty or the entity is
        // stuck on its last waypoint without reaching the target:
        // the movement system pops a waypoint once it is within
        // 1.0px, so a waypoint a few pixels past the corner can
        // leave the entity short of the target with no waypoints
        // left to walk. Without this, the entity never moves
        // again because `path.target == target` skips replanning.
        let stuck = path.is_some_and(|p| {
            p.target == target
                && p.waypoints.is_empty()
                && Vec2::new(pos.x, pos.y).distance(target) > 1.0
        });
        if path.is_some_and(|p| p.target == target) && !stuck {
            continue;
        }
        // Clamp off-window endpoints into the grid so A* routes
        // around obstacles; the true target is appended last.
        // An off-window *target* (exit / crossing) is pinned to
        // the bottom-row edge cell (±624, -344): a walkable cell
        // south of the wall mesh, so A* routes through the
        // entrance gap and the final segment to the true target
        // stays south of the wall instead of cutting through it.
        // An off-window *start* keeps its y (it is already on the
        // sidewalk when off-window in the game).
        let start = (
            pos.x.clamp(-HALF_WIDTH + 1.0, HALF_WIDTH - 1.0),
            pos.y.clamp(-HALF_HEIGHT + 1.0, HALF_HEIGHT - 1.0),
        );
        let goal = if target.x < -HALF_WIDTH || target.x > HALF_WIDTH {
            (
                if target.x < -HALF_WIDTH {
                    -HALF_WIDTH + 16.0
                } else {
                    HALF_WIDTH - 16.0
                },
                -HALF_HEIGHT + 16.0,
            )
        } else {
            (target.x, target.y)
        };
        if start == goal {
            // Both endpoints outside on the same side: no route to
            // compute; the movement system walks the direct line.
            continue;
        }
        let off_window = start != (pos.x, pos.y) || goal != (target.x, target.y);
        // An off-window exit needs a corner waypoint east/west of
        // the south wall's end (±660) on the bottom row before the
        // true target: a straight diagonal from the pinned goal
        // (624, -344) to the target clips the wall's corner.
        let exit_corner = if target.x < -HALF_WIDTH || target.x > HALF_WIDTH {
            Some((
                if target.x < -HALF_WIDTH {
                    -HALF_WIDTH - 40.0
                } else {
                    HALF_WIDTH + 40.0
                },
                -HALF_HEIGHT + 16.0,
            ))
        } else {
            None
        };
        match find_path(&grid, start, goal) {
            Some(mut waypoints) => {
                if off_window {
                    if let Some(corner) = exit_corner {
                        waypoints.push(corner);
                    }
                    waypoints.push((target.x, target.y));
                }
                let waypoints: Vec<Vec2> = waypoints
                    .into_iter()
                    .map(|(x, y)| Vec2::new(x, y))
                    .collect();
                commands.entity(entity).insert(Path { target, waypoints });
            }
            None => {
                // A clamped route is unreachable: keep the target
                // for a direct-line fallback (crossing/exit walks).
                // An in-window target with no route is unreachable:
                // clear it rather than walking through obstacles.
                if !off_window {
                    movement.target = None;
                    if path.is_some() {
                        commands.entity(entity).remove::<Path>();
                    }
                }
            }
        }
    }
}

/// Idle movement is handled per character type: unattracted
/// patrons get an opposite-edge crossing target at spawn
/// (`patron_spawning_system`), and idle workers pick the farthest
/// useful station via `worker::systems::worker_idle_system`.
/// Both route through `compute_path` when the target is in-window.

/// Finds a 4-directional A* path from `start` to `goal` on `grid`.
/// Returns waypoints as world-space cell centers, with the exact `goal`
/// appended as the final waypoint. The start cell is treated as
/// walkable even if blocked (the character is already there).
/// The goal cell is allowed to be blocked (seats sit at the inflated
/// rect boundary) — only its neighbours must be walkable, so an
/// enclosed goal still returns `None`.
/// Returns `None` when the goal is outside the window or unreachable.
pub fn find_path(grid: &NavGrid, start: (f32, f32), goal: (f32, f32)) -> Option<Vec<(f32, f32)>> {
    let (start_cell, start_in) = NavGrid::world_to_grid(start);
    let (goal_cell, goal_in) = NavGrid::world_to_grid(goal);
    if !start_in || !goal_in {
        return None;
    }
    if start_cell == goal_cell {
        // Same cell: only "reached" when the goal point itself is
        // within the arrival tolerance. A goal a few pixels away
        // in the same cell (e.g. the register reached via the
        // entrance gap cell) would otherwise get a single
        // diagonal waypoint straight through the wall mesh.
        if Vec2::new(start.0, start.1).distance(Vec2::new(goal.0, goal.1)) <= 1.0 {
            return Some(vec![goal]);
        }
        return None;
    }

    let idx = |c: GridCoord| -> usize { (c.y + 11) as usize * COLS + (c.x + 20) as usize };
    let heuristic = |a: GridCoord, b: GridCoord| -> i32 { (a.x - b.x).abs() + (a.y - b.y).abs() };

    // g-score per cell; came_from maps a cell to its parent.
    let mut g_score: Vec<Option<i32>> = vec![None; COLS * ROWS];
    let mut came_from: Vec<Option<GridCoord>> = vec![None; COLS * ROWS];
    let mut open: std::collections::BinaryHeap<std::cmp::Reverse<(i32, GridCoord)>> =
        std::collections::BinaryHeap::new();

    g_score[idx(start_cell)] = Some(0);
    open.push(std::cmp::Reverse((
        heuristic(start_cell, goal_cell),
        start_cell,
    )));

    while let Some(std::cmp::Reverse((_, current))) = open.pop() {
        if current == goal_cell {
            // Reconstruct: walk parents back to the start, drop the
            // start cell, convert to world centers, append the goal.
            let mut cells = Vec::new();
            let mut node = current;
            while let Some(parent) = came_from[idx(node)] {
                cells.push(node);
                node = parent;
            }
            cells.reverse();
            let mut waypoints: Vec<(f32, f32)> =
                cells.into_iter().map(NavGrid::grid_to_world).collect();
            waypoints.push(goal);
            return Some(waypoints);
        }
        let current_g = g_score[idx(current)].unwrap();
        for neighbor in [
            GridCoord {
                x: current.x + 1,
                y: current.y,
            },
            GridCoord {
                x: current.x - 1,
                y: current.y,
            },
            GridCoord {
                x: current.x,
                y: current.y + 1,
            },
            GridCoord {
                x: current.x,
                y: current.y - 1,
            },
        ] {
            if neighbor == start_cell {
                continue;
            }
            if grid.is_blocked(neighbor) && neighbor != goal_cell {
                continue;
            }
            let tentative_g = current_g + 1;
            if g_score[idx(neighbor)].is_none() || tentative_g < g_score[idx(neighbor)].unwrap() {
                g_score[idx(neighbor)] = Some(tentative_g);
                came_from[idx(neighbor)] = Some(current);
                open.push(std::cmp::Reverse((
                    tentative_g + heuristic(neighbor, goal_cell),
                    neighbor,
                )));
            }
        }
    }
    None
}

/// Renders hatched dashes along each character's `Path` as 1px-wide
/// gray `Mesh2d` rectangles rotated to each segment's angle, at
/// z = -1. Rebuilds when the path changes (new target) and despawns
/// the hatch on arrival (path cleared). Patrons in `Idle` state
/// (crossing the screen) get no hatch.
pub fn hatch_render_system(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<ColorMaterial>>,
    hatch_query: Query<(Entity, &Hatch), With<Hatch>>,
    character_query: Query<(Entity, &Path), Without<Hatch>>,
    patron_query: Query<&crate::patron::Patron, Without<Hatch>>,
) {
    // Despawn hatches whose owner no longer has a Path (arrival, or
    // the character entity was despawned), or has become Idle.
    // Children despawn with the parent via ChildOf.
    let mut stale: Vec<Entity> = Vec::new();
    for (entity, hatch) in hatch_query.iter() {
        let owner_idle = patron_query
            .get(hatch.owner)
            .is_ok_and(|p| p.state == crate::patron::PatronState::Idle);
        if character_query.get(hatch.owner).is_err() || owner_idle {
            stale.push(entity);
        }
    }
    for entity in stale {
        commands.entity(entity).despawn();
    }

    let gray = Color::srgb(0.5, 0.5, 0.5);
    for (entity, path) in character_query.iter() {
        // Idle patrons (crossing the screen) get no hatch.
        if patron_query
            .get(entity)
            .is_ok_and(|p| p.state == crate::patron::PatronState::Idle)
        {
            continue;
        }
        // Existing hatch: rebuild only when the waypoints changed.
        let existing = hatch_query
            .iter()
            .find(|(_, h)| h.owner == entity)
            .map(|(e, h)| (e, h.waypoints.clone()));
        match existing {
            Some((_, waypoints)) if waypoints == path.waypoints => {}
            Some((hatch_entity, _)) => {
                commands.entity(hatch_entity).despawn();
                spawn_hatch(
                    &mut commands,
                    &mut mesh_assets,
                    &mut material_assets,
                    entity,
                    &path.waypoints,
                    gray,
                );
            }
            None => {
                spawn_hatch(
                    &mut commands,
                    &mut mesh_assets,
                    &mut material_assets,
                    entity,
                    &path.waypoints,
                    gray,
                );
            }
        }
    }
}

fn spawn_hatch(
    commands: &mut Commands,
    mesh_assets: &mut Assets<Mesh>,
    material_assets: &mut Assets<ColorMaterial>,
    owner: Entity,
    waypoints: &[Vec2],
    gray: Color,
) {
    // One hatch parent per character; dashes are children.
    let parent = commands
        .spawn((
            Hatch {
                owner,
                waypoints: waypoints.to_vec(),
            },
            Transform::from_xyz(0.0, 0.0, -1.0),
            Visibility::default(),
        ))
        .id();
    for segment in waypoints.windows(2) {
        let (a, b) = (segment[0], segment[1]);
        let len = a.distance(b);
        let angle = (b - a).y.atan2((b - a).x);
        // 8px dashes with 8px gaps along the segment.
        let mut d = 0.0;
        while d < len {
            let dash_len = 8.0f32.min(len - d);
            let offset = d + dash_len / 2.0;
            let center = a + (b - a) / len * offset;
            commands.entity(parent).with_children(|child| {
                child.spawn((
                    Mesh2d(mesh_assets.add(Rectangle::new(dash_len, 1.0))),
                    MeshMaterial2d(material_assets.add(gray)),
                    Transform::from_rotation(Quat::from_rotation_z(angle))
                        .with_translation(Vec3::new(center.x, center.y, -1.0)),
                ));
            });
            d += 16.0;
        }
    }
}
