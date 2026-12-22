# Specification: Walk Off After Eating

## Goal
After a worker delivers food, the patron walks off screen and is despawned. The worker and the delivered food item are also despawned per the backlog item.

## Behavior
- WHEN a patron's state becomes `Dining` (via `worker_delivery_system`) THE SYSTEM SHALL transition them to `Leaving` and give them a movement target outside the window (e.g. `x = half_width + 100`), so they walk off the right edge of the screen.
- WHEN a `Leaving` patron's position passes the window edge (x > half_width + 32) THE SYSTEM SHALL mark them with `Despawning` so `name_cleanup_system` returns their name and despawns them.
- WHEN a patron is despawned THE SYSTEM SHALL remove any remaining `FoodRequest`/`OrderTimer`/`Delivery`-related state and return the name to the `NamePool` (via existing `name_cleanup_system`).
- WHEN a worker delivers food and the patron enters `Dining` THE SYSTEM SHALL despawn the worker (per backlog item: "The worker and food item are despawned"). The food item is already despawned on delivery by `worker_delivery_system`.
- WHEN a patron is `Leaving` THE SYSTEM SHALL not change their state back to `Idle`/`Queuing` (attraction, hunger, and queue systems already skip non-`Idle`/`Queuing` states).

## Edge Cases & Errors
- A `Leaving` patron with an active `OrderTimer`: the timer is removed when state changes from `Ordering` (already handled by `order_timer_system`).
- A `Leaving` patron still in a `RegisterQueue`/`WaitingQueue`: removed from the queue on delivery (waiting) or on transition to `Leaving` (defensive — waiting queue removal already happens in `worker_delivery_system`).
- A worker assigned to a patron who despawns before delivery: the `Delivery` cancel path already resets `is_busy` and leaves the food at the spawner; the worker is not despawned in that case (only on successful delivery).
- Multiple patrons leaving simultaneously: each is handled independently; no ordering guarantee.
- The patron spawner cap (12 patrons) counts all `Patron` entities, including `Leaving` ones — they despawn quickly, so the cap is not a problem.

## Out of Scope
- "Walk to table" state between `Dining` and `Leaving` (future, per 018 decision 1).
- Worker respawning after despawn — workers are gone once they deliver (literal backlog item). If workers need to respawn, that is a separate backlog item.
- Patron walking off the left edge or vertically — right edge only (simple).
- Money counter on delivery.

## Design Decisions
- Use the existing `Leaving` state (already defined in `PatronState`, grey bubble color already set).
- Reuse `Movement` + `patron_movement_system`: set `Movement.target` to a point beyond the right edge; the existing movement system walks toward it (no wrap-around while a target exists).
- Despawn via the existing `Despawning` + `name_cleanup_system` pattern (returns name to pool, then despawns) — no new despawn system.
- Worker despawn on delivery: literal backlog item. The worker entity is despawned when `worker_delivery_system` completes a delivery (after setting `is_busy = false`).

## Blocking Questions
1. Should the worker despawn on delivery (literal backlog: "The worker and food item are despawned"), or should the worker stay and be reusable? If the worker despawns, the game has 2 workers total and will run out after 2 deliveries.
2. Should the patron walk off the right edge only, or exit in the direction they entered (left/right)?
3. Should the patron despawn immediately on `Dining` → `Leaving` transition, or walk off and despawn only when past the edge?
