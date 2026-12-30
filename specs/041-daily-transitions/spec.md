# Spec 041 — Daily Transitions

Source: BACKLOG.md → "Daily transition improvements".

## Goal

Replace the fixed-length black-screen intermission with a day-end ledger summary: fade to black, show the ended day's money in/out table, wait for the player to continue, then announce the next day and fade in. Pay workers daily instead of biweekly.

## Background

- Spec 035 introduced the day cycle: `Open` → `Closing` (fade to black) → `Intermission` (black screen held `INTERMISSION_DURATION` = 3 s, banner "Day N — Rent due in …") → `Open`.
- Spec 036 pays workers every `PAY_PERIOD_DAYS` = 7 days; a payday with no funds makes workers quit.
- Spec 037 deducts rent monthly (day 31, 61, …); a seizure ends the game. Money mutations: orders add $10 (`worker_delivery_system`), wages subtract $25 per worker (`run_payday`), rent subtracts $200 (`pay_rent`).
- Review 2026-12-27 findings handled here: `day_clock_system` carries an unused `name_pool` param (removed); `day_banner_system` rewrites banner text every frame (write-guarded).

## Behaviors (EARS)

### 1. Day end shows a ledger summary

WHEN the day clock reaches `DAY_LENGTH` THE SYSTEM SHALL fade the screen to black (`DayPhase::Closing`, banner hidden during the fade) AND WHEN every patron has left and every worker is home THE SYSTEM SHALL advance the day, pay rent then wages, and enter `DayPhase::Summary` with the screen black.

### 2. Day ledger

THE SYSTEM SHALL hold a `DayLedger { income, labor }` resource, reset to zero each time a day opens. THE SYSTEM SHALL record income when money is earned and labor when wages are paid.

### 3. Daily paydays

WHEN a day advances THE SYSTEM SHALL pay wages every day (`PAY_PERIOD_DAYS` = 1; `WageLedger::next_payday` starts at 1, so day 1's wages are paid at the first day end). Rent still takes precedence on the same day (spec 037), and a shortfall still makes workers quit (spec 036).

### 4. Summary screen

WHEN `DayPhase::Summary` THE SYSTEM SHALL display on the banner: the ended day's number, one income line, one line per expense category (labor only, for now), the net (income − expenses), and the prompt "Press any key to continue". Expenses render negative; net may be negative.

### 5. Continue

WHEN the player presses any key during `Summary` (the input system sets `ContinueRequest`) THE SYSTEM SHALL clear the request, insert a fresh `AnnounceTimer` (`ANNOUNCE_DURATION` = 3 s), and enter `DayPhase::Announce`. THE SYSTEM SHALL replace the banner text with "Day N+1" (plus the rent countdown when rent falls within 30 days), exactly as the old intermission banner did.

### 6. Day opens

WHEN the `AnnounceTimer` finishes THE SYSTEM SHALL enter `DayPhase::Open`, zero the `DayLedger`, fade the overlay back in, and fade the banner out with it (hidden once the fade completes).

### 7. Day 1 startup

WHEN the game enters `Gameplay` THE SYSTEM SHALL start in `DayPhase::Announce` with a running `AnnounceTimer` — no summary, because no previous day exists.

### 8. Banner visibility contract

WHEN `Closing` THE SYSTEM SHALL keep the banner hidden (the screen fades to black first; the day is displayed after). WHEN `Summary` or `Announce` THE SYSTEM SHALL show the banner. WHEN `Open` THE SYSTEM SHALL fade the banner out with the overlay and hide it when the fade completes. Banner text SHALL be rewritten only when it differs from the current text.

## Edge cases

- Labor greater than income → net renders negative (`-$15`); zero labor → no minus sign.
- Rent seizure during the advance → `GameOver` (spec 037): the summary never displays (Gameplay systems stop); the restart path resets `DayLedger` and `ContinueRequest`.
- A key pressed while `Open`/`Closing`/`Announce` cannot reach the summary flow: the input system is gated on `Summary` only.
- Day 1 never shows a summary (behavior 7).
- Payday gating (`next_payday`) is retained even though it now fires daily, so ledgers can still be pinned in tests.

## Out of scope

- Rent as a line in the daily table (rent stays monthly per spec 037; the backlog names labor as the only expense for now).
- Expense categories beyond labor; a generic category list.
- Mouse/pointer input for continuing (keyboard only, matching splash and game-over prompts).
- Changes to `DAY_LENGTH`, `FADE_DURATION`, or fade pacing.
- Game-over restart scene duplication (review finding 10) and the GameOverScreen z-order bug (it renders behind the black `FadeOverlay` on rent seizure) — pre-existing, unrelated.
- Splitting the `too_many_arguments` god-functions (review finding 9) beyond removing the unused `name_pool` param.

## Testability

Headless, deterministic (harness: manual 1/60 s time, direct resource/entity setup):

| Behavior | Test |
|:---|:---|
| 2, 4 | `tests/daily_transitions.rs`: `test_day_summary_text_*` (formatting incl. negative/zero), `test_summary_banner_shows_ledger` |
| 3 | `tests/wages.rs`: `test_payday_runs_every_day` (two consecutive advances both pay), labor recorded per payday |
| 2 (income) | `tests/worker_delivery.rs`: income assertions on delivered orders |
| 1, 4 | `tests/daily_transitions.rs`: `test_advance_enters_summary`, `test_banner_hidden_while_closing` |
| 5 | `tests/daily_transitions.rs`: `test_continue_advances_to_announce`; `tests/day_time.rs` announce-text test |
| 6 | `tests/daily_transitions.rs`: `test_ledger_resets_when_day_opens`; `tests/day_time.rs` fade tests |
| 7 | `tests/day_time.rs`: `test_first_day_opens_behind_black_screen` (updated to `Announce`) |
| 8 | `tests/daily_transitions.rs` + `tests/day_time.rs` banner tests |

Untestable exception (listed per skill policy): the `ButtonInput<KeyCode>` wiring in `src/main.rs` (`handle_continue_input`) — the harness runs headless with no `ButtonInput` resource, mirroring the existing `handle_input`/`handle_game_over_input` exception. Verified by `cargo clippy`/`cargo check` and manual play; every downstream behavior is covered by the tests above.
