# Use cases: before and after surmatch

Working with an AI agent is fast until you have to check its work. Surmatch moves that checking to the start: you agree on what done means, the agent writes the proof first, and it can't edit code until you confirm. These three examples are illustrations of the workflow, not measured results.

## 1. Fixing a bug you can trust

| | Before | After |
|---|---|---|
| Start | "Fix the double charge on retry." The agent starts editing right away. | The agent asks 4 questions: how to reproduce it, which CI runs, what must not change. |
| Proof | The agent says "fixed" and the tests pass, because it edited the test too. | A failing test that reproduces the double charge is written first. Confirm refuses a test that already passes. |
| Risk | The bug comes back in production a week later. | The test and the DoD are locked at confirm. If the agent changes them, verify fails. |
| Review | You read the whole diff to find out what really changed. | You read a checklist: each DoD item with its evidence. |

## 2. Building a feature without rework

| | Before | After |
|---|---|---|
| Start | A one-line prompt, then 3 rounds of "that's not what I meant". | One grill session turns the idea into 5 DoD items you agreed to. |
| Plan | You don't see the plan until the code is written. | plan.md lists 2 to 6 milestones, shown in the status bar as the agent works. |
| Done | "Done" means the agent stopped. | Done means every DoD item passed: auto checks ran, the agent showed evidence and you accepted it. |
| Next time | You start again from a blank prompt. | Save the task as a template and start the next feature from it. |

## 3. Making it faster, with numbers

| | Before | After |
|---|---|---|
| Goal | "Make the import faster." | "Median import of the 10k-row file is under 2 s, measured over 5 runs." |
| Proof | "It feels faster now." | The performance template's check_time.py measures it, and it fails before the change. |
| Team | Reviewers take the claim on trust. | CI runs the same check, so the number holds after merge. |

## What changes

- **Trust:** done is a list you agreed to, with evidence for each item, not the agent's word.
- **Less risk:** edits are blocked until you confirm, and the goalposts are locked.
- **Speed:** fewer rounds of rework, and review becomes reading a checklist.

Try it: see [adapters.md](adapters.md) to connect your agent.
