# Architecture & Files Touched
- `src/main.rs`: Entry point, manages the top-level app state and resource loading.
- `src/splash_page.rs`: New module for the splash page UI and logic.
- `src/game_state.rs`: New module to manage the game state transitions.

# Data / Schema / Contract Changes
- Define a `GameState` enum:
  - `SplashPage`
  - `Gameplay(Level)`
- Define a `SplashPageData` struct for UI information.

# Failure Modes & Security/Observability
- **Font Loading**: Verify if Montserrat font is loaded correctly.
- **Input Handling**: Ensure "Any Key" correctly triggers the state transition.
- **Log**: Log state transitions for debugging.

# Verification Plan
- [ ] **Visual Check**: Verify "The Ten Top" text is centered, 24pts, and uses Montserrat font.
- [ ] **Interaction**: Verify "Press Any Key" button (or any key) switches the state to `Gameplay(Level1)`.
- [ ] **Console**: Verify "Splash page -> Gameplay" transition logs.
