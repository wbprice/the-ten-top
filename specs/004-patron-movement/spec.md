# Problem & Goal
Patrons need to move through the environment to simulate a living restaurant. This requires a continuous, infinite loop of patrons entering from the screen boundaries and traveling across the bottom half of the view, ensuring the scene remains dynamic without manual intervention.

# User Stories & Edge Cases
- **As a Player**, I want to see a steady stream of patrons moving past the restaurant to make the environment feel alive.
- **As a Developer**, I want patrons to wrap around the screen so that the population is maintained without complex spawning/despawning logic.
- **Edge Case**: What if a patron moves so fast they skip the boundary check? (Ensure boundary check is robust).
- **Edge Case**: How do we ensure patrons don't overlap too much? (Speed variation will mitigate this naturally).

# Acceptance Criteria
- [ ] **Movement Component**: `PatronMovement` component added to `Patron` entities.
    - `speed`: `f32` (individualized).
    - `direction`: `f32` (1.0 for right, -1.0 for left).
- [ ] **Looping Logic**:
    - Patrons that move past the left edge appear on the right.
    - Patrons that move past the right edge appear on the left.
    - Movement is restricted to the bottom half of the screen.
- [ ] **Continuous Spawning**:
    - `PatronSpawnerTimer` resource manages spawning frequency.
    - New patrons spawn at random intervals and randomized speeds.
- [ ] **Visual Consistency**:
    - Patrons maintain their vertical position (bottom half) while traversing.

# Resolved Decisions
- **Wrapping Method**: Instant teleportation (snap to opposite coordinate) rather than smooth fade-in/out for now.
- **Speed Range**: Individual speeds will be randomized between 50.0 and 150.0 units/sec.
- **Y-Axis**: Movement is strictly horizontal; `y` coordinate is set at spawn and remains constant during movement.
