# Tasks: Wage System

- [x] Task 1: `src/wages/mod.rs` (new) + `src/lib.rs` — `WageLedger { next_payday: u32, wage: u32 }` (default `next_payday: 7`, `wage: 25`), `Paid` component, `WAGE: u32 = 25`, `PAY_PERIOD_DAYS: u32 = 7`. Export `wages` from `lib.rs`. | Test: `cargo check` | Verify: `cargo check`
- [x] Task 2: `src/wages/systems.rs` (new) — `run_payday(commands, money, ledger, workers, name_pool)` helper: pay workers in entity order while `Money >= wage`, insert `Paid`; first unaffordable worker and all after quit (clear `Delivery`/`Serving`/`Cleaning`/`TakingOut`, return name, despawn); advance `next_payday += 7`. Called from `day_clock_system`'s `Closing` -> `Open` day-advance branch only (no phase guard needed). | Test: `cargo check` | Verify: `cargo check`
- [x] Task 3: `src/main.rs` + `tests/harness.rs` — Register `WageLedger`/`Paid`, insert `WageLedger::default()` on `LevelOne`; extend `day_clock_ui_system` to append `Payday in N days` when `next_payday - day <= 2`. | Test: `cargo test --test harness` | Verify: `cargo test --test harness`
- [x] Task 4: `tests/wages.rs` — Headless tests: pay all when funded; partial shortfall; no funds; no payday before day 7; assignments cleared on quit; clock warning. | Test: all wages tests pass | Verify: `cargo test`
- [x] Task 5: `BACKLOG.md` — Check off "Wage system for employees". | Verify: `grep` shows checked.
