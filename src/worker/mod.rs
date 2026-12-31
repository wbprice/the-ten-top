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

/// Stages within a single ingredient task (spec 052, shared
/// queue): pull each ingredient from the cooler, process it
/// where needed, place it on the plate, then deliver. A
/// worker claims one ingredient task at a time, not a whole
/// order end-to-end.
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

/// A queued hamburger task in the shared task queue. One
/// task per ingredient (pull + process + place), plus
/// `Deliver` for the completed food. Any free worker may
/// claim a task; no worker owns a whole order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum TaskKind {
    PullBun,
    PullPatty,
    PullTomato,
    Deliver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub struct HamburgerTask {
    pub patron: Entity,
    pub kind: TaskKind,
}

/// The shared hamburger task queue: tasks for waiting
/// patrons, in the order they should be taken. Initialized
/// by `WorkerPlugin`; cleared on day close / reset.
#[derive(Resource, Reflect, Clone, Debug, Default)]
pub struct HamburgerTaskQueue {
    pub tasks: Vec<HamburgerTask>,
}

/// A worker's currently claimed task: the stage they are on
/// within that ingredient task. Inserted by
/// `worker_task_assignment_system`; removed when the task
/// completes (placement or delivery), or at day close.
#[derive(Component, Reflect, Clone, Debug)]
pub struct CurrentTask {
    pub patron: Entity,
    pub step: OrderStep,
}

/// The `TaskKind` for a task whose first stage is `step`.
pub fn task_kind_for_step(step: OrderStep) -> Option<TaskKind> {
    match step {
        OrderStep::PullBun | OrderStep::PlaceBun => Some(TaskKind::PullBun),
        OrderStep::PullPatty | OrderStep::GrillPatty | OrderStep::PlacePatty => {
            Some(TaskKind::PullPatty)
        }
        OrderStep::PullTomato | OrderStep::CutTomato | OrderStep::PlaceTomato => {
            Some(TaskKind::PullTomato)
        }
        OrderStep::Deliver => Some(TaskKind::Deliver),
    }
}

/// The next queued task after completing a placement stage.
/// `Pull*` stages are inside a claimed task and never enqueue;
/// only `Place*` stages complete a task. `PlaceTomato` always
/// matches (plate reservation guarantees the three ingredients),
/// so the placing worker delivers directly instead of queuing
/// a `Deliver` task.
pub fn next_task_kind_for_step(step: OrderStep) -> Option<TaskKind> {
    match step {
        OrderStep::PlaceBun => Some(TaskKind::PullPatty),
        OrderStep::PlacePatty => Some(TaskKind::PullTomato),
        _ => None,
    }
}

/// Enqueues `kind` for `patron` unless a task of that kind
/// for that patron is already queued. Claimed tasks are not
/// in the queue, so callers must also check workers before
/// enqueuing when a duplicate would be harmful.
pub fn enqueue_task(queue: &mut HamburgerTaskQueue, patron: Entity, kind: TaskKind) {
    if queue
        .tasks
        .iter()
        .any(|t| t.patron == patron && t.kind == kind)
    {
        return;
    }
    queue.tasks.push(HamburgerTask { patron, kind });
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
