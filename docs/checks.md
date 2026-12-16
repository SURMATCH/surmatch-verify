# Prebuilt checks

Python stdlib scripts that DoD `[auto]` items can call. `./install.sh` copies them to `~/.surmatch/checks/`, and the Claude Code plugin installs them there at the start of each session. Each one exits 0 on pass, 1 on fail and 2 on bad usage.

## Unit test coverage

```
- [ ] D1 [auto] `pytest --cov=src --cov-report=json && python3 ~/.surmatch/checks/check_coverage.py coverage.json --min 90` — coverage >= 90%
```

| Tool | Report to pass |
|---|---|
| coverage.py / pytest-cov | `coverage json` → `coverage.json`, or `coverage xml` → `coverage.xml` |
| Jest / Vitest (Istanbul) | `coverage/coverage-summary.json` (reporter `json-summary`) |
| Rust | `cargo llvm-cov --json --summary-only > cov.json` |
| Go, C/C++ and others | `lcov.info`, or Cobertura XML (`gocover-cobertura`, `gcovr --xml`) |

## Documents

```
- [ ] D2 [auto] `python3 ~/.surmatch/checks/check_docs.py spacing docs/*.md` — consistent spacing
- [ ] D3 [auto] `python3 ~/.surmatch/checks/check_docs.py template docs/_template.md docs/report.md` — follows the report template
- [ ] D4 [auto] `python3 ~/.surmatch/checks/check_docs.py links docs/*.md --external` — no broken references or links
```

- **spacing** flags trailing whitespace, tabs, more than one blank line in a row, a missing final newline, extra blank lines at the end of the file, headings without a blank line before or after, and `#Title` with no space after `#`. Fenced code blocks are skipped.
- **template** checks each heading in the template file. It must appear in the document at the same level and in the same order. `*` is a wildcard, so `# *` matches any title. The document may also contain extra sections.
- **links** checks:
  - relative files and images exist;
  - `#anchors` exist (GitHub heading slugs, including `-1` for duplicate headings);
  - every `[text][ref]` has a matching `[ref]: url` definition.

  With `--external`, it also checks that http(s) URLs respond with a status below 400. It sends HEAD first and falls back to GET. Each URL is checked once per run.
