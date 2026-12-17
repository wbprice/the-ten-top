# Problem & Goal
The goal is to create a landing/splash page for "Ten Top" that introduces the player to the game, sets the atmosphere, and allows them to enter the game environment.

# User Stories & Edge Cases
- As a player, I want to see the restaurant's name and a brief description of the game so I know what to expect.
- As a player, I want to see a "Start Game" button to enter the main gameplay.
- As a player, I want to see the different restaurant types (e.g., Food Truck, Lunch Counter, Sit-down Restaurant) available as progression milestones.
- Edge Case: What happens if the assets (background music, logo) fail to load?
- Edge Case: What happens if the user tries to click "Start" before the game state is initialized?

# Acceptance Criteria
- [ ] Display the "Ten Top" logo and a title.
- [ ] Display a descriptive text about owning and operating a small restaurant.
- [ ] A "Start Game" button that initiates the game's main state.
- [ ] A "Settings" button (placeholder for now) to access options.
- [ ] Smooth transition from the splash page to the game's initial state (Level 1: Food Truck).
- [ ] Handle asset loading with a loading indicator if necessary.

# Out of Scope
- Full game mechanics (cooking, serving, etc.).
- Actual save/load system.
- Detailed settings menu (only a placeholder button).
- Multi-language support (Phase 2).

# Resolved Decisions
- **Visual Style**: Version 1 of the splash page should just be the text "The Ten Top" in Montserrat font. The text size should be 24pts. The text should be centered.
- **Button**: The button should read "Press Any Key".
- **Audio**: Background music is an unresolved future concern.
