# Context: performance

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

- Measure the baseline before confirm and write it here: command, machine, data size, runs, median.
- Grill: which operation, which percentile (median, p95), which data size, and the target number.
- `scripts/check_time.py "<command>" <seconds> [runs]` runs a command and exits 1 when the median is above the limit.
- Baseline:
