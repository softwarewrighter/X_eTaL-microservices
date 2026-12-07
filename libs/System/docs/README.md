# System

A distributed application as data, its checks, and running it.

```
"sy:" u_se< "System"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `sy:` is the
recommended alias. It imports Rollout, Balance, Envelope and Topology,
and X_eTaL-libraries' Graphs and Random.

## The description

A system `s` is a tuple of five Int tables, `(hosts, versions,
instances, connections, clients)`, a row each, with named columns:

| Table | Columns |
| ----- | ------- |
| hosts | `sy:Row`, `sy:Column` (its cell on the grid), `sy:Capacity` (instances it can run), `sy:Up` (1 or 0) |
| versions | `sy:Service`, `sy:Version`, `sy:Base` (least latency, ms), `sy:Spread` (at most this much more), `sy:Weight` (its share among the service's versions) |
| instances | `sy:Service`, `sy:Version`, `sy:Host` |
| connections | `sy:From`, `sy:To` (services), `sy:Timeout` (ms) |
| clients | `sy:Entry` (the service it calls), `sy:Rate` (transactions a window), `sy:Deadline` (ms, at the entry) |

Services are numbered 1 to `n`; hosts, version rows, instances,
connections and clients by their row. The code is a box of functions,
item `r` for version row `r`, each from a batch of inputs (a matrix, a
row per transaction) to outputs of the same shape. For now a service
calls at most one other: a client's transactions follow a chain.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `sy:s_ervices s` | `System -> Int` | how many services |
| `sy:u_p s` | `System -> Int` | 1 for each instance whose host is up |
| `sy:c_alls s` | `System -> Int` | the call matrix, as Topology takes it |
| `sy:p_ath (s, client)` | `(System, Int) -> Int` | the services the client's transactions go through |
| `sy:p_roblems s` | `System -> Int` | a row per problem: its code and the item it names |
| `(s, codes, seed) sy:w_indow w` | `(System, Box, Int) -> Int -> (Int, Int)` | window `w`: a row per instance, a row per client |
| `(s, codes, seed) sy:r_un windows` | `(System, Box, Int) -> Int -> (Int, Int)` | windows 1 to `windows`, summed |
| `sy:e_xample @` | `Unit -> System` | the proof of concept's A -> B -> C |
| `sy:e_xampleCode @` | `Unit -> Box` | its code: A squares, B adds one, C keeps answers up to 100 |

`System` stands for the tuple of five tables; `types.rgt` pins the
types as X_eTaL infers them.

The problems:

| Problem | Code | The item |
| ------- | ---- | -------- |
| `sy:DownHost` | 1 | an instance on a host that is down |
| `sy:NoInstance` | 2 | a service with no instance on an up host |
| `sy:Cycle` | 3 | a service on a dependency cycle (Topology's `tp:c_ycles`) |
| `sy:FanOut` | 4 | a service calling more than one other |
| `sy:Overloaded` | 5 | a host with more instances than its capacity |
| `sy:BadEntry` | 6 | a client entering a service with no instance up |

## Semantics

- Each client sends `sy:Rate` transactions a window into its entry;
  each goes along the client's path, one call per service, and stops
  at the first call that does not answer ok.
- At each service, a transaction's version is Rollout's cohort
  (`ro:c_ohort`) on the weights of that service's versions, so a
  transaction keeps its version as long as the weights do not move;
  its instance is Balance's round robin among that version's instances
  on up hosts. With none, the call is a transport failure.
- A call's latency is the version's base plus a seeded draw up to its
  spread; Envelope types the outcome (`tx:o_utcome`) against the
  timeout: the client's deadline for the entry, the connection's
  timeout after it. A late answer is a timeout and costs the timeout.
- The data of each transaction starts as its id modulo 10 (a 1-column
  row) and goes through each version's code it reaches.
- The rows per instance: requests, ok, timeouts, latency summed; per
  client: requests, ok, timeouts, other failures, latency summed (end
  to end), the sum of its ok outputs.
- Draws use streams from 101 of the seed (Balance's hash, which places
  Rollout's cohorts, uses stream 2): the same seed, the same run.

## Examples

```
      sy:p_ath (sy:e_xample @, 1)
1 2 3
      (st, cl) := (sy:e_xample @, sy:e_xampleCode @, 7) sy:w_indow 1
      st
20 20 0 295
10 10 0 449
10 10 0 478
 0  0 0   0
20 20 0 613
      cl
20 20 0 0 1835 590
```

`../demos/deployment.xtl`: the example's checks and ten windows with
B's second version at 0 % and at 25 %, then with host 2 down: the
checks name its two instances, B's first version cannot be reached and
those transactions fail, while the second version, on host 1, carries
its share through to C.

## Notes

- Heartbeats (Health) and canary decisions (Rollout's `ro:d_ecide`)
  over a run are for the studio's later pages.
- Round robin starts afresh each window.
