# Goal
Refactor the current monolith (`entities.rs`, `systems.rs`) into a domain-driven, plugin-based architecture to improve context efficiency and maintainability.

# Behavior (EARS format)
- **WHEN** a new domain feature is implemented **THE SYSTEM SHALL** be organized into a dedicated module (e.g., `src/patron/`) containing its own components, systems, and a `Plugin` definition.
- **WHEN** the application starts **THE SYSTEM SHALL** register features via high-level plugins in `src/main.rs` rather than individual components/systems.
- **WHEN** a component or system is accessed **THE SYSTEM SHALL** reside within its respective domain module or a `common` module for shared primitives.

# Edge Cases & Errors
- **Circular Dependencies**: Module boundaries must be strictly enforced; shared primitives (like `Position`) must be moved to a `common` module to prevent cross-domain circularity.
- **Broken Imports**: All existing `use` statements in `main.rs` and `systems.rs` must be updated to reflect the new hierarchical structure.
- **Registration Failure**: If a plugin is not added to the `App` in `main.rs`, its associated systems must not run.

# Out of Scope
- Modifying core game logic or physics.
- Refactoring the `Register` or `Worker` logic beyond moving them to new files.

# Blocking Questions
1. Should I introduce a `src/common/` module immediately to house shared primitives like `Position`, `Dimensions`, and `Role`?
2. Do you prefer a "Big Bang" refactor (moving everything at once) or a "Staged" refactor (starting with one domain like `Patron` to prove the pattern)?
