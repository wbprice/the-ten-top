# Tasks: Thought Bubbles Half as Frequent

- [x] Task 1: `src/patron/systems.rs` — Change both `rng.gen_range(3.0..7.0)` draws in `thought_bubble_timer_system` (initial assignment for missing timers, and reset after expiry) to `rng.gen_range(6.0..14.0)`. | Verify: `cargo check` passes.
- [x] Task 2: Manual acceptance — Run `cargo run`. Thought bubbles appear roughly half as often as before; visibility duration is still 2 seconds. | Verify: manual.
- [ ] Task 3: `BACKLOG.md` — Check off "Thought bubbles should appear roughly half as frequently as they do now". | Verify: `grep` shows the item checked.
