# Problem & Goal
Define the core data models for actors in the restaurant environment. We need to distinguish between restaurant staff (Workers) and customers (Patrons) while sharing common physical properties like position and dimensions.

# User Stories & Edge Cases
- As a developer, I want a unified way to handle physical positions and dimensions for all human actors.
- As a developer, I want to easily query for workers vs. patrons to handle different AI behaviors or interactions.
- **Edge Case**: What happens if a Patron is assigned to a Worker who is currently busy? (To be handled in logic phase).

# Acceptance Criteria
- [ ] **Common Components**:
    - `Position` component (x, y coordinates).
    - `Dimensions` component (fixed at 32x64).
- [ ] **Worker Entity**:
    - `Worker` component with a `Role` enum (e.g., `Cook`, `Server`, `Host`).
    - `is_busy` state flag.
- [ ] **Patron Entity**:
    - `Patron` component with a `State` enum (e.g., `Waiting`, `Dining`, `Leaving`).
    - `hunger` property (Integer 0-100).
    - `patience` property (Integer 0-100).
    - `craving` property (Enum: `Taco`, `Pizza`, `Hamburger`, `Fries`).
- **Note**: Each patron is assigned a random craving upon spawning.
- [ ] **Component Architecture**:
    - Use a "Marker Component" style for `Worker` and `Patron` to differentiate entities while sharing the `Person` components.

# Initial Scene Setup
- Spawn 2 Workers in the top half of the screen.
- Spawn 3 Patrons in the bottom half of the screen.

# Resolved Decisions
- **Dimensions**: All people are exactly 32 units wide and 64 units tall.
- **Positioning**: Use a simple `Position` component for now (to be replaced by `Transform` or a more complex spatial system later if needed).
- **Placeholder Rendering**:
    - Workers: Blue rectangles.
    - Patrons: Red rectangles.
