---
name: spec-driven-design
description: Spec-driven workflow tuned for Gemma 4 local/agentic coding. Enforces bounded specs, explicit clarification gates, and single-task execution.
---

# Gemma 4 Spec-Driven Design

## Hard Gates
1. NEVER edit source files until `spec.md` is approved and `tasks.md` exists.
2. Read existing target files BEFORE writing `spec.md`. Never guess file paths, types, or schemas.
3. Keep each artifact under 150 lines so full context stays sharp.

## Step 1: Specify (`specs/<slug>/spec.md`)
Write ONLY:
- **Goal:** 2 sentences max.
- **Behavior (EARS format):** `WHEN <trigger> THE SYSTEM SHALL <response>`
- **Edge Cases & Errors:** Bullet list of invalid inputs and failure states.
- **Out of Scope:** Explicit exclusions.
- **Slug:** The next highest spec number plus a short description of the feature

Then list **at most 3 blocking questions**. STOP and wait for user answers.
Commit the artifact to source control.

## Step 2: Plan & Slice (`specs/<slug>/tasks.md`)
After user approval, write an ordered checklist of atomic tasks:
- `[ ] Task N: <file path> — <exact change> | Verify: <command or test>`
Each task must touch 1–2 files max. STOP and ask for confirmation.
Commit the artifact to source control.

## Step 3: Execute One Task at a Time
1. Implement ONLY the next unchecked `[ ]` task.
2. Run its `Verify:` command and fix any failure before moving on.
3. Mark `[x]` in `tasks.md` and report: **Done**, **Verified with**, **Next task**.

## Reminder
Stop after Step 1 and Step 2. Do not skip ahead to code.

