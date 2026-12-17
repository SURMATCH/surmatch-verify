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

Start with `surmatch init <task>` or `surmatch init <task> --from <template>`. Run `surmatch templates` first and offer a matching template. A template holds the team's agreed rules: keep every DoD item and everything in its context.md, fill in the TODOs and add what this task needs. `surmatch confirm` refuses a DoD that dropped or retyped a template item.

**From a template, take the fast path.** The template already answered the grill and holds the checks: fill in only its TODOs from this task's inputs, ask only the acceptance question, use the template's scripts as the tests (do not write new ones), and follow its context.md exactly. Then run the stage commands together in one shell call, for example `surmatch advance && surmatch confirm`. Starter templates exist for each task type below (`bug-fix`, `refactor`, `performance`, `ui-feature`, `docs`, `research`).

**Name the task type and size first**, and say them in your first message so the user can correct them. They decide how hard to grill and what counts as proof:

| Type | The DoD must include |
|---|---|
| Feature | Tests for the new behavior and its edge cases, plus the existing suite (no regressions) |
| Bug fix | A test that reproduces the bug and fails now, plus the existing suite |
| Refactor | The existing tests, unchanged, still pass; public API and behavior unchanged |
| Performance | A baseline measured now, a target number, and the same measurement after |
| UI | Behavior tests at the target viewports, plus `[judge]` on look and copy with screenshots |
| Data or ML | A fixed eval set, metric thresholds, and no leak between train and eval data |
| Infra or deploy | A dry run or plan output, a rollback step, and a check in staging before production |
| Docs | The prebuilt doc checks (spacing, template, links), plus `[judge]` on accuracy |
| Research | No code: a report whose claims cite sources, judged with `[judge]` and accepted by the user |

Size sets the depth. **Small** (a typo, a one-line fix, a config value): ask only what you cannot see in the code, often one question, and keep the DoD to 1–3 items. **Medium** (a feature or fix in a few files): the full checklist below. **Large** (new app, migration, cross-team change): the full checklist, and split it into several tasks when one DoD would pass 8 items.

**Survey the project before the first question.** Read what already answers background questions: CI workflows (`.github/workflows/`, `.gitlab-ci.yml` and similar), build and test scripts (`package.json`, `Makefile`, `pyproject.toml`, `Cargo.toml`), linters and formatters, existing tests, `README`, and agent instructions (`CLAUDE.md`, `AGENTS.md`). Open the interview with a short summary of what you found, so the user only corrects it instead of explaining it from scratch. If the folder is empty or new, say so and ask the background questions instead.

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

Background (the project around the task):
- **CI:** Which CI runs, and which of its checks must pass? Should this task add new checks to CI? If there is no CI, should there be?
- **Conventions:** Which lint, format, type-check and test commands does the project use? Which coverage target? Any commit, branch or PR rules?
- **Environment:** Where does it run or deploy (browser, server, mobile, OS, runtime versions)? Any staging or release steps?
- **Dependencies:** Which libraries or services are allowed, required or banned? Any existing code to reuse?
- **People:** Who uses it, who reviews or approves it, and who signs off on `[manual]` items?
- **Data and risk:** What data does it touch (personal, payment, secrets)? What security, privacy or compliance rules apply?

The task itself:
- What does "done" look like to the user? What would make them reject it?
- What inputs and edge cases matter? What must not break (regressions)?
- How is each item proven? What exact command or check proves it?
- What constraints apply: performance, security, compatibility, deadlines?
- What is explicitly out of scope?

Hidden requirements (the ones that cause rework; ask every one that fits the output):
- **Consumer:** Who or what uses the output, with which tool and settings (Excel in another locale, a phone, a screen reader, another service)? That decides formats and encodings.
- **Exact formats:** File and field names, headers, column order, date, number and currency formats, rounding, encoding, units, time zones.
- **Business rules:** Limits, caps, time windows, thresholds, which statuses or records are included or left out, sort order.
- **Failure behavior:** Retries, timeouts, duplicates, partial failure, and what the user sees when something goes wrong.
- **UI:** Each viewport (phone and desktop) and state (loading, empty, error); what must stay visible; the exact copy of buttons, banners, prices and legal text; brand rules.
- **Precedent:** Earlier examples of the same kind in the repo (previous reports, pages, exports, endpoints) are the house format. Match them exactly and turn the format into an `[auto]` check.

Ask in rounds of at most 5 questions, each with your recommended answer, and follow up on every answer that opens a new question.

