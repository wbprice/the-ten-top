# Specification: Entity Name Pool

## Overview
Currently, entity names (patrons and workers) are generated using simple, repetitive patterns like "Patron 0" or "Worker 1". This feature introduces a randomized pool of diverse, human-like given names to enhance immersion.

## Requirements

### 1. Name Pool Composition
A collection of approximately 24 unique given names must be maintained. The distribution of names must follow these constraints:
- **Primary Group (~70%)**: Common American given names (e.g., James, Emma, Liam, Olivia).
- **Diverse Group (~30%)**: Names from Japanese, Arabic, Hebrew, or Indian origins (e.g., Yuki, Zaid, Ari, Ananya).

### 2. Uniqueness and Randomization
- **Uniqueness**: Within a single game session, no two active entities (patrons or workers) should share the same name.
- **Randomization**: Names must be assigned randomly from the pool upon entity spawning.
- **Exhaustion Strategy**: If the pool is exhausted (unlikely with ~24 names and small entity counts, but required for robustness), the system should wrap around or prioritize reusing names that are not currently active.

## Technical Implementation

### Data Model
- A new `Resource` named `NamePool` will be added to the Bevy ECS.
- `NamePool` will contain:
    - `available_names`: A `Vec<String>` of names currently not in use.
    - `active_names`: A `HashSet<String>` tracking names currently assigned to entities.

### System Workflow
1. **Initialization**: On `Startup`, the `NamePool` resource is initialized with the predefined list of ~24 names.
2. **Assignment**:
    - When a `Patron` or `Worker` is spawned, the spawning system requests a name from the `NamePool`.
    - The `NamePool` returns a unique name and moves it from `available_names` to `active_names`.
3. **Cleanup**:
    - A system must monitor entity destruction (e.g., when a patron leaves the screen).
    - When an entity is despawned, its name must be returned from `active_names` back to `available_names` to allow reuse.

## Acceptance Criteria
- [ ] Entities spawn with names from the specified cultural distribution.
- [ ] No two entities on screen share a name at any given time.
- [ ] Names are correctly recycled when entities are despawned.
- [ ] The system is performance-conscious and does not cause frame drops during spawning.
