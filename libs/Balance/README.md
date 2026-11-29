# Balance

Which instance of a service gets the next request: weighted least cost
over measurements, round robin, smooth weighted round robin, least
outstanding requests, the power of two choices and consistent hashing
on a ring, with a count of how a workload spreads, to compare them.
Seeded choices come from X_eTaL-libraries' Random.

```
"lb:" u_se< "Balance"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `Balance.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples |
| [`demos/`](demos/) | `compare.xtl`: the research's five instances and 40 requests under each algorithm |
| [`tests/`](tests/) | reg-rs baselines: `page15.xtl` (the research's least-cost balancer), `algorithms.xtl`, `ring.xtl` (what moves when an instance leaves), the pinned export types (`types.rgt`) and the demo (`demo-compare.rgt`) |

```bash
just demo Balance       # run its demo
just run-lib Balance    # run its test programs
just test Balance       # check every baseline
```
