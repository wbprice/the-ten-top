# Specification: Table Entities

## Goal
Introduce table entities of various sizes (2–6 seats) that patrons can
sit at. A patron receiving food chooses either to eat at a table or
to take the food to go; tables are the destination for eat-in
`Dining` patrons and the physical structure of the restaurant floor.

## Behavior
- WHEN the game enters `LevelOne` THE SYSTEM SHALL spawn a set of
  tables (e.g. one 2-seat, one 4-seat, one 6-seat) at fixed positions
  in the bottom half of the screen, away from the register and spawners.
- WHEN a table is spawned THE SYSTEM SHALL attach a `Table` component
  with a `seats: usize` (2, 4, or 6) and a `seat_positions: Vec<Vec2>`
  listing each seat's position around the table.
- WHEN a table is rendered THE SYSTEM SHALL draw a placeholder
  rectangle whose width scales with seat count (56x64 for 2 seats,
  96x64 for 4, 144x64 for 6) so the seat row fits inside the table
  width; height is capped at 64px. Seats are spaced 56px apart
  center-to-center, leaving at least 24px between adjacent 32px
  seat circles.
- WHEN a patron is delivered food and transitions to `Dining` THE
  SYSTEM SHALL record a meal choice of either eat-in or take-to-go
  for that patron. The timing and mechanism of the choice (random at
  delivery, decided at ordering, or otherwise) are pending in
  Blocking Questions below.
- WHEN a patron's meal choice is eat-in THE SYSTEM SHALL assign them
  to a free seat on a table (the first free seat across all tables).
  The patron remains `Dining` (seated) until they transition to
  `Leaving`.
- WHEN a patron's meal choice is take-to-go THE SYSTEM SHALL skip
  seat assignment entirely, consume no seat, and transition them
  directly to `Leaving` (walking off) after delivery, exactly as
  the current `Dining` → `Leaving` walk-off does.

## Edge Cases & Errors
- If all seats are taken, an eat-in `Dining` patron keeps their
  current position (no seat assignment) until a seat frees up.
  Take-to-go patrons are never blocked by a full house.
- A take-to-go patron never holds a seat, even momentarily.
- A table's seat positions are fixed at spawn; they do not move.

## Out of Scope
- Patrons walking to a seat (movement target on seating — future
  behavior).
- Eating / hunger reduction at the table.
- Table reservation or party-size matching.
- Chair rendering.
- Interactive choice UI: patrons decide autonomously (mechanism
  pending in Blocking Questions). No player prompt or button.
- Take-to-go packaging / bag rendering.

## Decisions (answered 2026-12-23)
4. Eat-in / take-to-go choice: random per delivery (75/25 eat-in)
   in `worker_delivery_system`, recorded as `MealChoice` on the
   patron at the moment they transition to `Dining`.
5. Eat-in dwell: random 10–20 seconds seated, then `Leaving`.
   The timer starts only when the patron arrives at the seat
   (walking time excluded). Take-to-go leaves immediately (no
   dwell timer).
6. Visibility: take-to-go patrons show a bubble on delivery —
   reuse `SpeechBubble` with a new `SpeechKind::ToGo` ("🛍️" mark)
   spawned alongside the delivery, following the patron.

## Decisions (answered 2026-12-23)
1. Spawn one of each size: one 2-seat, one 4-seat, one 6-seat
   (12 seats total) at fixed positions in the bottom half, away
   from the register (0, 0) and the spawners (y = 200):
   (-160, -120), (0, -140), (160, -120).
2. Seat positions are computed around the table as two rows:
   seats split evenly between a top row and a bottom row, spaced
   56px apart in x (24px gap between 32px seat circles) and fixed
   48px from the table center in y (table half-height 32 + 16
   margin), independent of the table's dimensions. 2 seats: 1 top /
   1 bottom; 4: 2 / 2; 6: 3 / 3.
   Seat occupancy is derived from a `Seated { table, seat_index }`
   component on the patron — no `occupied` flag on `Table` to
   keep in sync. When a patron transitions `Dining` → `Leaving`,
   `Seated` is removed, freeing the seat.
3. Meal choice (2026-12-23, pending Blocking Questions): a
   `Dining` patron either eats in (seat assignment) or takes the
   food to go (no seat, direct `Leaving`). The choice is a
   per-patron decision made on delivery; its mechanism and the
   eat-in dwell time are still open below.
