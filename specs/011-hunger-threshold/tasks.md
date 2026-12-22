# Tasks: Hunger Threshold Gate

- [ ] Task 1: `src/patron/mod.rs` — Add a `HungerTimer` component (`Timer`) to `Patron` (field `timer: Timer`) so hunger can accumulate fractionally at 5/sec. | Verify: `cargo check` passes.
- [ ] Task 2: `src/main.rs` — Register `HungerTimer` as a type (`register_type::<HungerTimer>()`) and spawn initial patrons with `HungerTimer` initialized (`Timer::from_seconds(0.2, TimerMode::Repeating)`). | Verify: `cargo check` passes.
- [ ] Task 3: `src/patron/systems.rs` + `src/main.rs` — Add `hunger_gain_system`: ticks each `HungerTimer` for `Idle` patrons; on each tick, increment `hunger` by 1 (5 ticks/sec = +5/sec), saturating at 100. Register it in `Update` gated to `in_state(GameStates::LevelOne)`. | Verify: `cargo check` passes; `cargo run` shows patrons' hunger rising from 50 toward 75.
- [ ] Task 4: `src/patron/systems.rs` — Add a threshold gate in `patron_attraction_system`: skip patrons whose `hunger` is below 75 before scanning registers. | Verify: `cargo check` passes; patrons do not transition to `SeekingRegister` until hunger reaches 75.
- [ ] Task 5: Manual acceptance — Run `cargo run` and verify: (a) patrons remain `Idle` for ~5s after spawning, (b) they then transition to `SeekingRegister` and queue, (c) hunger stops increasing once a patron leaves `Idle`. | Verify: manual run of `cargo run`.
