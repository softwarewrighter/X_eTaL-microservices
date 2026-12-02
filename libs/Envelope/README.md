# Envelope

What travels with every transaction between services, and what can
come back: the envelope's fields (ids, trace, class, deadline,
idempotency key, routing epoch, cohort) as columns, the five classes
and the five typed outcomes of a remote call as named codes, deadline
checks, the effect guard that keeps tests from causing what they test,
and duplicate detection by idempotency key.

```
"tx:" u_se< "Envelope"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Envelope.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples |
| [`demos/`](demos/) | `checkout.xtl`: a checkout calls Payments, with failures, retries, a heartbeat and a shadow copy; each order that should pay pays once |
| [`tests/`](tests/) | reg-rs baselines: `envelope.xtl` (fields, calls, retries, deadlines), `outcomes.xtl` (outcomes, retries, the guard, the idempotent consumer), the pinned export types (`types.rgt`) and the demo (`demo-checkout.rgt`) |

```bash
just demo Envelope       # run its demo
just run-lib Envelope    # run its test programs
just test Envelope       # check every baseline
```
