# Tasks: Rename LevelOne to Gameplay

- [x] Task 1: Rename `LevelOne` to `Gameplay` in `src/`,
  `tests/`, and `specs/` (all 204 usages). | Verify:
  `cargo check` and `grep -rn 'LevelOne' src tests specs`
  returns nothing.
- [x] Task 2: `specs/050-rename-levelone/{spec,tasks}.md` — this
  plan. | Verify: —.
- [x] Task 3: `BACKLOG.md` — check off "The game state
  "LevelOne" is renamed simply "Gameplay"". | Test: — |
  Verify: `grep -n 'Gameplay' BACKLOG.md` shows the checked
  line.

Acceptance (Step 4): `cargo fmt`, `cargo clippy`, full
`cargo test --jobs 1` green with no window; then merge
`feature/050-rename-levelone` into `main`.
