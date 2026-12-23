# Specification: Messes and Cleaning

## Goal
Patrons who finish eating sometimes leave a mess at their seat. A
free worker walks to the mess, cleans it, and the mess is removed.

## Behavior
- WHEN a patron finishes eating (Dining -> Leaving) at a seated
  table THE SYSTEM SHALL spawn a `Mess` entity at the table's center
  with probability decided below, rendered as a small placeholder
  mesh (e.g. a 16x16 brown square).
- WHEN a worker is free (not `is_busy`, no `Delivery`/`Serving`,
  not already cleaning) THE SYSTEM SHALL assign them to the oldest
  unclaimed mess: set `is_busy`, set `Movement.target` to the mess
  position, and mark the mess as claimed.
- WHEN a cleaning worker reaches the mess (distance <= 1.0) THE
  SYSTEM SHALL despawn the mess, clear `is_busy`, and send the
  worker home (same return-home pattern as delivery).
- WHEN a worker is assigned to a mess THE SYSTEM SHALL mark it
  claimed so no second worker is sent to the same mess.

## Edge Cases & Errors
- A mess spawned at a seat that is then reused: the mess is an
  independent entity at the table's center; the seat is free for the
  next patron immediately. Cleaning does not block the seat.
- A worker cleaning a mess that was already cleaned (despawned):
  the assignment is cancelled (worker returns home, `is_busy`
  cleared on arrival).
- No free workers: messes wait unclaimed until a worker frees up.
- Mess spawn probability and mesh size are decided below.

## Out of Scope
- Trash cans / taking trash out (separate spec, 033).
- Messes from take-to-go patrons or non-seated patrons.
- Money penalty or reputation for uncleaned messes.
- Cleaning time / worker animation.
- Multiple messes per seat.

## Decisions (answered 2026-12-23)
1. Spawn chance: 30% — a seated patron leaves a mess on leaving.
2. Cleaning priority: oldest mess first (FIFO).
3. Mess rendering: 16x16 brown square placeholder at the table's center.
