# Architecture & Files Touched
- `src/entities.rs`: Add `PatronMovement` and `PatronSpawnerTimer`.
- `src/main.rs`: Register movement and spawning systems.

# Data / Schema / Contract Changes
- Add `PatronMovement` component: `speed` and `direction`.
- Add `PatronSpawnerTimer` resource.

# Failure Modes & Security/Observability
- **High Speed**: Ensure boundary wrapping handles extreme speeds without visual artifacts.
- **Spawning Lag**: Monitor if many patrons being spawned at once impacts frame time.
- **Log**: Log when a new patron is spawned for debugging.

# Verification Plan
- [ ] **Visual Check**: Verify patrons move horizontally on the bottom half of the screen and wrap around.
- [ ] **Speed Variance**: Verify patrons move at different speeds.
- [ ] **Boundary Test**: Verify no patrons get stuck or vanish at screen edges.
