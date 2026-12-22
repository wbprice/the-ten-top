# Specification: Worker Food Delivery

## Goal
A free worker picks up spawned food and delivers it to a waiting patron whose `FoodRequest` matches the food's craving. The food remains visible and travels with the worker until delivery, when the patron transitions to `Dining`.

## Behavior
- WHEN a `Food` entity exists at the spawner (position `(64, 0)`) AND a patron in the `WaitingQueue` has a `FoodRequest` matching the food's craving AND a worker with `is_busy == false` exists THE SYSTEM SHALL assign that worker to the delivery: `is_busy = true`, target = food position, and the worker moves toward the food.
- WHEN the assigned worker arrives at the food's position (within 1.0) THE SYSTEM SHALL mark the food as carried (a `Delivery` component on the worker records the food and patron entities) and set the worker's target to the patron's position; the food's `Position`/`Transform` are synced to the worker each frame while carried.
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
- `PatronMovement` was renamed to `Movement` (moved to `src/common/mod.rs`); the existing `patron_movement_system` already moves anything with `Movement` + `Position`, so workers get `Movement` and no new movement system is needed. Workers use `direction: 0.0` when unassigned so they stand still (no idle wandering).
- `is_busy` on `Worker` is the single flag for "assigned"; no new `WorkerState` enum yet.
- Pickup is tracked by a `Delivery { food, patron }` component on the worker, not Bevy parent-child; the system syncs the food's `Position`/`Transform` to the worker while carried, so it stays visible and follows. The food is despawned on delivery.
- Match is by craving equality only: `Food.craving == FoodRequest.craving`.
- Delivery is per-register: the worker serves the first `WaitingQueue` of the first `Register` found (single-register game today).

## Decisions (answered 2026-12-22)
1. Served patrons transition immediately to `Dining`; a future "walk to table" state will follow.
2. Workers move only when assigned; no idle wandering.
3. The food spawner keeps spawning randomly; mismatched food waits at the spawner.
