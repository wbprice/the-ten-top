# Specification: Rename LevelOne to Gameplay

**Slug:** `050-rename-levelone`

## Goal
Rename the game state `LevelOne` to `Gameplay` everywhere it
appears. The state is no longer a "level" — it is the main
playable state of the game.

## Behavior
- WHEN the game state enum is defined THE SYSTEM SHALL name the
  variant `Gameplay` (the `#[default]` state remains
  `TitleScreen`).
- ALL gates, transitions, `OnEnter`/`OnExit` hooks, system
  registrations, harness state entry, and documentation SHALL
  refer to `GameStates::Gameplay` instead of
  `GameStates::LevelOne`.
- No behavior change: `Gameplay` is exactly the state that was
  `LevelOne`, with the same gates and transitions.

## Edge Cases & Errors
- `cargo check` and the full `cargo test --jobs 1` suite pass
  unchanged after the rename.
- No leftover `LevelOne` references remain in `src/`, `tests/`,
  or `specs/`.

## Out of Scope
- Renaming any other state (`TitleScreen`, `Shopping`,
  `GameOver`) or any other identifier.

## Testability
`cargo check` and full `cargo test --jobs 1` green; `grep -rn
'LevelOne' src tests specs` returns nothing.

## Decisions
1. **Mechanical rename**: `LevelOne` → `Gameplay` in every file
   (source, tests, specs), no semantic changes.
