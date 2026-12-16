# Surmatch Verify

Make any AI agent agree on **what done means** before it writes code, then prove it.

1. **Define**: the agent grills you until the task is clear and every Definition-of-Done item has a verify method (`[auto]` command, `[judge]`, `[manual]`).
2. **Tests**: the agent writes checks that show what done looks like. You confirm.
3. **Implement**: edits are blocked until stage 2 is confirmed (hard gate).
4. **Verify**: auto checks run, the agent judges the rest with evidence, and you make the final call.

Save a confirmed task as a template and start the next one from it.

See [before and after surmatch](docs/use-cases.md) for three examples: a bug fix, a feature and a speed-up.

## Install

Prebuilt binaries ship for Linux (x64, arm64), macOS (x64, arm64) and Windows (x64, run `install.sh` from Git Bash). Other platforms build from source with Rust ([rustup.rs](https://rustup.rs)). The prebuilt checks need Python 3.

```sh
git clone https://github.com/SURMATCH/surmatch-verify && cd surmatch-verify
./install.sh        # installs `surmatch` to ~/.local/bin and copies checks to ~/.surmatch/checks
```

## Connect your agent

Step-by-step install and usage for each agent is in [docs/adapters.md](docs/adapters.md):
[Claude Code](docs/adapters.md#claude-code) · [Claude desktop app](docs/adapters.md#claude-desktop-app) · [Gemini CLI](docs/adapters.md#gemini-cli) · [OpenCode](docs/adapters.md#opencode) · [Codex and custom agents](docs/adapters.md#codex-and-custom-agents) · [Cursor](docs/adapters.md#cursor) · [any agent, by hand](docs/adapters.md#any-agent-by-hand).

Quickest start (Claude Code), no other install needed because the plugin bundles the CLI:

```
/plugin marketplace add SURMATCH/surmatch-verify
/plugin install surmatch-verify@surmatch
```

Then run `/sm-start my-task`.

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

More docs: [workflow](docs/workflow.md) · [templates](docs/templates.md) · [checks](docs/checks.md) · [progress UI](docs/progress-ui.md) · [automation](docs/automation.md).

## License

[CC BY-NC-SA 4.0](LICENSE): free to use, share and adapt for non-commercial purposes, with attribution, under the same license.
