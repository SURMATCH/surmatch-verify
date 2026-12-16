# Adapters

Every adapter embeds `core/WORKFLOW.md` verbatim and calls the same `surmatch` binary. Install the binary first with `./install.sh`.

| Agent | Install | Hard gate |
|---|---|---|
| Claude Code | `claude --plugin-dir adapters/claude-code` (or add it to a marketplace). Provides the `surmatch` skill and the `/sm-start /sm-confirm /sm-verify /sm-save` commands. | The `PreToolUse` hook blocks Edit/Write (exit 2). When the agent runs `surmatch confirm` or `mark --by user`, the hook forces a **user permission prompt**, so the agent cannot confirm for you. |
| Gemini CLI | Copy `adapters/gemini/GEMINI.md` into the repo and merge `adapters/gemini/settings.json` into `.gemini/settings.json`. | The `BeforeTool` hook blocks writes (exit 2). There is no "ask" prompt for confirm. |
| OpenCode | Copy `adapters/opencode/surmatch.js` to `.opencode/plugin/`, and `adapters/agents-md/AGENTS.md` to the repo. | The plugin throws on blocked edits. |
| Codex / custom agents | Copy `adapters/agents-md/AGENTS.md` (or append it to yours). | Use the git pre-commit hook. |
| Cursor | Copy `adapters/cursor/surmatch.mdc` to `.cursor/rules/`. | Use the git pre-commit hook. |
| Any agent | `cp adapters/git/pre-commit .git/hooks/` | Refuses commits with non-test files staged before confirm. |

For progress UIs (the band above the prompt, toasts, `surmatch watch`), see [progress-ui.md](progress-ui.md).

Limits that apply to every adapter:
- Hooks gate file-edit tools. An agent that writes files through shell commands (`echo > file`) gets past the edit hook, but the pre-commit hook still catches it at commit time.
- Only Claude Code can force a human prompt when the agent runs `confirm`. For other agents, the "only the user confirms" rule is enforced by instruction alone.
