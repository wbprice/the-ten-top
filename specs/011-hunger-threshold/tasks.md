# Tasks: Hunger Threshold Gate

- [x] Task 1: `src/patron/mod.rs` — Change `Patron.hunger` from `u8` to `f32` (no timer component; hunger accumulates as a float). | Verify: `cargo check` passes.
- [x] Task 2: `src/main.rs` + `src/patron/systems.rs` — Change initial `hunger` values from `50` to `50.0` at spawn sites. | Verify: `cargo check` passes.
- [x] Task 3: `src/patron/systems.rs` + `src/main.rs` — Add `hunger_gain_system` (single system): for `Idle` patrons, `hunger += 5.0 * dt`, clamped at 100.0; no-op for non-Idle patrons. Register it in `Update` gated to `in_state(GameStates::LevelOne)`. | Verify: `cargo check` passes; `cargo run` shows patrons' hunger rising from 50.0 toward 75.0.
- [x] Task 4: `src/patron/systems.rs` — Add a threshold gate in `patron_attraction_system`: skip patrons whose `hunger` is below 75.0 before scanning registers. | Verify: `cargo check` passes; patrons do not transition to `SeekingRegister` until hunger reaches 75.0.
- [x] Task 5: Manual acceptance — Run `cargo run` and verify: (a) patrons remain `Idle` for ~5s after spawning, (b) they then transition to `SeekingRegister` and queue, (c) hunger stops increasing once a patron leaves `Idle`. | Verify: manual run of `cargo run`.
