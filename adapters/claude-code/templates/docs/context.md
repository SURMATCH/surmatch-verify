# Context: docs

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

- Grill: the reader (new user, operator, contributor), what they already know, the outcome they need, and the house style.
- If the project has a doc template, add `python3 ~/.surmatch/checks/check_docs.py template <template.md> <doc.md>`.
- For an edit to an existing doc, D1 and D2 may pass already: allow them at confirm and add a check that fails until the new section exists.
