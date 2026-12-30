# Specification: Worker Order Fulfillment (Hamburger)

**Slug:** `052-worker-order-flow`

## Goal
Stop workers wandering to stations and randomly picking up
ingredients. One worker fulfills one waiting patron's
hamburger order end-to-end, in sequence: cooler → plate
(bun), cooler → griddle → plate (patty), cooler → cutting
board → plate (tomato), then delivery.

## Behavior
- WHEN a patron is in the `WaitingQueue` with a `FoodRequest`
  for `Craving::Hamburger` AND a free worker (no task
  component, not `is_busy`) is available THE SYSTEM SHALL
  assign that worker a single order via a new
  `FulfillingOrder { patron, step }` component (one worker
  per order, one order per worker), set `is_busy`, and
  target the cooler's front spot.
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
- WHEN the order's worker is free of task components and
  the plate-spawned food exists THE SYSTEM SHALL assign
  the delivery of that food to the same worker (gated by
  `FulfillingOrder` stage `Deliver` and matching patron),
  not to any idle worker.
- WHEN delivery completes THE SYSTEM SHALL remove
  `FulfillingOrder`, free the worker, and return them home.
- WHEN a worker is idle (no order, no task) THE SYSTEM
  SHALL NOT wander to work stations; they stay at / return
  to home.

## Edge Cases & Errors
- Needed ingredient out of stock in the cooler: the worker
  stalls at the cooler front; no other kind is pulled and
  the order is not abandoned (patron patience walk-off
  still applies).
- Patron leaves the waiting queue (patience walk-off) or
  day closes while an order is in flight: `FulfillingOrder`
  is removed and the worker is freed (existing
  `day_close_workers_system` behavior extended).
- Plate is full when a placement would occur: placement is
  cancelled and the worker returns home, keeping their
  order state intact for retry.
- Multiple waiting patrons / workers: one order per worker
  per pass; the first waiting patron and first free worker
  are assigned.
- `Cheeseburger` and non-hamburger cravings are not
  assigned by this system.

## Out of Scope
- Cheeseburger and other recipes; multi-ingredient orders
  beyond the hamburger recipe.
- Multiple workers collaborating on one order.
- Money/income changes on fulfillment (existing delivery
  behavior unchanged).
- Removing the `worker_idle_system` home-return rule for
  non-order tasks (cleaning, take-out, serving).

## Testability
New headless `tests/worker_order.rs` (harness, no window,
no RNG, fixed `Time`): spawn one worker, one cooler,
plate, griddle, cutting board, and a waiting patron with
a hamburger `FoodRequest`; step systems and assert:

1. **Assignment** — free worker gets `FulfillingOrder`
   and targets the cooler front; second worker does not
   claim the same patron.
2. **Cooler pull by step** — stock `[Patty, Bun, Tomato]`
   pulls a Bun first (not first-stocked Patty).
3. **Sequence** — driving each stage (cooler front →
   plate, cooler → griddle → plate, cooler → cutting
   board → plate) ends with a hamburger `Food` spawned
   at the plate.
4. **Delivery by same worker** — only the order worker
   picks up the plate-spawned food and delivers it.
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
