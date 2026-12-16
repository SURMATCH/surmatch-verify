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
- Example: [templates/example-api-endpoint](../templates/example-api-endpoint).
