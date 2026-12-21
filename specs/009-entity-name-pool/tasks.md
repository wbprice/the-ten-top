# Tasks: Entity Name Pool

## Implementation Tasks

### Task 1: Define Name Pool Data Structures
- [ ] Create `NamePool` resource in `src/common/mod.rs` or a new `src/name_pool.rs`.
- [ ] Populate `NamePool` with ~24 names following the 70/30 cultural distribution.
- [ ] Implement methods for `NamePool` to `get_unique_name()` and `return_name(name: String)`.

### Task 2: Integrate with Spawning Systems
- [ ] Update `patron_spawning_system` in `src/patron/systems.rs` to request names from `NamePool`.
- [ ] Update `spawn_initial_scene` in `src/main.rs` to request names from `NamePool`.

### Task 3: Implement Name Cleanup
- [ ] Create a system to detect despawned entities and return their names to the `NamePool`.
- [ ] Register the cleanup system in `src/main.rs`.

## Verification Tasks
- [ ] Verify name distribution (roughly 7/3 ratio) via manual check/logs.
- [ ] Verify uniqueness by running the game and checking for name collisions.
- [ ] Verify name recycling by observing entities spawning and despawning over time.
