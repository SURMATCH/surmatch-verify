# Context: refactor

## Background

- CI:
- Conventions:
- Environment:
- Dependencies:
- People:
- Data and risk:

## Requirements

One line per answer from the grill, in the user's words, like `- R1: ...`. Each must be named by the DoD item that proves it.

## Notes

- Tests are locked at confirm, so a refactor that needs a test edit shows up in verify: ask the user to re-confirm only if the test was testing internals.
- D1 and D2 pass before the work: confirm with `--allow-passing D1,D2`. D3 is the item that must fail first.
- Grill: which modules, which public API must stay, any callers outside this repo.
