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
- WHEN a Dining eat-in patron is seeking a seat THE SYSTEM SHALL
  NOT assign them to a table that has a `Mess` entity at its
  position; the patron remains unseated and is reconsidered each
  frame until the mess is cleaned or another table is free.
- A mess blocks its table from the moment it spawns until it is
  despawned by a cleaning worker, whether or not it is claimed.

## Edge Cases & Errors
- A mess spawned at a seat that is then reused: the mess is an
  independent entity at the table's center; the seat is freed
  immediately, but the table is blocked from seating until the
  mess is cleaned (see Behavior above).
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
3. Mess rendering: 16x16 yellow square placeholder at the table's
   center, at `Transform` z=1.0 so it draws above the table (z=0.0).
   (Originally brown `0.45,0.30,0.15`, nearly indistinguishable
   from the table's `0.50,0.35,0.20`; yellow contrasts with the table.)
   A `DEBUG` log line is printed when a mess is created.
4. Messy-table seating: the whole table is blocked while a mess is
   present (mess is at the table center, so it is not per-seat);
   the patron waits unseated, as when all tables are full.
