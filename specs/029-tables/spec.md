# Specification: Table Entities

## Goal
Introduce table entities of various sizes (2–6 seats) that patrons can
sit at. Tables are the destination for the `Dining` state and the
physical structure of the restaurant floor.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn a set of
  tables (e.g. one 2-seat, one 4-seat, one 6-seat) at fixed positions
  in the bottom half of the screen, away from the register and spawners.
- WHEN a table is spawned THE SYSTEM SHALL attach a `Table` component
  with a `seats: usize` (2, 4, or 6) and a `seat_positions: Vec<Vec2>`
  listing each seat's position around the table.
- WHEN a table is rendered THE SYSTEM SHALL draw a placeholder
  rectangle whose size scales with seat count (e.g. 48x48 for 2 seats,
  64x64 for 4, 80x80 for 6).
- WHEN a patron transitions to `Dining` THE SYSTEM SHALL assign them
  to a free seat on a table (the first free seat across all tables).

## Edge Cases & Errors
- If all seats are taken, a `Dining` patron keeps their current
  position (no seat assignment) until a seat frees up.
- A table's seat positions are fixed at spawn; they do not move.

## Out of Scope
- Patrons walking to a seat (movement target on seating — future
  behavior).
- Eating / hunger reduction at the table.
- Table reservation or party-size matching.
- Chair rendering.

## Blocking Questions
1. How many tables to spawn in LevelOne? Options: (a) one of each
   size (2, 4, 6) — 12 seats total; (b) a fixed set of your choice
   (specify sizes).
2. Should seat positions be computed around the table (e.g. two rows
   of seats) or simply a horizontal row of seats?
