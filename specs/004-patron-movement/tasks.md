# Tasks

- [ ] **Task 1: Components & Resources**
  - Add `PatronMovement` struct to `src/entities.rs`.
  - Add `PatronSpawnerTimer` resource.
  - *Verification*: Compilation check.

- [ ] **Task 2: Movement System**
  - Implement `patron_movement_system` in `src/entities.rs` (or a new module if preferred).
  - Handle X-axis wrapping and Y-axis constraint (bottom half).
  - *Verification*: Visual check of movement and wrapping.

- [ ] **Task 3: Spawning System**
  - Implement `patron_spawning_system`.
  - Implement randomized speed, direction, and position.
  - *Verification*: Visual check of continuous, varied patron flow.

- [ ] **Task 4: Integration**
  - Add systems to the Bevy app in `src/main.rs`.
  - *Verification*: Ensure game runs and patrons appear.

- [ ] **Task 5: Final Verification**
  - Confirm patrons stay in the bottom half.
  - Confirm patrons wrap around edges.
  - Confirm speeds are distinct.
