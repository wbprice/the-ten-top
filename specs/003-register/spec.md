# Problem & Goal
The restaurant requires a central entity to represent the cash register. This entity manages the availability of different food items (`Craving` types) and acts as the interface for Patrons to satisfy their hunger.

# User Stories & Edge Cases
- **As a Patron**, I want to check the items available at the register so that I can fulfill my specific craving.
- **As a Worker**, I want to interact with the register to manage or fulfill the food items available.
- **Edge Case**: What happens if a Patron's craving is not present in the `Register`'s list? (To be handled in interaction logic).

# Acceptance Criteria
- [ ] **Component**: `Register` component exists with a `cravings` field of type `Vec<Craving>`.
- [ ] **Registration**: The `Register` type is registered in the ECS for reflection and system access.
- [ ] **Initialization**: A `Register` entity is spawned during the initial scene setup.
