use crate::common::Role;
use crate::ingredient::IngredientKind;
use crate::patron::Craving;
use bevy::prelude::*;

pub mod systems;

#[derive(Component, Reflect, Clone, Debug)]
pub struct Worker {
    pub role: Role,
    pub is_busy: bool,
    pub home: Vec2,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Delivery {
    pub food: Entity,
    pub patron: Entity,
    pub carried: bool,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Cleaning {
    pub mess: Entity,
}

/// A worker placing a carried ingredient onto the plate (spec 044).
/// Inserted by `plate::systems::plate_place_system`; the worker
/// walks to the plate's front spot and `plate::Plate::place` runs
/// on arrival. Removed by the plate system on placement, and by
/// `day_close_workers_system` at day close. Gates every other task
/// assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Placing {
    pub plate: Entity,
    pub ingredient: Entity,
}

/// A worker exchanging a carried `Tomato` for a `SlicedTomato` at
/// the cutting board (spec 045). Inserted by
/// `cutting_board::systems::cutting_exchange_system`; the worker
/// walks to the board's front spot and the exchange runs on
/// arrival. Removed by the cutting-board system on exchange, and
/// by `day_close_workers_system` at day close. Gates every other
/// task assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Cutting {
    pub board: Entity,
    pub ingredient: Entity,
}

/// A worker exchanging a carried `Patty` for a `CookedPatty` at the
/// griddle (spec 046). Inserted by
/// `griddle::systems::griddle_exchange_system`; the worker walks to
/// the griddle's front spot and the exchange runs on arrival.
/// Removed by the griddle system on exchange, and by
/// `day_close_workers_system` at day close. Gates every other task
/// assignment the same way the other task components do.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Cooking {
    pub griddle: Entity,
    pub ingredient: Entity,
}

#[derive(Component, Reflect, Clone, Debug)]
pub struct Serving {
    pub patron: Entity,
    pub craving: Craving,
}

/// A worker carrying a pulled ingredient (spec 042). Inserted by
/// `cooler::systems::cooler_pull_system`; the ingredient's position
/// is synced to the carrier every frame by
/// `worker::systems::worker_carry_sync_system`. Removed at day close
/// (`day_close_workers_system`) — the ingredient entity itself is
/// despawned by `reset_scene_system`. The plate's `Placing` task
/// (spec 044) consumes the carry; the griddle backlog item resolves
/// the rest.
#[derive(Component, Reflect, Clone, Debug)]
pub struct Carrying {
    pub ingredient: Entity,
}

/// Steps in a single worker's hamburger order fulfillment
/// sequence (spec 052): pull each ingredient from the
/// cooler, process it where needed, place it on the
/// plate, then deliver the completed food.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum OrderStep {
    PullBun,
    PlaceBun,
    PullPatty,
    GrillPatty,
    PlacePatty,
    PullTomato,
    CutTomato,
    PlaceTomato,
    Deliver,
}

/// A worker fulfilling one waiting patron's hamburger
/// order end-to-end. One worker per order; one order per
/// worker. Inserted by `worker_order_assignment_system`;
/// removed on delivery or at day close.
#[derive(Component, Reflect, Clone, Debug)]
pub struct FulfillingOrder {
    pub patron: Entity,
    pub step: OrderStep,
}

/// The ingredient the current `Pull*` step needs, if any.
pub fn needed_ingredient(step: OrderStep) -> Option<IngredientKind> {
    match step {
        OrderStep::PullBun => Some(IngredientKind::Bun),
        OrderStep::PullPatty => Some(IngredientKind::Patty),
        OrderStep::PullTomato => Some(IngredientKind::Tomato),
        _ => None,
    }
}

/// The next step after completing `step`, if any.
pub fn next_step(step: OrderStep) -> Option<OrderStep> {
    match step {
        OrderStep::PullBun => Some(OrderStep::PlaceBun),
        OrderStep::PlaceBun => Some(OrderStep::PullPatty),
        OrderStep::PullPatty => Some(OrderStep::GrillPatty),
        OrderStep::GrillPatty => Some(OrderStep::PlacePatty),
        OrderStep::PlacePatty => Some(OrderStep::PullTomato),
        OrderStep::PullTomato => Some(OrderStep::CutTomato),
        OrderStep::CutTomato => Some(OrderStep::PlaceTomato),
        OrderStep::PlaceTomato => Some(OrderStep::Deliver),
        OrderStep::Deliver => None,
    }
}
