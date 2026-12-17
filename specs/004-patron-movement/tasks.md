# Tasks

- [x] **Task 1: Components & Resources**
  - Add `PatronMovement` component to `src/entities.rs`.
  - Add `PatronSpawnerTimer` resource.
  - *Verification*: Compilation check.

- [x] **Task 2: Movement System**
  - Implement `patron_movement_system` in `src/systems.rs`.
  - Handle X-axis wrapping and Y-axis constraint.
  - *Verification*: Compilation check.

- [x] **Task 3: Spawning System**
  - Implement `patron_spawning_system` in `src/systems.rs`.
  - Implement randomized speed, direction, and position.
  - *Verification*: Compilation check.

- [x] **Task 4: Integration**
  - Add systems to `src/main.rs`.
  - Initialize `PatronSpawnerTimer` resource.
  - *Verification*: Compilation check.

- [x] **Task 5: Final Verification**
  - Verify compilation and system registration.
