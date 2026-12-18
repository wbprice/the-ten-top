# Goal
Display periodic thought bubbles over patrons' heads containing an image of their current craving.

# Behavior (EARS format)
- **WHEN** a patron is spawned **THE SYSTEM SHALL** assign a timer for the first bubble appearance.
- **WHEN** a patron's thought bubble timer expires **THE SYSTEM SHALL** spawn a thought bubble entity at the patron's current position (offset upwards).
- **WHEN** a thought bubble is active **THE SYSTEM SHALL** display a white, puffy, rounded-corner container holding a 32x32 craving icon.
- **WHEN** a thought bubble is active **THE SYSTEM SHALL** bounce up and down slightly around a fixed offset above the patron's head.
- **WHEN** a thought bubble is visible **THE SYSTEM SHALL** remain visible for exactly 2 seconds.
- **WHEN** the visibility duration expires **THE SYSTEM SHALL** despawn the bubble and reset the periodic timer for the next appearance.

# Edge Cases & Errors
- **No Craving defined**: If a patron somehow lacks a craving, no bubble shall appear.
- **Rapid movement**: The bubble must follow the patron's position if it remains visible.
- **Asset missing**: If a craving image is not found, the bubble should either show a fallback or remain empty/transparent to avoid crashing.

# Out of Scope
- Speech bubbles for dialogue.
- Emotion-based icons (future concern).
- Customizing bubble colors per craving.
