# Workflow

The protocol that agents follow is [core/WORKFLOW.md](../core/WORKFLOW.md). This page covers the CLI and the rules the CLI enforces.

| Command | Does | Refuses when |
|---|---|---|
| `init <task> [--from T] [--auto]` | creates `.surmatch/<task>/` and makes it the active task | the name is invalid, the task already exists, or the template is unknown |
| `status [--json\|--line]` | shows the stage, the items, the blockers and the next step. `--json` and `--line` feed the progress UIs and print `{"active":false}` or nothing when no task is active | there is no active task (plain form only) |
| `watch` | prints a new line whenever progress changes, for a split pane | n/a |
| `advance` | define → tests | the DoD has blockers (Task is empty or TODO, an item has no method, an `[auto]` item has no command, an id is duplicated, there are no items) |
| `confirm [--auto] [--allow-passing D1,D2]` | tests → implement, and locks the DoD, task scripts and test files. Run again later to re-lock after an agreed change | the stage is not tests (or later); `--auto` on an interactive task; `[manual]` items in auto mode; an `[auto]` item already passes and is not listed in `--allow-passing` |
| `gate [path\|--stdin\|--staged]` | exits non-zero if an edit is not allowed yet | n/a. With no active task it always allows. With corrupt state it fails closed |
| `verify [--ci]` | runs `[auto]` items and reports every item. Exits 0 only when done. `--ci` prints JSON | the task is not confirmed yet; a locked file (DoD, task script, test) changed since confirm |
| `mark <id> pass\|fail [--by agent\|user] [--evidence]` | records a `[judge]` or `[manual]` result | the item is `[auto]`; `[manual]` not marked by the user; an agent mark without evidence |
| `save-template <name> [--force]` | copies dod.md (checkboxes reset), context.md, scripts/ and skills/ | the task is unconfirmed, or the template exists and `--force` was not given |
| `templates` | lists the templates | n/a |

## Who decides what passes

- `[auto]`: passes when the command exits 0.
- `[judge]`: the agent marks it with evidence, and it shows as **AWAITING USER** until the user marks it `--by user`. In auto mode the agent's verdict counts.
- `[manual]`: only the user can mark it.

## What the gate allows

| Stage | What may be edited |
|---|---|
| define | `.surmatch/` only |
| tests | `.surmatch/` and test files (`tests/`, `test/`, `spec/`, `__tests__/`, `test_*`, `*_test.*`, `*.test.*`, `*.spec.*`) |
| implement and later | everything |

Files outside the project are never gated.
