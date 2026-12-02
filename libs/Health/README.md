# Health

Whether a service, and a path through services, is healthy: the five
levels (liveness, readiness, dependency, path, semantic), heartbeat
transactions interleaved with the domain workload, each a known input
with an expected output, their verification (correct and in time) and a
health summary over a window per service or per path. Built on
Envelope (heartbeats are its class `tx:Heartbeat`).

```
"hl:" u_se< "Health"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Health.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples |
| [`demos/`](demos/) | `pipeline.xtl`: a minute of Gateway -> Pricing -> Orders, every process up, while heartbeats find a wrong price, a slow service and lost replies |
| [`tests/`](tests/) | reg-rs baselines: `levels.xtl` (the levels, assessing a summary), `heartbeats.xtl` (interleaving, probes, envelopes, verdicts, windows), the pinned export types (`types.rgt`) and the demo (`demo-pipeline.rgt`) |

```bash
just demo Health       # run its demo
just run-lib Health    # run its test programs
just test Health       # check every baseline
```
