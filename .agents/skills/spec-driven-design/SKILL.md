---
name: spec-driven-design
description: Spec-driven workflow tuned for agentic coding. Enforces bounded specs, explicit clarification gates, and single-task execution.
---

# Spec-Driven Design

## Hard Gates
1. NEVER edit source files until `spec.md` is approved and `tasks.md` exists.
2. Read existing target files BEFORE writing `spec.md`. Never guess file paths, types, or schemas.
3. Keep each artifact under 150 lines so full context stays sharp.

## Step 0: Feature branch
- All new work occurs on feature branches from main.
- Create a new feature branch from main to track the spec

## Step 1: Specify (`specs/<slug>/spec.md`)
Write ONLY:
- **Goal:** 2 sentences max.
- **Behavior (EARS format):** `WHEN <trigger> THE SYSTEM SHALL <response>`
- **Edge Cases & Errors:** Bullet list of invalid inputs and failure states.
- **Out of Scope:** Explicit exclusions.
- **Slug:** The next highest spec number plus a short description of the feature, eg. 001-spec-1 002-spec-2 and so on

Then list **at most 3 blocking questions**. STOP and wait for user answers.
Commit spec.md to source control.

## Step 2: Plan & Slice (`specs/<slug>/tasks.md`)
After user approval, write an ordered checklist of atomic tasks:
- `[ ] Task N: <file path> — <exact change> | Verify: <command or test>`
Each task must touch 1–2 files max. STOP and ask for confirmation.
Commit tasks.md to source control.

## Step 3: Execute One Task at a Time
1. Implement ONLY the next unchecked `[ ]` task.
2. Run its `Verify:` command and fix any failure before moving on.
3. Mark `[x]` in `tasks.md` and report: **Done**, **Verified with**, **Next task**.
4. Commit implementation work before continuing

## Reminder
Stop after Step 1 and Step 2. Do not skip ahead to code.

## Step 4
1. Prompt the user for manual testing and acceptance.
2. If the work is not accepted, prompt for further guidance
3. If the work accepted, merge the work into main