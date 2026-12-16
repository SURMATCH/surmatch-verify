# Automation

v1 keeps automation possible but ships no trigger runner. To run a saved template from cron, CI or any trigger:

```sh
surmatch init nightly-$(date +%F) --auto --from <template>
# the agent (headless) fills the DoD, writes tests, implements
surmatch advance && surmatch confirm --auto
surmatch verify --ci   # JSON on stdout, exit 0 only when every item passes
```

Auto mode forbids `[manual]` items, and the agent's `[judge]` verdicts count. Put the judgment rules in the template's `context.md` so every unattended run judges the same way.
