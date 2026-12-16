---
description: Start a task with surmatch — grill me until the task and DoD are clear
argument-hint: <task-name> [what you want built]
---
Follow the surmatch skill. First run `surmatch status`. If a task is active and not done, tell me its name and stage, and ask whether to continue it or start a new one (the old one stays in `.surmatch/` and can be resumed later). Run `surmatch templates` and offer any matching template. As soon as you know the new task's name, run `surmatch init`, so the status bar switches to it, then grill me. Task: $ARGUMENTS

Grill me one question at a time, each with your recommended answer, until `surmatch advance` passes.
