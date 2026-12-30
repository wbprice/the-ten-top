# Tasks: Interstital Food Ordering Level Defects

Ordered checklist. Tasks 1-2 are UI enablers; Task 3 wires
click activation; Task 4 adds money decrement.

- [x] Task 1: `src/purchase/systems.rs`, `src/purchase/mod.rs`
  — bordered grid rows (white `BorderColor`, 1px border),
  left-aligned text (`TextLayout::justify(Justify::Left)`),
  `PurchaseButton { index, action }` marker + `+`/`-`
  Button nodes per row. | Test: — (enabler) | Verify:
  `cargo check`.
- [x] Task 2: `Cargo.toml` — enable `picking` and
  `bevy_ui_widgets` features; `src/purchase/mod.rs` —
  `Button` registration in `PurchasePlugin`. | Test: — |
  Verify: `cargo check`.
- [x] Task 3: `tests/purchase_ui.rs` (new) — harness tests:
  gridded rows, left-aligned text, +/- buttons,
  rounded Start Day, click starts day (via `Activate`),
  money decrement. Must fail first (current UI has no
  borders/buttons). | Test: the six named tests | Verify:
  `cargo test --test purchase_ui` (red).
- [x] Task 4: `src/purchase/systems.rs` — `purchase_ui_system`
  handles `Activate` events (row `+`/`-` buttons adjust,
  Start Day locks in, enters `Gameplay`, despawns UI,
  deducts `total_cost` from `Money` with `saturating_sub`);
  `Enter` remains the headless fallback. | Test: Task 3
  tests | Verify: `cargo test --test purchase_ui --test purchase`.
- [x] Task 5: `BACKLOG.md` — check off "Interstital food
  ordering level defects" and its sub-items, plus the money
  items (decrement on purchase, persistence between days,
  $500 starting amount). | Test: — | Verify:
  `grep -n -E '\[.\] (Interstital|Purchasing food|The dollar|The game starting)' BACKLOG.md`
  shows every line `[x]`.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/051-purchase-ui-defects` into `main`.
