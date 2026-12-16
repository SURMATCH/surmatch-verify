# Progress UI

You can follow a task without reading the agent's output. Every UI reads the same `surmatch status --json` snapshot: the stage, the item counts, the blockers and the next step. `surmatch status --line` gives the same thing as one line of text.

| Agent | Where it shows | Turn off / on |
|---|---|---|
| Claude Code | **Band above the prompt** (`adapters/claude-code/band/register.tsx`): `● surmatch greet · 3/4 implement · ◆ 1/3 M2 Summary card · ✓ 1/3 · ✗ 1 · ? 1 need you`. The ◆ part is the plan: milestones done out of total, then the one being worked on. **Details** lists each milestone (◆ done, ◇ to do) and each DoD item. **Confirm DoD** (stage 2) and **Accept D2** (judge/manual items) run the CLI straight from your click, so no agent is in between. After it succeeds, the band tells the agent in a short message, so the agent continues without asking you again or rerunning the command. **Verify** runs `/sm-verify`. | **Hide** shrinks it to one line with a **Show** button, for this session. `/surmatch-band off` turns it fully off and `/surmatch-band on` brings it back (`/surmatch-band` toggles). That choice is remembered across sessions. |
| Claude Code (status line) | Add `"statusLine": {"type": "command", "command": "surmatch status --line"}` to `~/.claude/settings.json` | Remove that setting |
| OpenCode | A pop-up message whenever progress changes (`adapters/opencode/surmatch.js`) | `SURMATCH_BAND=off` |
| Codex, Cursor, Gemini CLI, custom agents | `surmatch watch` in a split terminal or tmux pane prints a new line whenever progress changes | Close the pane |

The band only appears while a task is active. It refreshes after any tool call that mentions `surmatch` and at the end of each turn.

Milestones come from `.surmatch/<task>/plan.md`, one per line: `- [ ] M1 what gets built (D1, D2)`. The agent writes the plan before you confirm and ticks each line `[x]` when its DoD items pass. `surmatch status --json` returns them as `plan` (`total`, `done`) and `milestones` (`id`, `desc`, `done`, `items`), and `--line` adds `◆ done/total milestones`.
