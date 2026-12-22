# Specification: Worker Return Home

## Goal
After a worker delivers food (or a delivery is cancelled), the worker walks
back to their starting position and stands there until the next assignment.

## Behavior
- WHEN a worker is spawned THE SYSTEM SHALL record their spawn position as
  `Worker.home` (`Vec2`), so each worker returns to their own starting spot.
- WHEN a worker delivers food (or a delivery is cancelled) THE SYSTEM SHALL
  set `Movement.target` to `home` and keep `is_busy = true` while travelling
  home, so the worker is not reassigned mid-return. On arrival (within 1.0)
  the worker clears `Movement.target` and sets `is_busy = false`.
- WHEN a worker is returning home THE SYSTEM SHALL not assign a new delivery
  to them (guarded by `is_busy`); once home, they can be assigned as before.

## Edge Cases & Errors
- Returning home with `direction: 0.0` (workers never wander) — arrival is
  detected by distance to `home`, then the target is cleared and the worker
  stands still; no wrap-around, no idle drift.
- A delivery cancelled before pickup (food still at spawner) also sends the
  worker home; the food is left in place as before.

## Out of Scope
- Workers wandering or idling away from home.
- Home positions beyond the two spawn points in `spawn_initial_scene`.
- Money counter, speech bubbles.

## Design Decisions
- Add `home: Vec2` to `Worker` (set at spawn from the same `x`/`y` used for
  `Position`/`Transform`); no separate component or resource.
- Reuse `Movement.target` + `patron_movement_system` (already moves workers);
  no new movement system. Arrival check lives in `worker_delivery_system`'s
  no-`Delivery` branch, before the assignment search.
