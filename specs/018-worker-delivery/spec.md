# Specification: Worker Food Delivery

## Goal
A free worker picks up spawned food and delivers it to a waiting patron whose `FoodRequest` matches the food's craving. The food remains visible and travels with the worker until delivery, when the patron transitions to `Dining`.

## Behavior
- WHEN a `Food` entity exists at the spawner (position `(64, 0)`) AND a patron in the `WaitingQueue` has a `FoodRequest` matching the food's craving AND a worker with `is_busy == false` exists THE SYSTEM SHALL assign that worker to the delivery: `is_busy = true`, target = food position, and the worker moves toward the food.
- WHEN the assigned worker arrives at the food's position (within 1.0) THE SYSTEM SHALL attach the food entity as a child of the worker (food position follows the worker; food is visible while carried) and set the worker's target to the patron's position.
- WHEN the carrying worker arrives at the patron's position (within 1.0) THE SYSTEM SHALL remove the patron from the `WaitingQueue`, set the patron's state to `Dining`, clear the patron's `FoodRequest`, despawn the food entity, and set `is_busy = false` on the worker.
- WHEN no `Food` exists, no worker is free, or no waiting patron's request matches the food's craving THE SYSTEM SHALL leave the food at the spawner and leave all workers idle.
- WHEN the worker is already carrying food THE SYSTEM SHALL not pick up a second food entity (one delivery at a time per worker).

## Edge Cases & Errors
- Multiple waiting patrons request the same craving: the first in the `WaitingQueue` wins; the others wait for a subsequent matching food.
- Multiple free workers: the first in entity order is assigned.
- A patron in `Waiting` whose `FoodRequest` was removed (e.g., state changed elsewhere): skipped — no match.
- A worker assigned to a patron who leaves the waiting queue before arrival: the delivery is cancelled, food is returned to the spawner, and `is_busy` resets to `false`.
- No patron waiting at all: workers remain idle; food remains at the spawner.

## Out of Scope
- The patron walking off / despawning after `Dining` (backlog item 3, separate spec).
- The money counter (backlog item 4, separate spec).
- The food spawner spawning food to match a specific request (it still spawns randomly from register cravings).
- Worker pathfinding / collision.
- Worker idle wandering or animation.

## Design Decisions
- Reuse `PatronMovement` for the worker (speed/direction/target), so the existing movement model applies; a new `worker_movement_system` drives `Position`/`Transform` the same way `patron_movement_system` does.
- `is_busy` on `Worker` is the single flag for "assigned"; no new `WorkerState` enum yet.
- The food is attached as a child of the worker on pickup (Bevy parent-child), so it visually travels with the worker and is despawned on delivery.
- Match is by craving equality only: `Food.craving == FoodRequest.craving`.
- Delivery is per-register: the worker serves the first `WaitingQueue` of the first `Register` found (single-register game today).

## Blocking Questions
1. When a patron is served, should they transition straight to `Dining` (and stay there, since the despawn-on-walk-off item is separate), or should delivery just remove them from the waiting queue and leave them in `Waiting`?
2. Should the worker move only when assigned, or should free workers idle-wander / return to a home position between deliveries?
3. Should the food spawner be changed to spawn food matching a waiting patron's request (so a delivery is always possible), or keep random spawning and accept that mismatched food sits at the spawner?
