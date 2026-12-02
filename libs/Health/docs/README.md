# Health

Whether a service, and a path through services, is healthy.

```
"hl:" u_se< "Health"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `hl:` is the
recommended alias. It imports Envelope.

A process that runs is not a business transaction that completes.
Health has five levels, each counting only when every level below it
passed:

| Level | Code | What is tested | How |
| ----- | ---- | -------------- | --- |
| `hl:Liveness` | 1 | the process is running | a process check (the runtime's) |
| `hl:Readiness` | 2 | it can accept a transaction | a process check |
| `hl:Dependency` | 3 | it can reach what it calls | a process check |
| `hl:Path` | 4 | a heartbeat traverses the path in time | heartbeats, `hl:a_ssess` |
| `hl:Semantic` | 5 | the path gives the right answer | heartbeats, `hl:a_ssess` |

A heartbeat is a synthetic transaction (Envelope's class
`tx:Heartbeat`) sent along the same services and code as domain ones,
with a known input (a probe) and its expected answer; Envelope's guard
refuses its irreversible effects. Each heartbeat gets a verdict:

| Verdict | Code | When |
| ------- | ---- | ---- |
| `hl:Pass` | 1 | correct and in time |
| `hl:Slow` | 2 | correct, slower than its budget |
| `hl:Wrong` | 3 | a wrong answer, in time or not |
| `hl:Missing` | 4 | no answer: the call's outcome was not `tx:Ok` |

Times are whole milliseconds of the simulation's clock.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `hl:l_evel checks` | `Num a => a -> a` | the level each service reaches, from a matrix of checks (a row per service, a column per level, 1 or 0) |
| `interval hl:i_nterleave times` | `Int -> Int -> (Int, Int)` | the domain arrivals with a heartbeat every interval: (times, classes) in time order |
| `p hl:p_robe k` | `Int -> Int -> Int` | which of `p` known inputs heartbeats `k` use, in turn |
| `(schema, budget) hl:h_eartbeats (ids, times)` | `(Int, Int) -> (Int, Int) -> Int` | heartbeat envelopes sent at times, each due `budget` later |
| `(expected, budget) hl:v_erify (probes, outcomes, answers, latencies)` | `(Eq a, Ord b) => (a, b) -> (Int, Int, a, b) -> Int` | each heartbeat's verdict |
| `(k, from, to) hl:s_ummary (keys, times, verdicts)` | `(Ord a, Num b) => (Int, a, a) -> (Int, a, b) -> Int` | a row per key (service or path, 1 to `k`) of the window `from <= time < to`: heartbeats, pass, slow, wrong, missing |
| `limit hl:a_ssess summary` | `Num a => Float -> a -> Int` | each key's path and semantic checks, `hl:l_evel`'s last two columns |

## Semantics

- `hl:a_ssess`: the path check passes when the window had heartbeats
  and at most `limit` of them (a share) were slow or missing; the
  semantic check when, besides, none was wrong. A window without
  heartbeats is no evidence: neither passes.
- A wrong answer outranks a slow one: correctness is checked first.
- Summarize per path with one key per path, or per service by giving
  each hop of each heartbeat its own verdict and the service as its
  key (the demo does both).

## Examples

```
      hl:l_evel 3 5 r_eshape 1 1 1 1 0  1 1 0 1 1  0 1 1 1 1
4 2 0
      100 hl:i_nterleave 30 90 100 170 250
(30 90 100 100 170 200 250, 1 1 1 2 1 2 1)
      (10 20, 50) hl:v_erify (1 2 1 2, 1 1 1 4, 10 20 11 0, 30 60 30 0)
1 2 3 4
      0.1 hl:a_ssess 3 5 r_eshape 10 10 0 0 0  10 8 2 0 0  10 9 0 1 0
1 1
0 0
1 0
```

`../demos/pipeline.xtl`: a minute of Gateway -> Pricing -> Orders, a
domain transaction every 400 ms and a heartbeat a second. Every process
stays alive, ready and connected throughout, so process checks see
nothing; the heartbeats show the path semantically healthy for 30 s,
only path healthy once a new Pricing version prices one probe wrong,
and only connected once Orders slows down; per service, Pricing is the
one that is wrong and Orders the one that is slow and loses replies.

## Notes

- The process checks are inputs here: running them is the runtime's
  (X_eTaL-extensions, later).
- Feeding the levels to routing (an instance below a level taken out of
  Balance's health mask, a version below it rolled back by Rollout) is
  for the proof of concept, a later demo.
