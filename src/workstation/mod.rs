use crate::common::Dimensions;
use bevy::prelude::*;

/// Registers the work-station domain: the `WorkStation` component and
/// its cardinal-facing `WorkStationSide`. Work stations exchange a raw
/// ingredient for a processed ingredient (spec 043); the concrete
/// exchange systems (cutting board, griddle, plate) land with backlog
/// items 044/045 and gate interaction on `is_in_front`.
pub struct WorkStationPlugin;

impl Plugin for WorkStationPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<WorkStation>()
            .register_type::<WorkStationSide>();
    }
}

/// The cardinal direction a work station is used from. A station is
/// accessible from exactly one cardinal direction; access from a
/// diagonal or the station's back is impossible by construction
/// (spec 043, decision 2). Multi-side stations (usable from two
/// cardinal directions) are deferred until a spec needs them.
#[derive(Reflect, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkStationSide {
    North,
    South,
    East,
    West,
}

/// Marks an entity as a work station: a place where a worker exchanges
/// a raw ingredient for a processed ingredient. A work station is
/// accessible from exactly one cardinal direction (`side`): a worker
/// is "in front of" it when within 32px of the facing edge and on the
/// facing side of that edge (see `is_in_front`). Stations carry
/// `Position` + `Dimensions` alongside this component.
#[derive(Component, Reflect, Clone, Debug)]
pub struct WorkStation {
    pub side: WorkStationSide,
}

/// Access distance bound (spec 043): "in front of" a work station means
/// within 32px of its facing edge. Matches the cooler's pull band
/// (spec 042) and the idle standing spot (32px beyond the edge), so an
/// idle worker that arrives at its station spot always qualifies.
const IN_FRONT_MAX_DIST: f32 = 32.0;

/// Distance from a point to the station's facing edge segment: the
/// horizontal segment at `y ∓ height/2` (South/North) or the vertical
/// segment at `x ± width/2` (East/West), spanning the station's extent
/// on the other axis. A point whose free coordinate lies within the
/// span projects straight onto the edge; otherwise the nearest
/// endpoint is used. Generalizes spec 042's cooler-local formula.
fn dist_to_facing_edge(
    p: Vec2,
    station_pos: Vec2,
    dims: &Dimensions,
    side: WorkStationSide,
) -> f32 {
    let half_w = dims.width / 2.0;
    let half_h = dims.height / 2.0;
    match side {
        WorkStationSide::South => {
            let edge_y = station_pos.y - half_h;
            let nearest_x = p.x.clamp(station_pos.x - half_w, station_pos.x + half_w);
            p.distance(Vec2::new(nearest_x, edge_y))
        }
        WorkStationSide::North => {
            let edge_y = station_pos.y + half_h;
            let nearest_x = p.x.clamp(station_pos.x - half_w, station_pos.x + half_w);
            p.distance(Vec2::new(nearest_x, edge_y))
        }
        WorkStationSide::East => {
            let edge_x = station_pos.x + half_w;
            let nearest_y = p.y.clamp(station_pos.y - half_h, station_pos.y + half_h);
            p.distance(Vec2::new(edge_x, nearest_y))
        }
        WorkStationSide::West => {
            let edge_x = station_pos.x - half_w;
            let nearest_y = p.y.clamp(station_pos.y - half_h, station_pos.y + half_h);
            p.distance(Vec2::new(edge_x, nearest_y))
        }
    }
}

/// True when the worker lies beyond the facing edge line: the station
/// is accessible from a cardinal direction only, so a worker on the
/// wrong side (inside or above the station, or behind it) is never in
/// front — even within 32px (spec 043, decision 3).
fn is_beyond_facing_edge(
    p: Vec2,
    station_pos: Vec2,
    dims: &Dimensions,
    side: WorkStationSide,
) -> bool {
    let half_w = dims.width / 2.0;
    let half_h = dims.height / 2.0;
    match side {
        WorkStationSide::South => p.y <= station_pos.y - half_h,
        WorkStationSide::North => p.y >= station_pos.y + half_h,
        WorkStationSide::East => p.x >= station_pos.x + half_w,
        WorkStationSide::West => p.x <= station_pos.x - half_w,
    }
}

/// The standing spot 32px beyond the station's facing edge along the
/// facing normal: an idle worker that arrives here is always in front.
pub fn station_front_spot(pos: Vec2, dims: &Dimensions, side: WorkStationSide) -> Vec2 {
    let half_w = dims.width / 2.0;
    let half_h = dims.height / 2.0;
    match side {
        WorkStationSide::South => Vec2::new(pos.x, pos.y - half_h - IN_FRONT_MAX_DIST),
        WorkStationSide::North => Vec2::new(pos.x, pos.y + half_h + IN_FRONT_MAX_DIST),
        WorkStationSide::East => Vec2::new(pos.x + half_w + IN_FRONT_MAX_DIST, pos.y),
        WorkStationSide::West => Vec2::new(pos.x - half_w - IN_FRONT_MAX_DIST, pos.y),
    }
}

/// True when the worker is "in front of" the work station: within
/// `IN_FRONT_MAX_DIST` of the facing edge AND on the facing side of
/// that edge line.
pub fn is_in_front(
    worker_pos: Vec2,
    station_pos: Vec2,
    dims: &Dimensions,
    side: WorkStationSide,
) -> bool {
    dist_to_facing_edge(worker_pos, station_pos, dims, side) <= IN_FRONT_MAX_DIST
        && is_beyond_facing_edge(worker_pos, station_pos, dims, side)
}
