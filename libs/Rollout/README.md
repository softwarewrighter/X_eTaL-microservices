# Rollout

Which version of a service a transaction goes to, and when a rollout
moves on or rolls back: traffic split by weights, stable A/B cohorts by
a hash of a key, shadow execution, canary schedules and blue/green
switches, and the rollback decision P' = f(P, M, H) as a pure step with
a minimum sample, a threshold and hysteresis. Built on Balance (its
smooth weighted round robin and its hash).

```
"ro:" u_se< "Rollout"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Rollout.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples |
| [`demos/`](demos/) | `canary.xtl`: a canary at 1000 tx/s for a good, a mediocre and a regressing candidate |
| [`tests/`](tests/) | reg-rs baselines: `page13.xtl` (the research's deployment simulator), `policy.xtl` (the decision), `cohort.xtl` (A/B cohorts and routing), the pinned export types (`types.rgt`) and the demo (`demo-canary.rgt`) |

```bash
just demo Rollout       # run its demo
just run-lib Rollout    # run its test programs
just test Rollout       # check every baseline
```
