---
name: spec-driven-design
description: Spec-driven workflow tuned for agentic coding. Enforces bounded specs, explicit clarification gates, and single-task execution.
---

# Spec-Driven Design

## Hard Gates
1. NEVER edit source files until `spec.md` is approved and `tasks.md` exists.
2. Read existing target files BEFORE writing `spec.md`. Never guess file paths, types, or schemas.
3. Keep each artifact under 150 lines so full context stays sharp.
4. Every behavior in `spec.md` must be automatable: a test that asserts it without opening a window or depending on wall-clock/RNG. If a behavior is not testable, STOP — redesign it (headless harness, lib crate, injected resource, deterministic state) before writing code.
5. Manual verification is never the default. It is an exception, listed explicitly in the spec, for behavior that is inherently untestable (rendering, feel, performance).

## Step 0: Feature branch
- All new work occurs on feature branches from main.
- Create a new feature branch from main to track the spec

## Step 1: Specify (`specs/<slug>/spec.md`)
Write ONLY:
- **Goal:** 2 sentences max.
- **Behavior (EARS format):** `WHEN <trigger> THE SYSTEM SHALL <response>`
- **Edge Cases & Errors:** Bullet list of invalid inputs and failure states.
- **Out of Scope:** Explicit exclusions.
- **Testability:** For every behavior, name the automated test (or harness change) that will prove it, and how it stays deterministic (injected resource, fixed time, direct state setup). Untestable behaviors are blocking questions, not implementation notes.
- **Slug:** The next highest spec number plus a short description of the feature, eg. 001-spec-1 002-spec-2 and so on

Then list **at most 3 blocking questions**. If any behavior lacks an automated test design, STOP and wait for user answers.
Commit spec.md to source control.

## Step 2: Plan & Slice (`specs/<slug>/tasks.md`)
After user approval, write an ordered checklist of atomic tasks:
- `[ ] Task N: <file path> — <exact change> | Test: <test name> | Verify: <specific cargo test>`
Each task must touch 1–2 files max. STOP and ask for confirmation.
First tasks may be harness/testability enablers. Every implementation task ships with its test. No task whose Verify is "manual" or "run the game".
Commit tasks.md to source control.

## Step 3: Execute One Task at a Time
1. Write (or extend) the automated test for the next unchecked task first; it must fail before the change.
2. Implement the minimal change to pass it.
3. Run the specific test; fix failures before moving on.
4. Mark `[x]` in `tasks.md` and report: **Done**, **Verified with**, **Next task**.
5. Commit implementation + test together.

## Reminder
Stop after Step 1 and Step 2. Do not skip ahead to code.

## Step 4: Automated acceptance
1. Run the full headless suite (`cargo test`); all tests pass with no window.
2. If every behavior is covered by automated tests, manual verification is optional — merge on green.
3. Only for explicitly-listed untestable behavior, prompt the user for manual testing; record the result in `tasks.md`.
4. If not accepted, prompt for further guidance; if accepted, merge into main.