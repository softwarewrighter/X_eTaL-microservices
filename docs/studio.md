# The studio: an IDE for a distributed application

A page of the live demo (`#studio`) where a distributed application is
described, laid out on hosts, connected, edited, tested and deployed
from one 2D view, as an IDE is for a single program. It starts as a
simulation: every host, call and deployment is computed by X_eTaL in
the browser, with the libraries here; real hosts are a later backend
(saga 7, X_eTaL-extensions). Asked for by the user on 2026-12-05.

## The view

```
+-------------+-------------------------------------------+------------------+
| Explorer    | Grid: hosts as cells, each with what runs  | Inspector        |
|             | on it                                      |                  |
| clients     |  +--------------+    +--------------+      | the selected     |
|   web       |  | host-1  4cpu |    | host-2  4cpu |      | client, service  |
| services    |  | [A v1] [A v1]|--->| [B v1] [B v2]|--+   | or host: its     |
|   A  v1     |  +--------------+    +--------------+  |   | X_eTaL code      |
|   B  v1 v2  |  +--------------+                      |   | (edit), its      |
|   C  v1     |  | host-3  2cpu |<---------------------+   | settings, its    |
| hosts       |  | [C v1]       |                          | numbers          |
|   host-1..3 |  +--------------+                          |                  |
+-------------+-------------------------------------------+------------------+
| Console: Run, Test, Deploy, Fail host; what each printed; a timeline       |
+----------------------------------------------------------------------------+
```

- **Explorer** (left): the application's parts: clients (what sends
  the workload), services and their versions, hosts.
- **Grid** (center): hosts as cells on a 2D grid; each shows the
  instances placed on it (service and version) and live badges (health
  level, transactions a second, errors). Arrows are the calls between
  services. Select, place an instance on a host, move it, connect two
  services, mark a host down.
- **Inspector** (right): the selected part. A service: its X_eTaL code
  (a function over a batch of requests), editable and rendered, its
  timeout and retry settings, its versions. A host: capacity, up or
  down. A client: its workload (rate, mix of domain and heartbeat
  transactions).
- **Console** (bottom): the actions and what they printed: Test a
  service alone (its code on sample input, or heartbeats with known
  answers), Run the whole application for a while, Deploy a new
  version (a canary, advancing or withdrawn as in the proof of
  concept), Fail a host. A timeline of windows, as the proof of concept
  page draws.

## The model: a system as data

Everything on the screen is one value, an X_eTaL description of the
system, so the page only edits data and asks X_eTaL to run it (plan M5:
columns, not records):

| Table | Columns |
| ----- | ------- |
| hosts | name, grid row, grid column, capacity, up |
| services | name, the version in production, the candidate version |
| versions | service, version, code (the function), latency base and spread |
| instances | service, version, host |
| connections | from service, to service, timeout, retries |
| clients | name, entry service, rate, heartbeat interval |

A new library, **System** (`sy:`), holds what is particular to it:
building and checking a description (Topology's cycles, orphans and
blast radius over the connections; every service placed on an up
host), and running it for a number of windows as a pure, seeded step,
`(s', y, e) = f(s, x)`, with Balance choosing instances among those on
up hosts, Rollout routing between versions, Envelope typing outcomes
against deadlines and Health checking heartbeats: the proof of concept,
generalized from one fixed path to any described system. The page
holds the description, writes it as an X_eTaL program and runs it,
exactly as the simulator and proof of concept pages do.

## Steps (saga 2, ahead of Resilience)

1. `studio-model`: libs/System: the description as tables, its checks,
   and running it (windows of a workload through the call graph) with
   the libraries; the proof of concept rewritten as a System
   description gives its numbers. Tests, demo.
2. `studio-grid`: the `#studio` page: the four panes, the grid drawn
   from a description (a starting example: the proof of concept's A,
   B, C on three hosts), select, place and move instances, connect
   services, mark hosts down; the description shown as X_eTaL.
3. `studio-edit-test`: edit a service's code in the inspector; Test a
   service alone and the whole path (heartbeats with known answers);
   Run the application for a while, badges on the grid and the
   timeline in the console.
4. `studio-deploy`: deploy a new version of a service as a canary
   (Rollout, withdrawal by error rate or heartbeats), progress on the
   grid window by window; fail a host mid-run and watch Balance move
   its work; save and load a description (the address or a file).

Resilience and Messaging (the breaker, limits, messaging and faults
steps) come after, and appear in the studio as connection settings
(breakers, retries, bulkheads) and as faults to inject.

## Later

- Real backends: the same description deployed to processes and hosts
  (saga 7, by asks to X_eTaL-extensions); the studio's Deploy then
  does it for real.
- A service as an X_eTaL-FBP network of components (saga 5), opened
  from its instance into its own network view.
- 3D, once the 2D view is settled.
