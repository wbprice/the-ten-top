# Specification: Worker Order Fulfillment (Hamburger)

**Slug:** `052-worker-order-flow`

## Goal
Stop workers wandering to stations and randomly picking up
ingredients. Hamburger tasks go into a shared queue: any
free worker claims the first task, not a single worker
owning a whole order end-to-end. Tasks are per-ingredient
(cooler → plate bun, cooler → griddle → plate patty,
cooler → cutting board → plate tomato), then delivery.

## Behavior
- WHEN a patron is in the `WaitingQueue` with a `FoodRequest`
  for `Craving::Hamburger` AND no task for that patron is
  queued or claimed THE SYSTEM SHALL enqueue a `PullBun`
  task in the shared `HamburgerTaskQueue`. Any free worker
  (no task component, not `is_busy`) may claim the first
  queued task via `worker_task_assignment_system`, set
  `is_busy`, and target its station (cooler for pulls,
  plate for delivery).
- WHEN the worker is in front of the cooler THE SYSTEM
  SHALL pull only the ingredient the worker's current step
  needs (Bun, then Patty, then Tomato) — never the first
  stocked kind — and advance to the matching placement
  step.
- WHEN a worker carrying a Bun is in front of the plate
  THE SYSTEM SHALL place it on the plate and advance to
  pulling a Patty.
- WHEN a worker carrying a Patty is in front of the
  griddle THE SYSTEM SHALL exchange it for a `CookedPatty`
  and advance to placing it.
- WHEN a worker carrying a `CookedPatty` is in front of
  the plate THE SYSTEM SHALL place it and advance to
  pulling a Tomato.
- WHEN a worker carrying a Tomato is in front of the
  cutting board THE SYSTEM SHALL exchange it for a
  `SlicedTomato` and advance to placing it.
- WHEN a worker carrying a `SlicedTomato` is in front of
  the plate THE SYSTEM SHALL place it; the existing plate
  recipe match then spawns the hamburger `Food`.
- WHEN the plate match spawns food THE SYSTEM SHALL give
  `Delivery` directly to the placing worker (who is
  already in front of the plate) and target the food.
  Free workers must not claim food for a patron whose
  `Deliver` is already claimed. The plate is reserved
  for one patron at a time (see `Plate::owner`).
- WHEN delivery completes THE SYSTEM SHALL remove the
  worker's `CurrentTask`, free the worker, and return
  them home. No worker owns a whole order; tasks are
  shared.
- WHEN a worker is idle (no task) THE SYSTEM SHALL NOT
  wander to work stations; they stay at / return to home.

## Edge Cases & Errors
- Needed ingredient out of stock in the cooler: the worker
  stalls at the cooler front; no other kind is pulled and
  the order is not abandoned (patron patience walk-off
  still applies).
- Patron leaves the waiting queue (patience walk-off) or
  day closes while a task is in flight: `CurrentTask` is
  removed and the worker is freed (existing
  `day_close_workers_system` behavior extended); the task
  queue is cleared.
- Plate is full when a placement would occur: placement is
  cancelled and the worker returns home, keeping their
  order state intact for retry.
- Multiple waiting patrons / workers: every free worker
  claims a queued task in one pass; tasks are FIFO and
  never duplicated for a patron.
- `Cheeseburger` and non-hamburger cravings are not
  assigned by this system.

## Out of Scope
- Cheeseburger and other recipes; multi-ingredient orders
  beyond the hamburger recipe.
- (Removed: multiple workers collaborating on one order is
  now the design — shared queue.)
- Money/income changes on fulfillment (existing delivery
  behavior unchanged).
- Removing the `worker_idle_system` home-return rule for
  non-order tasks (cleaning, take-out, serving).

## Testability
New headless `tests/worker_order.rs` (harness, no window,
no RNG, fixed `Time`): spawn one worker, one cooler,
plate, griddle, cutting board, and a waiting patron with
a hamburger `FoodRequest`; step systems and assert:

1. **Assignment** — free worker gets a `CurrentTask`
   (`PullBun`) and targets the cooler front; second worker
   does not claim the same patron.
2. **Cooler pull by step** — stock `[Patty, Bun, Tomato]`
   pulls a Bun first (not first-stocked Patty).
3. **Sequence** — driving each stage (cooler front →
   plate, cooler → griddle → plate, cooler → cutting
   board → plate) ends with a hamburger `Food` spawned
   at the plate.
4. **Delivery by placing worker** — the worker who places
   the final ingredient delivers the plate-spawned food
   directly; no separate `Deliver` task is queued.
5. **No wandering** — idle worker with no order targets
   home, not a station front.

Existing tests pinning the old behavior
(`tests/cooler.rs` idle-to-cooler, `tests/worker_delivery.rs`,
`tests/nav.rs`, `tests/workstation.rs`) are updated to the
new contracts, not re-pinned.

## Blocking Questions
1. **One worker end-to-end** (proposed) vs multiple
   workers each doing one step? Backlog says "the worker"
   (singular) — confirm single-worker.
2. **Out-of-stock needed ingredient**: stall at the cooler
   (proposed) vs abandon the order? Patron patience
   already handles walk-off.
3. **Delivery by the same worker** (proposed) vs any free
   worker once food spawns?
