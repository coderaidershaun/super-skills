# Integration Tests

Rust form and examples: read `test-kinds/integration-code.md`.

## Iron rule

**Real outside world. Full path. Anticipate reality.**

Job: prove binary works against real systems that it depends on. APIs, exchanges, DBs, message brokers, file system. Real wire format. Real time. Real failure.

IF everything is in-process, THEN contract test, not integration.

## Where integration tests live

`tests/integration/`. One file for each outside source, named after it: `coinbase_ws_feed`, `kraken_rest`, `postgres_roundtrip`. Real-funds runbooks live in `tests/integration/README.md`.

## In scope — what to anticipate

FOR EACH item that applies to this outside source: test it, OR write one line in test file that says why not. Skip items that do not apply (no market hours for a DB).

- **Real API call** — prefer sandbox endpoint for default runs
- **Real WebSocket** — subscribe, receive, disconnect, reconnect, resync from snapshot
- **Real DB** — schema migrations, roundtrip, transactional rollback, concurrent writers
- **Real time:**
  - Timeouts (slow server)
  - Retries with backoff
  - Exponential backoff jitter
  - Market hours / session boundaries
  - Daylight saving transitions
  - Clock skew between local + remote
- **Real serialization:**
  - Schema drift (server adds field)
  - Null vs missing vs empty string vs absent key
  - Unknown enum variants (forward compat)
  - Partial response (server cut connection mid-msg)
  - Truncated buffer / framing edge
  - Number precision (float vs decimal across wire)
  - Unicode in user-supplied fields
- **Real failure modes:**
  - 5xx + retry semantics
  - 429 rate limit + obey Retry-After
  - Partial fill / partial response
  - Duplicate message (idempotency check)
  - Out-of-order delivery (sequence gap detection)
  - Stale data (last-update-time check)

## Sandbox by default. Prod = explicit gate.

- Default run of integration tests hits sandbox / mock-server / paper-trade endpoints.
- Prod endpoint requires env var: `PROD_API=true`.
- CAUTION: Do not set `PROD_API=true` yourself unless person asks for that run. A prod run can change real data.
- Real funds requires extra gate: read `test-kinds/real-funds.md` IN FULL.

## Checklist

- [ ] Test lives in `tests/integration/`, one file for each outside source
- [ ] Hits real outside world (or sandbox of it)
- [ ] Anticipates time, serialization, failure modes
- [ ] Sandbox by default. `PROD_API=true` gates prod
- [ ] Errors carry context
- [ ] No mocks of services we do not own (use sandbox or stub at network layer)
