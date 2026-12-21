# Specification: Patron and Worker Names

## Overview
Currently, entities (patrons and workers) are visually represented but lack identifying text. This feature adds a name component to every entity and ensures the name is rendered in the UI, following the entity as it moves.

## Requirements

### 1. Data Model
- Every entity that is a "Patron" or a "Worker" must possess a `Name` component.
- The `Name` component shall contain a `String` value.
- Names should be initialized during entity creation.

### 2. Rendering
- The name must be rendered as text in the UI.
- The name must be positioned directly underneath the character's visual representation.
- The name rendering must be persistent (rendered at all times while the entity is active).
- The name must follow the character's position in world space (or screen space, depending on the existing camera/UI implementation) as the character moves.

### 3. Technical Constraints
- Use Bevy's ECS to manage the `Name` component.
- The rendering system should be decoupled from the movement systems.
- Avoid unnecessary re-computations of text layout; update position only when the entity's transform changes.

## Acceptance Criteria
- [ ] Entities have a `Name` component.
- [ ] Text appears below the character in the game view.
- [ ] Text moves synchronously with the character.
- [ ] Text remains visible during movement and state changes.
