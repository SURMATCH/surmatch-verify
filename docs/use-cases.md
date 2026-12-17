# Use cases: the same agent, with and without surmatch

We gave Claude Code (Sonnet) the same tasks twice: once on its own, once with the surmatch plugin. Each task was run 3 times per arm in a fresh copy of a small project. Each run was scored on hidden acceptance tests the agent never saw. A simulated product owner, which only answers what it is asked, was available to both arms. The projects and companies are made up.

These are the three clearest results. On simple, fully specified tasks (a bug fix, a feature from a written spec, a speed-up, refund rules), both arms passed every time, and surmatch cost about twice as much.

| Use case | Without surmatch | With surmatch | Cost per run |
|---|---|---|---|
| 1. Weekly incident reports, from a saved template | 0 of 3 correct | **3 of 3 correct** | $0.05 → $0.11 |
| 2. Product launch page with brand CI | 0 of 3 correct | **2 of 3 correct** | $0.08 → $0.18 |
| 3. Accounting export for Excel | 2 of 3 correct | **3 of 3 correct** | $0.05 → $0.11 |

## 1. The same report, the same way, every time

**The task:** write this week's incident report from Slack notes. The team has a house format, and the notes use Bangkok time while reports use UTC. We ran three different incidents, each in a new session.

**Without surmatch**, each report came out a little different, and none passed the team's checks:

```
**Severity:** TBD (not stated in notes; to be confirmed)
- 10:40 — Latency back to normal, resolved
```

**With surmatch**, the agent started from the team's saved `incident-report` template, which holds the format check, the severity rule and the UTC rule. All three reports passed:

```
**Severity:** SEV2
- 10:40 — Resolved
```

**Why it matters:** a template turns "how we do this here" into checks the agent must pass. You agree on the format once, with `/sm-save`, and every later report follows it without anyone re-explaining it.

## 2. A launch page that does what marketing asked

**The task:** build the Nova 15 launch page from a brief. The brief says "marketing owns the launch details". Marketing's requirements were known only to the product owner: a "Pre-order" button that stays on screen on phones, a trade-in banner, monthly prices, a ship date. The page also had to pass the company's brand CI.

Both arms asked the product owner about the offer and the call to action. Only the surmatch arm kept asking "What else must be true for you to accept this?", and so it learned that the Pre-order button must stay visible on phones.

| Without surmatch | With surmatch |
|---|---|
| ![Without surmatch: no Pre-order button on screen](img/launch-without-surmatch.png) | ![With surmatch: the Pre-order button stays at the bottom](img/launch-with-surmatch.png) |
| No way to buy without scrolling to the end. | The Pre-order button stays at the bottom. |

**Why it matters:** the requirements nobody writes down are the ones that send work back. Surmatch records each answer as a requirement, and `surmatch confirm` refuses until every requirement has a check.

## 3. An export the accountant can open

**The task:** "Accounting needs a CSV export of invoices." The accountant uses Excel with German settings, which only the product owner knew.

**Without surmatch**, one run in three produced this. Excel shows "MÃ¼ller" because the file has no BOM, and the rows are not in date order:

```
Invoice;Date;Customer;Total
A-2;09.03.2026;Müller GmbH;1234,50
A-1;01.02.2026;Kai;10,00
```

**With surmatch**, two runs asked who opens the file and with what, the third learned it from "What else must be true for you to accept this?", and every run passed: semicolons, a BOM for Excel, DD.MM.YYYY dates, comma decimals, oldest first.

**Why it matters:** "works on my machine" is not done. Surmatch's grill asks who uses the output and with which tool, before any code is written.

## What it costs

Surmatch adds the interview, the tests written first and the final check, so each run costs about twice as much and takes about twice as long. On a simple, fully specified task, that buys nothing. On a task with unstated requirements, a house format or company CI, it is the difference between work you can ship and work that comes back.

Try it: see [adapters.md](adapters.md) to connect your agent.
