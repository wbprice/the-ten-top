# Specification: Patron Attraction and Queueing

## Overview
This specification describes the behavior and implementation of patrons seeking to order food at a register. It covers the transition from idle states to active seeking, the formation of orderly queues, and the maintenance of personal space within those queues.

## 1. Patron State Machine

Patrons will transition through the following states to fulfill their cravings:

| State | Description | Trigger |
| :--- | :--- | :--- |
| `Idle` | Patron is moving aimlessly or waiting in a seating area. | Default state. |
| `SeekingRegister` | Patron has identified a register that matches their `Craving`. | `Patron.hunger` exceeds threshold AND a compatible `Register` is within range/sensed. |
| `Queuing` | Patron is approaching and joining a line at a register. | `Register` match found; `RegisterQueue` for that register is non-empty. |
| `Ordering` | Patron is at the front of the queue interacting with the register. | Patron reaches their designated queue position and the position ahead of them is empty. |
| `Dining` | Patron has received food and is eating. | `Register` fulfills craving. |
| `Leaving` | Patron has finished eating. | `Patron.hunger` satisfied. |

## 2. Register Queueing Logic

To manage multiple patrons, each `Register` will be associated with a `RegisterQueue`.

### 2.1 Components & Resources
- **`RegisterQueue` (Component)**: Attached to the `Register` entity.
    - `queue: Vec<Entity>`: An ordered list of patrons currently in line.
    - `spacing: f32`: The minimum distance to maintain between patrons (default: `24.0`).
- **`QueuePosition` (Component)**: Attached to patrons in the `Queuing` or `Ordering` states.
    - `target_position: Vec2`: The specific coordinate the patron should move towards.

### 2.2 Queue Formation Process
1. **Identification**: A `Patron` in `SeekingRegister` state checks nearby `Register` entities for a `Craving` match.
2. **Joining**: 
    - The patron sends a request to join the `RegisterQueue`.
    - The patron is added to the end of the `Vec<Entity>`.
3. **Position Calculation**:
    - The system iterates through the `RegisterQueue`.
    - The first patron (index 0) is assigned a position at a fixed offset from the `Register` center.
    - Subsequent patrons (index $i$) are assigned a position at:
      $$\text{pos}_i = \text{pos}_{i-1} + (\text{direction\_vector} \times (\text{patron\_width} + \text{spacing}))$$
    - *Note: For simplicity in this initial spec, the queue is assumed to be a linear line extending from the register.*

## 3. Spatial Requirements (Personal Space)

To ensure patrons do not overlap and maintain a professional aesthetic:

- **Minimum Buffer**: Every patron in a queue must maintain at least `24px` of space between their bounding box and the next patron's bounding box.
- **Movement Constraint**: Patrons in the `Queuing` state will use a steering behavior to move towards their `QueuePosition`. They should not "snap" to the position but rather walk towards it smoothly.
- **Collision Avoidance**: While `Queuing`, the primary driver for position is the `RegisterQueue` calculation, reducing the need for complex physics-based avoidance within the line itself.

## 4. Implementation Details

### 4.1 Systems Required
- `patron_attraction_system`: Handles the transition from `Idle` $\to$ `SeekingRegister`.
- `register_queue_system`: Manages the `RegisterQueue` component, adding/removing entities, and calculating `QueuePosition` for all patrons in line.
- `queue_movement_system`: Drives the movement of patrons towards their `QueuePosition`.

### 4.2 Data Structures
```rust
#[derive(Component)]
pub struct RegisterQueue {
    pub queue: Vec<Entity>,
    pub spacing: f32,
}

#[derive(Component)]
pub struct QueuePosition {
    pub target: Vec2,
}
```
