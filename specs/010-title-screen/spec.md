# Specification: Title Screen and Level One States

## Goal
Defer creation of the gameplay scene (workers, patrons, register, and all related systems) until the player presses a button on the title screen. The game must have exactly two states: the title screen and Level One gameplay.

## Behavior (EARS format)
- **WHEN** the application starts **THE SYSTEM SHALL** display the title screen only, containing the game title ("The Ten Top") and a "Press Any Key"-style prompt.
- **WHEN** the application starts **THE SYSTEM SHALL** NOT spawn the initial scene (workers, patrons, register) and SHALL NOT run gameplay systems.
- **WHEN** the player presses any configured key/button on the title screen **THE SYSTEM SHALL** transition to Level One and spawn the initial scene and enable the gameplay systems.
- **WHEN** the game is in the title screen state **THE SYSTEM SHALL** still render and update the title screen UI.
- **WHEN** the game transitions to Level One **THE SYSTEM SHALL** create the initial scene exactly as it does today (register, 2 workers, 3 patrons) and begin the Update-loop gameplay systems.

## Edge Cases & Errors
- **Startup ordering**: `spawn_initial_scene` currently runs unconditionally in `Startup`; it must only run after the button press. If the scene spawn runs before the state transition, the game will show a live scene behind the title.
- **Missing window**: `spawn_initial_scene` and `patron_movement_system` use `.expect("Window not found")`; a missing window should not crash the transition. (Out of scope for this spec — see Out of Scope.)
- **Repeated presses**: once in Level One, subsequent key presses must NOT re-spawn the scene or re-trigger the transition.
- **State resource**: `GameState` must gate both scene creation and system execution (e.g. via Bevy states or a `State`-scoped schedule) rather than a boolean flag checked inside each system.

## Out of Scope
- Level 2+ progression (levels are not implemented yet; this spec only introduces the title→Level-1 transition).
- Transition animations between states.
- Persisting or reloading scene state.
- Fixing the "window not found" panic paths.

## Resolved Decisions
- Use Bevy's native `States` API (`#[derive(States)]` + `OnEnter`/`OnExit`) to gate systems, replacing the `GameState`/`GameStateData` resource pattern.
- Initialize `PatronSpawnerTimer` only on transition into Level One.
- Despawn the title screen UI on transition so no live scene renders behind it.
