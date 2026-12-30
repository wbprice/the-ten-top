# Tasks — Spec 041: Daily transitions

Ordered, each task atomic (1–2 files) with a named test and verify command.
Compile note: tasks 1–3 are compile-coupled (the `Intermission` → `Summary`/`Announce`
cutover ripples through `day/systems.rs`, the harness, and the test files); the
per-task verify commands go green once their dependencies land, and the full suite
runs at task 8.

- [x] T1. Day-side data and formatters — `src/day/mod.rs`
  Retire `DayPhase::Intermission`; add `DayPhase::Summary`/`Announce`, `DayLedger`,
  `ContinueRequest`, `ANNOUNCE_DURATION` (from `INTERMISSION_DURATION`),
  `day_summary_text` (income/expense/net table + continue prompt), and rename
  `intermission_banner_text` → `day_announce_text`.
  | Test: `tests/daily_transitions.rs::test_day_summary_text_*`, `test_day_announce_text` |
  | Verify: `cargo test --test daily_transitions` (after T4) |

- [x] T2. Daily paydays + labor recording — `src/wages/mod.rs`, `src/wages/systems.rs`
  `PAY_PERIOD_DAYS` 7 → 1; `run_payday` takes `&mut DayLedger` and records each paid
  worker's wage as labor.
  | Test: `tests/wages.rs::test_payday_runs_every_day` (+ labor assertions, updated
  `next_payday` expectations, tautological warning test deleted) |
  | Verify: `cargo test --test wages` (after T3) |

- [x] T3. Income recording — `src/game_state.rs`, `src/worker/systems.rs`
  Add `ORDER_INCOME` const; `worker_delivery_system` records `ORDER_INCOME` into
  `DayLedger` alongside the money increment.
  | Test: `tests/worker_delivery.rs` income assertions (after T5) |
  | Verify: `cargo test --test worker_delivery` (after T5) |

- [x] T4. Day flow systems — `src/day/systems.rs`
  `init_day_clock` starts in `Announce`; the advance branch lands in `Summary` (ledger
  final after rent+payday); new `summary_continue_system` (Summary → Announce + fresh
  `AnnounceTimer`); `announce_system` (hold → Open + ledger zero); fade/banner rework
  (hidden during `Closing`, text write-guarded); drop the unused `name_pool` param;
  register new types/resources in `DayPlugin`.
  | Test: `tests/daily_transitions.rs::test_advance_enters_summary`,
  `test_continue_advances_to_announce`, `test_ledger_resets_when_day_opens`,
  `test_banner_hidden_while_closing` |
  | Verify: `cargo test --test daily_transitions` (after T5) |

- [x] T5. Test harness — `tests/harness.rs`
  Insert `DayLedger`, `ContinueRequest`, `AnnounceTimer`; phase starts `Announce`;
  register `announce_system` + `summary_continue_system`.
  | Test: (enabler — every suite target compiles) |
  | Verify: `cargo check --tests` |

- [x] T6. Main wiring — `src/main.rs`
  `handle_continue_input` (gated on `Gameplay` + `Summary`, reuses `keys()`);
  `handle_game_over_input` resets `DayLedger` + `ContinueRequest`.
  | Test: none headless — `ButtonInput` exception listed in spec §Testability |
  | Verify: `cargo clippy --all-targets` (no new warnings) |

- [x] T7. Day-cycle test updates — `tests/day_time.rs`
  Update phase expectations (`Intermission` → `Summary`/`Announce`), continue-then-hold
  helper, banner hidden-during-`Closing` test, announce-text test rename.
  | Test: `tests/day_time.rs` (all) |
  | Verify: `cargo test --test day_time` |

- [x] T8. Wage test updates — `tests/wages.rs`, `tests/worker_delivery.rs`
  Daily-cadence test, labor assertions, income assertions.
  | Test: `tests/wages.rs`, `tests/worker_delivery.rs` |
  | Verify: `cargo test --test wages --test worker_delivery`, then full `cargo test` |
