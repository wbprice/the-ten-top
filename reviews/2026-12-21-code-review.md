# Code Review — 2026-12-21

Scope: full read of `src/` (739 lines), `specs/` (001–009), `DESIGN_DOCUMENT.md`, and the `fix/007-patron-attraction` branch.

## Spec compliance vs. actual code

| Spec | Claim | Reality |
|---|---|---|
| 001 splash page | Start/Settings buttons, smooth transition | Only "Press Any Key" (`handle_input`, src/main.rs); no buttons, no transition |
| 002 entities | State enum `Waiting/Dining/Leaving`, hunger/patience 0-100 | `PatronState::Idle/SeekingRegister/Queuing/Ordering/Dining/Leaving`; hunger/patience hardcoded at 50 and never change |
| 003 register | Register with cravings | Met; register serves only `Taco` (user-requested narrowing) |
| 004 patron movement | Wrap-around, horizontal, speeds 50-150, spawner timer | Met; bottom-1/4 spawn range is loosely "bottom half"; `expect("Window not found")` can panic |
| 005 craving bubbles | Bubble despawns after 2s | Implementation hides bubbles (`Visibility::Hidden`) and reuses them — spec not updated to match |
| 006 refactor | Plugin registration in main.rs | Not done — everything registered imperatively |
| 007 patron attraction | Hunger threshold before seeking | Ignored (backlogged); `println!` debug spam; queue extends left without a cap |
| 008 patron names | Name component, rendered below character, follows entity | Met (text is a child of the entity, follows automatically) |
| 009 entity name pool | ~24 names, ≥30% diverse, uniqueness, recycle on despawn | Names OK (16 American + 8 diverse ≈ 33%); **uniqueness broken**: pool exhaustion falls back to `format!("Patron {}", rng...)` which can collide; **recycling dead**: `name_cleanup_system` queries `Despawning` but nothing ever inserts it |

## Performance / readability findings

1. `println!` debug spam in `patron_attraction_system` and `register_queue_system` (every attraction/queue event prints).
2. `patron_spawning_system` — new `rand::thread_rng()` per spawn; shadowed `commands` handle; works but awkward.
3. `entity_name_render_system` — scans `Children` per entity per frame; could cache the text entity in `EntityName`.
4. `thought_bubble_follow_system` — updates hidden bubbles every frame (wasted work).
5. `thought_bubble_timer_system` — `missing_timer_query` scans all patrons per frame; trivial at this scale.
6. Name pool exhaustion fallback can produce duplicate names — should reuse free names or error.
7. `Despawning` never inserted → `name_cleanup_system` is dead code; patrons never despawn; pool exhausts after 24 patrons.
8. `main.rs` — spawns re-create meshes per spawn instead of reusing `mesh_handle` for material creation (minor).
9. Magic numbers everywhere (500.0 join range, 150.0, 32.0/64.0 offsets, 50.0/100.0 spawn positions) — extract constants.
10. `handle_input` — any key press skips splash page (WASD/arrows), spec asks for a Start button.
11. `register_queue_system` — queue positions extend left with no cap; no bound on queue length.
12. No test files in the repo — `cargo test` is a no-op.
13. Pre-existing warnings: `unused variable: name` (src/patron/systems.rs:292), `unused mut` on `mut queue` (src/patron/systems.rs:325).

## Recommended priorities

1. Wire `Despawning` → `name_cleanup_system` (spec 009 compliance) or drop `name_cleanup_system`.
2. Remove `println!` debug spam.
3. Fix name-exhaustion fallback.
4. Update specs 005/009 to reflect the hide-and-reuse behavior and actual state machine.
5. Extract magic numbers into named constants.
