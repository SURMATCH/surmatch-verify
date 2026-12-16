# Adapters

Every adapter embeds `core/WORKFLOW.md` verbatim and calls the same `surmatch` binary.

## Install the CLI first

Claude Code users can skip this: the plugin bundles the CLI. For other agents, `install.sh` copies the prebuilt binary for Linux, macOS (x64, arm64) or Windows (x64, from Git Bash) to `~/.local/bin`, or builds it with Rust ([rustup.rs](https://rustup.rs)) on other platforms. The prebuilt checks need Python 3.

```sh
git clone https://github.com/SURMATCH/surmatch-verify ~/surmatch-verify
~/surmatch-verify/install.sh   # installs `surmatch` and copies checks to ~/.surmatch/checks
export SM=~/surmatch-verify    # used in the commands below
```

Then run the steps for your agent **from the root of the project you want to work on**.

| Agent | Hard gate |
|---|---|
| Claude Code (CLI or desktop app Code tab) | The `PreToolUse` hook blocks Edit/Write (exit 2). When the agent runs `surmatch confirm` or `mark --by user`, the hook forces a **user permission prompt**, so the agent cannot confirm for you. |
| Gemini CLI | The `BeforeTool` hook blocks writes (exit 2). There is no "ask" prompt for confirm. |
| OpenCode | The plugin throws on blocked edits. |
| Codex / custom agents | Git pre-commit hook. |
| Cursor | Git pre-commit hook. |

## Claude Code

Install from the marketplace, inside Claude Code. The plugin bundles the CLI, so nothing else is needed:

```
/plugin marketplace add SURMATCH/surmatch-verify
/plugin install surmatch-verify@surmatch
```

Or load it from your clone for one session: `claude --plugin-dir $SM/adapters/claude-code`.

Use:

- `/sm-start add-health-endpoint` starts a task and the grill-me interview.
- `/sm-confirm` approves the DoD and tests (you must accept the permission prompt).
- `/sm-verify` runs every DoD item and asks you to accept the judged ones.
- `/sm-save api-endpoint` saves the confirmed task as a template.
- `/surmatch-band` shows or hides the progress band above the prompt.

## Claude desktop app

Use the **Code** tab. It runs Claude Code, so the plugin, its hooks, the `/sm-*` commands and the bundled CLI all work there.

1. Open the **Code** tab and start a session in your project folder. Use a local or SSH session: plugins do not load in WSL, and user-scope plugins do not carry into cloud sessions.
2. In the prompt box, type `/plugin marketplace add SURMATCH/surmatch-verify`.
3. Click **+** next to the prompt box, choose **Add plugins**, and install **surmatch-verify**. You can also type `/plugin install surmatch-verify@surmatch`.
4. Use it the same way as in Claude Code: `/sm-start add-health-endpoint`, then `/sm-confirm`, `/sm-verify` and `/sm-save`.

### Cowork

1. Open **Customize** → **Plugins** → **Add marketplace**, and enter `SURMATCH/surmatch-verify`.
2. Install **surmatch-verify** from the marketplace.
3. In a Cowork task, type `/sm-start add-health-endpoint`, or say "Start a surmatch task called add-health-endpoint".

Cowork loads the skill, commands and hooks. The progress band is a Claude Code feature and does not show in Cowork. The **Chat** tab ignores hooks, so it has no edit gate there: use the Code tab or Cowork.

## Gemini CLI

Install:

```sh
cp $SM/adapters/gemini/GEMINI.md .          # or append it to your GEMINI.md
mkdir -p .gemini
cp $SM/adapters/gemini/settings.json .gemini/settings.json   # or merge its "hooks" key into yours
```

Trust the project folder when Gemini asks: Gemini ignores a project's `.gemini/settings.json`, and so the edit gate, in untrusted folders.

Use: ask "Start a surmatch task called add-health-endpoint". The agent runs `surmatch init`, interviews you, then walks the stages. Say "confirm" when the DoD and tests look right, and the agent runs `surmatch confirm`.

## OpenCode

Install:

```sh
mkdir -p .opencode/plugin
cp $SM/adapters/opencode/surmatch.js .opencode/plugin/
cp $SM/adapters/agents-md/AGENTS.md .       # or append it to your AGENTS.md
```

Use: same as Gemini CLI. Progress shows as a toast after each tool call (`SURMATCH_BAND=off` turns it off).

## Codex and custom agents

Install:

```sh
cp $SM/adapters/agents-md/AGENTS.md .       # or append it to your AGENTS.md
cp $SM/adapters/git/pre-commit .git/hooks/ && chmod +x .git/hooks/pre-commit
```

Use: ask "Start a surmatch task called add-health-endpoint". These agents have no edit hook, so the pre-commit hook is the gate: it refuses commits of non-test files until you run `surmatch confirm`.

## Cursor

Install:

```sh
mkdir -p .cursor/rules
cp $SM/adapters/cursor/surmatch.mdc .cursor/rules/
cp $SM/adapters/git/pre-commit .git/hooks/ && chmod +x .git/hooks/pre-commit
```

Use: in Agent mode, ask "Start a surmatch task called add-health-endpoint". The rule loads the workflow, and the pre-commit hook enforces the gate.

## Any agent, by hand

You can drive the workflow yourself from a terminal with any agent, or none:

```sh
surmatch init add-health-endpoint     # stage 1: define the DoD in .surmatch/<task>/dod.md
surmatch advance                      # stage 2: write tests
surmatch confirm                      # you approve, then implement
surmatch verify                       # run every DoD item
surmatch status                       # where am I?
```

For progress UIs (the band above the prompt, toasts, `surmatch watch`), see [progress-ui.md](progress-ui.md).

## Limits

- Hooks gate file-edit tools. An agent that writes files through shell commands (`echo > file`) gets past the edit hook, but the pre-commit hook still catches it at commit time.
- Only Claude Code can force a human prompt when the agent runs `confirm`. For other agents, the "only the user confirms" rule is enforced by instruction alone.
