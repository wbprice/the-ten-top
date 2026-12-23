# Specification: Employee Walks to Register

## Goal
When a patron starts ordering, an available employee walks to the register
and responds with an `OK` bubble when they arrive.

## Behavior
- WHEN a patron transitions to `Ordering` (in `patron_ordering_system`) THE
  SYSTEM SHALL assign the first available employee (no `Delivery`, `is_busy
  == false`, not already walking to the register) to the register: set
  `Movement.target` to the register's position and mark the employee as
  `Serving` (a `Serving` component carrying the patron's `Entity` and
  `Craving`).
- WHEN a `Serving` employee arrives at the register (within 1.0) THE SYSTEM
  SHALL spawn an `OK` speech bubble above that employee (craving icon +
  `OK`), remove `Serving`, and clear `Movement.target` so the employee waits
  at the register.
- WHEN the patron's order completes (patron moves to `Waiting`) THE SYSTEM
  SHALL release the `Serving` employee (if still serving) so they can take
  a delivery; if they have already arrived, the `OK` bubble already fired
  and only `Serving` is cleared.
- WHEN an employee is already busy with a delivery or returning home THE
  SYSTEM SHALL not assign them to the register; they wait until free, and
  then only if another order arrives while they are free.

## Edge Cases & Errors
- Multiple patrons ordering simultaneously: only the first available
  employee is assigned; others wait for a free employee.
- Employee already at the register when a new order starts: they are
  assigned immediately and the `OK` bubble fires on the next arrival check
  (within 1.0).
- Patron despawns while the employee is walking: `Serving` is removed on
  the next tick (patron no longer `Ordering`); the employee returns home
  only via the normal delivery/home paths (they stay at the register
  target until released).
- `OK` bubble fires exactly once per assignment (guarded by `Serving`
  removal on arrival).

## Out of Scope
- Employee movement toward the register for other reasons.
- Employees blocking the register from new patrons.
- OK bubble for any other conversation.

## Decisions (answered 2026-12-23)
1. "At the register" = the register's position `(0, 0)` (its `Position`).
2. Busy employees wait — no interruption of deliveries or home returns.
3. `OK` bubble fires only on arrival at the register.
