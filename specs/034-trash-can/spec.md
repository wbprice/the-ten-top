# Specification: Trash Can

## Goal
A trash can collects the trash patrons carry after dining in, and a worker
periodically takes it out. The trash level rises as patrons deposit and
resets when a worker takes it out.

## Behavior
- WHEN the level starts THE SYSTEM SHALL hold a `TrashLevel` resource at 0,
  capped at 100; a `TrashCan` entity (32x32 placeholder mesh) is spawned at
  `(320.0, -120.0)`, beside the tables.
- WHEN an `EatIn` patron finishes dining (Dining -> Leaving) THE SYSTEM SHALL
  decide whether they carry trash or leave a mess (see Decisions): a
  mess-leaver spawns the existing `Mess` at the table center and walks
  offscreen as before; a carrier walks to the trash can instead of
  immediately walking offscreen.
- WHEN a carrier is adjacent to the trash can (distance <= 1.0) THE SYSTEM
  SHALL increment `TrashLevel` by 10, capped at 100, and then send the
  patron offscreen (target `half_width + 100.0`, as `patron_leaving_system`
  does today). A carrier that is not yet adjacent SHALL NOT increment it.
- WHEN `TrashLevel` is above 80 and no worker is already taking out trash
  THE SYSTEM SHALL assign one free worker (`is_busy` false, no
  `Delivery`/`Serving`/`Cleaning`/`TakingOut`) to the trash can: set
  `is_busy`, set `Movement.target` to the can, and mark them `TakingOut`.
- WHEN a `TakingOut` worker is adjacent to the trash can (distance <= 1.0)
  THE SYSTEM SHALL reset `TrashLevel` to 0, mark the worker as waiting
  offscreen, and set `Movement.target` to `half_width + 100.0` (same
  offscreen target as leaving patrons). A worker not yet adjacent SHALL
  NOT reset the level.
- WHEN the waiting worker is offscreen THE SYSTEM SHALL wait a 2-5 second
  timer (duration drawn once at assignment), then set `Movement.target`
  back to `worker.home`, keep `is_busy` until arrival (existing
  return-home pattern), then clear `TakingOut` and `is_busy` on arrival.

## Edge Cases & Errors
- Trash level already 100: deposit leaves it at 100 (no overflow).
- Level is exactly 80: no take-out is triggered (threshold is strictly
  above 80, i.e. 90 or 100).
- No free worker: take-out waits unassigned until a worker frees up.
- Two workers free above 80: only one is assigned; the other waits.
- Worker already `Delivery`/`Serving`/`Cleaning`/`TakingOut`: not assigned.
- Patron reaches the can while a take-out is already in progress: deposit
  still applies; level may rise above 0 again after the reset.
- Take-to-go patrons (see Blocking Question 2) leave immediately as today
  and do not deposit unless decided otherwise.

## Out of Scope
- Patrons refusing to order when messes are many or the trash is high
  (future work, mentioned by the requester).
- Messes from take-to-go patrons; trash from non-seated patrons.
- Trash can graphics beyond a placeholder mesh; worker animation.
- Money/reputation effects of a full trash can.

## Testability
Headless harness (`tests/harness.rs`, `ManualDuration(1/60s)`), no window:
- `test_deposit_increments_and_caps`: set `TrashLevel` to 90, place a carrier
  adjacent to the can, step `patron_leaving_system`; assert 100. Repeat at
  100: stays 100. Place carrier 10px away: no change.
- `test_mess_vs_carry_split`: with `MessSpawnChance(1.0)` a seated EatIn
  patron leaving spawns a `Mess` and never targets the can; with
  `MessSpawnChance(0.0)` they target the can and no `Mess` spawns.
- `test_worker_assigned_only_above_80`: `TrashLevel` 80 -> no `TakingOut`;
  90 -> exactly one free worker gets `TakingOut` + can target.
- `test_take_out_resets_only_when_adjacent`: worker adjacent -> level 0 and
  offscreen target; worker 10px away -> level unchanged.
- `test_offscreen_wait_then_home`: set the wait timer to finished, step;
  assert the worker targets `home` and clears `TakingOut`/`is_busy` on
  arrival. Duration 2-5s is drawn from an injectable `TrashOutWait` timer
  component so tests set it directly instead of using wall-clock/RNG.

## Decisions (proposed, pending approval)
- Adjacency threshold 1.0, matching `worker_cleaning_system`/`worker_delivery_system`.
- Deposit is for `EatIn` patrons only; the mess/carry split reuses
  `MessSpawnChance` (30% leave a mess, 70% carry trash) — mutually
  exclusive, so the existing 032 behaviour is preserved.
- Level resets on pickup at the can (not on return home). One worker at a
  time; no second assignment while `TakingOut` exists.
- Trash can at `(320.0, -120.0)`, 32x32, `Transform` z=0.0.

## Blocking Questions
1. Is the non-depositor exactly the mess-leaver (MessSpawnChance 30%,
   mutually exclusive, 70% carry), or should carrying and messes be
   independent percentages?
2. Should `TakeToGo` patrons also carry trash to the can, or only `EatIn`
   diners (as the request says "after dining in")?
3. Should the level reset when the worker picks it up at the can, or only
   after they return home?