**Show a sample when words are not enough.** When the output is visual or has an exact format, or an answer still leaves room for two readings, make a small sample and ask "Is this what you mean?": a wireframe or throwaway HTML prototype for UI, five real rows of an export, an example API request and response, a filled-in report, a proof of concept for a risky approach. Keep it in `.surmatch/<task>/samples/` (the gate allows it before stage 3). Once the user approves it, record it as a requirement (`- R4: matches samples/export.csv`) and prove it with a DoD item, such as an `[auto]` check that compares the output with the sample, or a `[judge]` with screenshots side by side. With no human present, show the sample to whoever answers the grill.

- **Always last:** "What else must be true for you to accept this?" Ask it after the other questions, and again after each answer that adds something, until nothing new comes back. The requirements nobody thought to ask about are the ones that cause rework.

Record every answer in `.surmatch/<task>/context.md` under `## Requirements`, one per line, in the user's own words: `- R1: Dates are DD.MM.YYYY`. Every requirement must be proven by at least one DoD item, which names it in brackets, like `(R1, R3)`. `surmatch confirm` refuses while any requirement is not covered.

Write the answers into `.surmatch/<task>/dod.md`:

```
## Task
<2–4 sentences: what, for whom, why, out of scope>

## Definition of Done
- [ ] D1 [auto] `pytest tests/test_x.py` — endpoint returns 200 for valid input
- [ ] D2 [judge] error messages tell the user how to fix the problem
- [ ] D3 [manual] PM signs off on the copy
```

When the project has CI, add an `[auto]` item that runs its checks locally (for example `npm run lint && npm test`), or a `[judge]` item that the CI run passes when it cannot run locally.

Record the background answers in `context.md` under `## Background` (CI, conventions, environment, dependencies, people, data). Put other reusable knowledge there too. Put helper scripts (Python) in `scripts/` and any skill notes in `skills/`. Then run `surmatch advance`. If it lists blockers, keep grilling.

## Stage 2: tests (what done looks like)

Write the tests or checks that the `[auto]` commands run. They must **fail now**, before implementation: `surmatch confirm` runs every `[auto]` item and refuses if one already passes. A check that is meant to pass already (a build or a regression suite) needs the user's explicit `--allow-passing D1,D3`. Also write the plan in `.surmatch/<task>/plan.md`: 2–6 milestones in build order, one line each, with the DoD items each one moves forward. Small tasks need at most one milestone.

```
- [ ] M1 Storage layer and its tests pass (D2, D3)
- [ ] M2 Add and delete entries in the UI (D4)
- [ ] M3 Monthly summary card (D4, D5)
```

Show the user the DoD, the tests and the plan, then ask: "Is this what done means?" Only the user confirms (`surmatch confirm`). Never confirm on their behalf. After confirming, offer `surmatch save-template <name>` so the next similar task starts here.

## Stage 3: implement

Work through `plan.md` in order and tick each milestone (`- [x]`) as soon as its linked items pass, so the status bar shows real progress. If the plan changes, edit it and tell the user: the plan is not locked, the DoD is. Build the smallest change that satisfies the DoD. `confirm` locked the DoD, the task's `scripts/` and every test file: if any of them changes, `surmatch verify` fails. Adding new tests is fine. If the DoD or a test turns out to be wrong, tell the user why, make the change, and have them run `surmatch confirm` again to re-lock. Never weaken a test to make it pass.

## Stage 4: verify

Run `surmatch verify`. It runs every `[auto]` item.
- For each `[judge]` item, record your verdict with evidence the user can check: a file path, a screenshot, a command and its output, or a cited source. "Looks good" is not evidence. `surmatch mark D2 pass --evidence "..."`. Then ask the user to accept it (`--by user`). If you cannot decide, say so and let the user decide.
- `[manual]` items: ask the user, who runs `surmatch mark D3 pass --by user`.
- Before reporting, read every requirement in context.md again and check the finished work against each one, not only the DoD wording.
- Report the final `surmatch verify` output. The task is done only when it exits 0.

## Autonomous mode (benchmarks, CI, triggers)

When no human is present, grill whoever knows the requirements instead of yourself: a product owner, an `ask` tool, an issue or ticket thread. Only answer a question yourself when nobody can. Run `surmatch templates` and, if one matches, `surmatch init <task> --from <template> --auto`; otherwise `surmatch init <task> --auto --no-template` (init refuses to guess while saved templates exist). Read the template's context.md and follow it. Chain surmatch commands in one shell call where you can (`surmatch advance && surmatch confirm --auto`): every extra turn re-reads the whole conversation. Write the DoD from the task text and grill yourself against the checklist above. Then run `surmatch advance` and `surmatch confirm --auto`. In this mode, `[manual]` items are not allowed and your `[judge]` verdicts count. The gate still applies: write tests before code.
