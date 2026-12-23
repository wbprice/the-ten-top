# Tasks: Speech Bubbles

- [x] Task 1: `src/patron/mod.rs` — Add `SpeechBubble { owner: Entity, craving: Craving, kind: SpeechKind }` component and `SpeechKind::{Question, Ok}` enum. | Verify: `cargo check` passes.
- [ ] Task 2: `src/patron/systems.rs` — Add `speech_bubble_system`: on first sight of a `SpeechBubble` without `Mesh2d`, render craving-colored icon + `Text2d` (`?` or `OK`); position above owner (reuse follow offset 60). Extend `thought_bubble_visibility_system` to also hide `SpeechBubble` entities. | Verify: `cargo check` passes.
- [ ] Task 3: `src/patron/systems.rs` — In `patron_ordering_system`, when a patron transitions to `Ordering`, spawn a `SpeechBubble` (Question, their craving) above them with a 2s `VisibilityTimer`. | Verify: `cargo check` passes.
- [ ] Task 4: `src/patron/systems.rs` — In `patron_waiting_system`, when a patron moves Ordering -> Waiting, spawn a `SpeechBubble` (Ok, their craving) above the first worker (skip if none). | Verify: `cargo check` passes.
- [ ] Task 5: `src/main.rs` — Register `speech_bubble_system` in `Update` (gated to `LevelOne`). | Verify: `cargo check` passes.
- [ ] Task 6: Manual acceptance — Run `cargo run`. Patron ordering shows `?` + craving icon; on order completion a worker shows `OK` + craving icon; both disappear after 2s. | Verify: manual.
