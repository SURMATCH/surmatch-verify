# DoD: example-api-endpoint

## Task
Add an HTTP endpoint that returns JSON for API clients. Done when it answers with the right status and body, bad input is rejected clearly, and existing endpoints keep working. Out of scope: auth, rate limiting.

## Definition of Done
- [ ] D1 [auto] `python3 .surmatch/$(cat .surmatch/current)/scripts/check_endpoint.py http://localhost:8000/health 200` — endpoint answers with the expected status
- [ ] D2 [auto] `python3 -m pytest -q` — existing and new tests pass (no regressions)
- [ ] D3 [judge] error responses say what was wrong and how to fix it
