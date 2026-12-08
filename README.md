# X_eTaL-microservices

Microservices and distributed application architecture in X_eTaL (the
eXperimental Extensible Typed Array Language,
[softwarewrighter/X_eTaL](https://github.com/softwarewrighter/X_eTaL)):
service contracts, topologies, routing and load balancing, progressive
deployment (A/B, canary, shadow, rollback), resilience, sagas, event
sourcing, heartbeat transactions and tracing, written as X_eTaL
specifications and policies and run first as deterministic
simulations.

The question it explores: can an array-oriented functional language
describe a whole distributed system as executable, analyzable data, so
that the same specification can be simulated, deployed, monitored,
debugged and adapted?

- **Policies in X_eTaL, mechanisms in Rust.** Where a transaction goes,
  when a version is rolled back, when a breaker opens: pure X_eTaL
  functions over arrays. Networking and processes come later, from
  [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions).
- **Built on flow-based programming.** Components, ports and bounded
  connections come from
  [X_eTaL-FBP](https://github.com/softwarewrighter/X_eTaL-FBP) (J. Paul
  Morrison's FBP); this repository adds the service level above it
  (Chris Richardson's *Microservices Patterns*, Enterprise Integration
  Patterns). General functions come from
  [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries).

**[The live demo](https://softwarewrighter.github.io/X_eTaL-microservices/)**
-- the [progressive deployment simulator](https://softwarewrighter.github.io/X_eTaL-microservices/#simulator)
and every library's demos, editable and runnable in your browser
(WebAssembly), with each library's reference, source, types and
cross-reference.

## Status

New. The plan, the architecture decisions and the roadmap are in
[`docs/plan.md`](docs/plan.md); the research behind them is
[`docs/research.txt`](docs/research.txt) with its figures in
[`docs/research-figures.md`](docs/research-figures.md).

- [`docs/architecture.md`](docs/architecture.md) -- the four planes,
  components and services, the transaction envelope, failure outcomes
  and the three kinds of rollback
- [`docs/patterns.md`](docs/patterns.md) -- every pattern covered or
  planned (Richardson's catalog, Enterprise Integration Patterns,
  progressive deployment, what comes from FBP), and its status

## Libraries

| Library | Alias | What |
| ------- | ----- | ---- |
| [Topology](libs/Topology/) | `tp:` | a service topology as data: dependency cycles, an outage's blast radius, deployment order, orphans, redundant routes, pipeline finish times and the critical path |
| [Balance](libs/Balance/) | `lb:` | which instance gets the next request: weighted least cost over measurements, round robin, smooth weighted round robin, least outstanding, power of two choices, consistent hashing; how a workload spreads |
| [Rollout](libs/Rollout/) | `ro:` | which version gets a transaction: traffic split, stable A/B cohorts, shadow, canary and blue/green policies, and the rollback decision with a minimum sample and hysteresis |
| [Envelope](libs/Envelope/) | `tx:` | what travels with a transaction and what can come back: the envelope as columns (ids, trace, class, deadline, idempotency key, routing epoch, cohort), calls and retries, deadlines, the five typed outcomes and when to retry, the effect guard, the idempotent consumer |
| [Health](libs/Health/) | `hl:` | whether a service and a path are healthy: the five levels (liveness, readiness, dependency, path, semantic), heartbeats interleaved with the domain workload, their verification against known answers and budgets, summaries per service and per path over a window |
| [System](libs/System/) | `sy:` | a distributed application as data: hosts on a grid, services and their versions, instances on hosts, connections and clients as tables, each version's code a function over a batch; its checks (down hosts, services with nothing up, cycles, fan-out, capacity), a client's path, and running it for windows of the workload with Rollout, Balance and Envelope, per instance and per client |

Planned: Resilience,
Messaging, Sagas, Events, Trace ([`docs/plan.md`](docs/plan.md),
"Libraries").

## Demos

| Demo | What |
| ---- | ---- |
| [service-deployment](demos/service-deployment/) | the research's first proof of concept: services A -> B -> C, a canary of a new version of B among domain and heartbeat transactions, latency, throughput and correctness per version, and the bad version withdrawn automatically, by Rollout's error-rate decision or by Health's heartbeats (`just poc`) |

Each library has its own demos too (`just demo Name`).

## The live demo

<https://softwarewrighter.github.io/X_eTaL-microservices/>, in the same
form as X_eTaL-FBP's: the libraries down the side; for each, its demos
(press Run, then Edit the program and run it again), its reference,
its source, its exported types and a cross-reference (each export and
where it is used: other libraries, demos, the simulator). Every
library here, every X_eTaL-FBP library and every X_eTaL-libraries
library can be imported there with `u_se<`. The
[progressive deployment simulator](https://softwarewrighter.github.io/X_eTaL-microservices/#simulator)
(the research's pages 12 and 13) sets traffic, the candidate's share,
its error rate and the rollback limit, for a canary, an A/B test or a
shadow, and shows the split, the errors, the deployment state and a
canary advancing or rolled back, every number computed by its X_eTaL
program ([`site/simulator.xtl`](site/simulator.xtl), shown on the page
with links to the functions it calls) on Rollout. The
[first proof of concept](https://softwarewrighter.github.io/X_eTaL-microservices/#poc)
runs there too: pick a candidate version of service B and watch its
canary, window by window, until it is promoted or withdrawn. The
[studio](https://softwarewrighter.github.io/X_eTaL-microservices/#studio)
lays out a distributed application on one view: hosts on a grid, the
services' versions placed on them as instances, the calls between
services and the clients; select a part to change it (move an
instance, mark a host down, connect two services, set a weight or a
timeout), and X_eTaL checks the description at once; run it and the
System library sends the workload through, with the numbers on each
instance. The description it writes and runs is shown as X_eTaL.

```bash
just serve            # the site, rebuilt on change: http://127.0.0.1:8491/
just pages            # build it into pages/ (needs trunk and the wasm32 target)
just serve-pages      # preview pages/ at http://127.0.0.1:8491/X_eTaL-microservices/
just publish-pages    # publish pages/ as the gh-pages branch (the live site)
just test-site        # every demo and the simulator through the browser's engine
just simulator        # the simulator's X_eTaL program at the command line
```

## Build and test

Needs Rust (cargo), [just](https://github.com/casey/just),
[uv](https://docs.astral.sh/uv/), reg-rs and sw-markdown-checker.

```bash
just xetal            # clone and build X_eTaL at XETAL_COMMIT, get X_eTaL-libraries and X_eTaL-FBP at their pins (once)
just xetal-version    # the pins
just eval "'+ r_/ 1 2 3"
just test             # every library's baselines
just test-demos       # the demos' baselines (the proof of concept)
just gate             # everything checked before a commit
```

X_eTaL, X_eTaL-libraries and X_eTaL-FBP are cloned into `work/` (not
tracked) at the commits in `XETAL_COMMIT`, `XETAL_LIBRARIES_COMMIT` and
`XETAL_FBP_COMMIT`; `just xetal-pin`, `just libs-pin` and `just fbp-pin`
move them. Their libraries are importable here: X_eTaL-FBP's
Connections as `"cn:" u_se< "Connections"`, for instance.

## Related

- [X_eTaL](https://github.com/softwarewrighter/X_eTaL) -- the language
- [X_eTaL-FBP](https://github.com/softwarewrighter/X_eTaL-FBP) --
  flow-based programming in X_eTaL, the foundation this builds on
- [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries)
  -- general X_eTaL libraries
- [X_eTaL-extensions](https://github.com/softwarewrighter/X_eTaL-extensions)
  -- native extensions

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
