---
name: surmatch
description: DoD-first 4-stage workflow (define → tests → implement → verify) with a grill-me interview. Use at the start of ANY task, feature, fix or project, and whenever the user says surmatch, DoD, definition of done, or "grill me".
---

If the `surmatch` command is not found, run `"${CLAUDE_PLUGIN_ROOT}/scripts/surmatch"` instead (the CLI bundled with this plugin).

# Surmatch Verify workflow

Every task, in any mode, goes through four stages. The `surmatch` CLI holds the state and hard-gates edits, so never skip a stage.

| # | Stage | You may edit | Leave by |
|---|-------|--------------|----------|
| 1 | define | `.surmatch/<task>/` only | `surmatch advance` (DoD must parse clean) |
| 2 | tests | `.surmatch/` + test files | **user** runs or approves `surmatch confirm` |
| 3 | implement | anything | `surmatch verify` |
| 4 | verify | anything | every DoD item PASS → stage `done` |

## Stage 1: define (grill the user)

Start with `surmatch init <task>` or `surmatch init <task> --from <template>`. Run `surmatch templates` first and offer a matching template.

Interview the user **one question at a time**. For each question, give your recommended answer so they can just say yes. Keep asking until both of these hold:

1. **The task is clear.** You can state in 2–4 sentences what is being built, for whom, why it matters, and what is out of scope. Ask about anything vague, such as "fast", "clean", "works" or "like X".
2. **Every DoD item is testable.** Each item has exactly one verify method:
   - `[auto]` takes a shell command. Exit 0 means it passed. Prefer this.
   - `[judge]` is for things a rule can't check, such as readability, UX copy or design fit. The agent judges with evidence, and the user makes the final call.
   - `[manual]` is for things only the user can check. Avoid it when possible.

Prebuilt checks (installed in `~/.surmatch/checks/`) for common `[auto]` items:
- `python3 ~/.surmatch/checks/check_coverage.py <report> --min 90` checks unit test coverage. It reads coverage.py JSON, Jest/Vitest summaries, `cargo llvm-cov --json`, lcov and Cobertura XML.
- `python3 ~/.surmatch/checks/check_docs.py spacing <files>` checks whitespace, blank lines and heading spacing.
- `python3 ~/.surmatch/checks/check_docs.py template <template.md> <files>` checks that the required sections are present and in order.
- `python3 ~/.surmatch/checks/check_docs.py links <files> [--external]` checks relative files, anchors, reference definitions and live URLs.

Grill checklist (skip any question the template or codebase already answers):
- What does "done" look like to the user? What would make them reject it?
- What inputs and edge cases matter? What must not break (regressions)?
- How is each item proven? What exact command or check proves it?
- What constraints apply: performance, security, compatibility, deadlines?
- What is explicitly out of scope?

Write the answers into `.surmatch/<task>/dod.md`:

```
## Task
<2–4 sentences: what, for whom, why, out of scope>

## Definition of Done
- [ ] D1 [auto] `pytest tests/test_x.py` — endpoint returns 200 for valid input
- [ ] D2 [judge] error messages tell the user how to fix the problem
- [ ] D3 [manual] PM signs off on the copy
```

Put reusable knowledge in `context.md`. Put helper scripts (Python) in `scripts/` and any skill notes in `skills/`. Then run `surmatch advance`. If it lists blockers, keep grilling.

## Stage 2: tests (what done looks like)

Write the tests or checks that the `[auto]` commands run. They should **fail now**, before implementation. Show the user the DoD and tests, then ask: "Is this what done means?" Only the user confirms (`surmatch confirm`). Never confirm on their behalf. After confirming, offer `surmatch save-template <name>` so the next similar task starts here.

## Stage 3: implement

Build the smallest change that satisfies the DoD. Do not change the DoD silently. If it turns out to be wrong, tell the user, edit `dod.md`, and get their agreement first.

## Stage 4: verify

Run `surmatch verify`. It runs every `[auto]` item.
- For each `[judge]` item, record your verdict with evidence: `surmatch mark D2 pass --evidence "..."`. Then ask the user to accept it (`--by user`). If you cannot decide, say so and let the user decide.
- `[manual]` items: ask the user, who runs `surmatch mark D3 pass --by user`.
- Report the final `surmatch verify` output. The task is done only when it exits 0.

## Autonomous mode (benchmarks, CI, triggers)

When no human is present, use `surmatch init <task> --auto`. Write the DoD from the task text and grill yourself against the checklist above. Then run `surmatch advance` and `surmatch confirm --auto`. In this mode, `[manual]` items are not allowed and your `[judge]` verdicts count. The gate still applies: write tests before code.
