# Surmatch Verify

Make any AI agent agree on **what done means** before it writes code, then prove it.

1. **Define**: the agent grills you until the task is clear and every Definition-of-Done item has a verify method (`[auto]` command, `[judge]`, `[manual]`).
2. **Tests**: the agent writes checks that show what done looks like. You confirm.
3. **Implement**: edits are blocked until stage 2 is confirmed (hard gate).
4. **Verify**: auto checks run, the agent judges the rest with evidence, and you make the final call.

Save a confirmed task as a template and start the next one from it.

## Install

Needs Rust ([rustup.rs](https://rustup.rs)) and Python 3.

```sh
git clone https://github.com/SURMATCH/Surmatch-verify && cd Surmatch-verify
./install.sh        # builds the `surmatch` CLI and copies checks to ~/.surmatch/checks
```

## Connect your agent

| Agent | Setup | Hard gate |
|---|---|---|
| Claude Code | `claude --plugin-dir adapters/claude-code` | Hook blocks edits; `confirm` needs your approval |
| Gemini CLI | Copy `adapters/gemini/GEMINI.md` into your repo, merge `adapters/gemini/settings.json` into `.gemini/settings.json` | Hook blocks edits |
| OpenCode | Copy `adapters/opencode/surmatch.js` to `.opencode/plugin/` and `adapters/agents-md/AGENTS.md` to your repo | Plugin blocks edits |
| Codex / custom | Copy `adapters/agents-md/AGENTS.md` into your repo | Git pre-commit hook |
| Cursor | Copy `adapters/cursor/surmatch.mdc` to `.cursor/rules/` | Git pre-commit hook |
| Any agent | `cp adapters/git/pre-commit .git/hooks/` | Refuses commits of non-test files before confirm |

## Use

```sh
surmatch init add-health-endpoint     # stage 1: define the DoD
surmatch advance                      # stage 2: write tests
surmatch confirm                      # you approve → implement
surmatch verify                       # run every DoD item
surmatch save-template api-endpoint   # reuse next time
```

DoD items live in `.surmatch/<task>/dod.md`:

```
- [ ] D1 [auto] `pytest tests/test_health.py` — endpoint returns 200
- [ ] D2 [judge] error messages are user-friendly
- [ ] D3 [manual] PM signs off on copy
```

`surmatch verify --ci` exits non-zero unless every item passed, so it can run in CI. The full protocol the agents follow is in `core/WORKFLOW.md`; a sample template is in `templates/example-api-endpoint/`.
