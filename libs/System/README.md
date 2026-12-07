# System

A distributed application as data: hosts on a grid, services and their
versions, instances placed on hosts, the calls between services and
the clients that send the workload, as tables of Ints with named
columns; each version's code as a function over a batch of requests.
Its checks (instances on down hosts, services with nothing up, cycles,
fan-out, hosts over capacity, bad entries), a client's path, and
running it for windows of the workload as a pure, seeded simulation
with Rollout, Balance and Envelope. It is the model behind the live
demo's studio.

```
"sy:" u_se< "System"
```

| Directory | What |
| --------- | ---- |
| [`src/`](src/) | the library, `System.xtl` |
| [`docs/`](docs/README.md) | the reference: every function, its type, examples |
| [`demos/`](demos/) | `deployment.xtl`: A -> B -> C on three hosts, ten windows with B's new version at 0 % and at 25 %, then a host down |
| [`tests/`](tests/) | reg-rs baselines: `checks.xtl` (the description, its checks, paths), `run.xtl` (windows: instances, clients, a host down, a split, timeouts), the pinned export types (`types.rgt`) and the demo (`demo-deployment.rgt`) |

```bash
just demo System       # run its demo
just run-lib System    # run its test programs
just test System       # check every baseline
```
