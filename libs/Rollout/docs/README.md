# Rollout

Which version of a service a transaction goes to, and when a rollout
moves on or rolls back.

```
"ro:" u_se< "Rollout"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `ro:` is the
recommended alias. It imports Balance.

Versions are numbered 1 to `v`, 1 the stable one. The version is
chosen first, then Balance chooses an instance of it. A rollback here
is a deployment rollback: it withdraws a version's traffic and never
undoes what the version already did (business effects need
compensations, a later library's concern).

A rollout is a policy `p`, a tuple `(schedule, step, state)`: the
candidate's weights in percent step by step (`1 5 20 50 100` a canary,
`100` alone a blue/green switch, a fixed `50` an A/B test), the
current step and the state, `ro:Running` (1), `ro:RolledBack` (2) or
`ro:Promoted` (3). The modes of execution are `ro:Split` (1) and
`ro:Shadow` (2).

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `weights ro:s_plit n` | `Int -> Int -> Int` | `n` transactions shared out by the weights, whole numbers adding up to `n` (largest remainders) |
| `(mode, weights) ro:e_xecutions n` | `(Int, Int) -> Int -> (Int, Int)` | (runs, answers) per version: the split, or under shadow version 1 runs and answers all and the others run their share besides |
| `weights ro:r_oute k` | `(Num a, Truthy a) => a -> Int -> Int` | the versions of `k` transactions in turn, spread out by the weights |
| `(seed, weights) ro:c_ohort keys` | `Num a => (Int, a) -> Int -> Int` | each key's version, stable: a hash place against the weights' running shares |
| `v ro:c_ount versions` | `Int -> Int -> Int` | how many transactions went to each of `v` versions |
| `ro:n_ew schedule` | `(Any a, Num b) => a -> (a, b, Int)` | a rollout at step 1, running |
| `ro:w_eight p` | `Num a => (a, Int, Int) -> a` | the candidate's weight in percent: the step's while running, 0 rolled back, 100 promoted |
| `ro:w_eights p` | `Num a => (a, Int, Int) -> a` | the stable version's and the candidate's weights |
| `ro:s_tate p` | `(Any a, Any b, Any c) => (a, b, c) -> c` | running, rolled back or promoted |
| `(c, p, h) ro:d_ecide m` | `((Int, Float, Float, Int), (a, Int, Int), Int) -> Int -> ((a, Int, Int), Int)` | the rollback decision for one window: (p', h') |
| `(c, p) ro:r_un windows` | `((Int, Float, Float, Int), (Int, Int, Int)) -> Int -> ((Int, Int, Int), Int)` | the policy through a matrix of windows: (p', table of window, weight, state) |
| `(c, p) ro:t_imeline windows` | `((Int, Float, Float, Int), (Int, Int, Int)) -> Int -> Int` | that table alone |

## Semantics

The decision is the research's `P' = f(P, M, H)`. The configuration
`c` is a tuple (minimum sample, roll back above, good below, good
windows to advance); `h` is what has been seen at the current step
(requests, errors, good windows in a row; start with `0 0 0`); `m` is
one window's candidate requests and errors.

- Until the step has seen the minimum sample, nothing is decided (what
  was seen is kept).
- The step's error rate so far above the threshold rolls back. A
  rollback is final: only a new rollout restarts, so the policy never
  oscillates.
- Below the lower threshold the window is good; enough good windows in
  a row advance to the next step, or promote after the last. A step
  starts with nothing seen.
- Between the two thresholds (the hysteresis band) the count of good
  windows starts again: the weight holds.

A/B cohorts use Balance's hash ring places: a key's place, as a share
of the ring, falls in one version's band of the weights' running
shares. Raising the candidate's (last) weight only widens its band, so
users move to it and never back.

## Examples

From `../tests/page13.xtl`, the research's progressive deployment
simulator (1000 tx/s, 20 % to the candidate, 0.8 % errors, rolled back
above 2 %):

```
      ro:w_eights ro:n_ew 20 100
80 20
      80 20 ro:s_plit 1000
800 200
      0.008 * 200.0
1.6
      (ro:Shadow, 80 20) ro:e_xecutions 1000
(1000 200, 1000 0)
      ((100, 0.02, 0.01, 3), ro:n_ew 20 100, 0 0 0) ro:d_ecide 2000 50
((20 100, 1, 2), 2000 50 0)
```

Shadow runs 1200 a second in all, and only the stable version answers;
2.5 % errors roll the candidate back.

`../demos/canary.xtl` runs a canary `1 5 20 50 100` for three
candidates: the good one (0.8 %) is promoted after ten windows, the
mediocre one (1.5 %, in the band) is held at 1 %, and the one that
regresses to 3 % once it carries 20 % is rolled back in that window.

## Notes

- The thresholds compare the candidate with fixed limits; comparing
  it with the stable version's rate at the same time (a relative
  threshold) is the same decision with `c` computed per window.
- Rolling updates (instances replaced a few at a time) need instance
  tables per version: Balance with Rollout, in a later saga.
