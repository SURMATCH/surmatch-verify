# Templates

A template is a folder, kept by default in `~/.surmatch/templates/<name>/` (set `$SURMATCH_HOME` to move it):

```
dod.md        # confirmed Task + DoD; checkboxes reset to [ ]
context.md    # reusable knowledge: decisions, gotchas, which grill questions are already answered
scripts/      # Python helpers that [auto] items call (stdlib preferred)
skills/       # optional agent skill notes for this kind of task
```

- Save a template after `confirm`: `surmatch save-template <name>`. Unconfirmed DoDs are refused.
- Reuse it: `surmatch init <task> --from <name>`. The task still starts at **define**, so the agent re-grills only what the template does not already answer.
- Starter templates, one per task type, are installed into `~/.surmatch/templates/` by `install.sh` and by the Claude Code plugin. Your own templates with the same name are never overwritten. Each one has `TODO` placeholders that block `surmatch advance` until the agent fills them in for the real task.

| Template | For | Must-have proof |
|---|---|---|
| [bug-fix](../templates/bug-fix) | A defect | A repro test that fails before the fix |
| [refactor](../templates/refactor) | Restructuring | Existing tests pass unedited; API unchanged |
| [performance](../templates/performance) | Speed or resources | Baseline, target, and `scripts/check_time.py` |
| [ui-feature](../templates/ui-feature) | Screens and components | Viewport tests, screenshots, user approval |
| [docs](../templates/docs) | Documentation | Doc checks, and every sample run |
| [research](../templates/research) | Questions, no code | A report whose claims cite sources |
| [example-api-endpoint](../templates/example-api-endpoint) | HTTP endpoints | Status check and no regressions |
