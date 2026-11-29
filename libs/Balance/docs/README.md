# Balance

Which instance of a service gets the next request, by six algorithms,
and how a workload spreads over the instances.

```
"lb:" u_se< "Balance"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `lb:` is the
recommended alias. It imports X_eTaL-libraries' Random.

`n` instances are numbered 1 to `n`. What is known of them is an
instance table, an `n` by `k` matrix `m` of measurements (one row per
instance: CPU %, queue length, latency in ms, ...), and a health mask
`healthy`, `n` 1s and 0s. An unhealthy instance is never chosen. A
choice is an instance number, or 0 when no instance is healthy. Every
function is pure: the random draws of the power of two choices and the
places on the hash ring come from a seed (Random's Philox counter
sampling), so the same seed gives the same choices.

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `(scales, weights) lb:c_ost m` | `(Num a, Num b) => (a, b) -> a -> Float` | each instance's cost: the sum of measurement / scale times its weight, the weights as shares of their sum |
| `(scales, weights, healthy) lb:r_anked m` | `(Num a, Num b, Num c) => (a, b, c) -> a -> Int` | the healthy instances, cheapest first |
| `(scales, weights, healthy) lb:l_eastCost m` | `(Num a, Num b, Num c) => (a, b, c) -> a -> Int` | the healthy instance of least cost, 0 when none |
| `healthy lb:n_ext last` | `Num a => a -> Int -> Int` | round robin, one step: the healthy instance after `last`, wrapping (start with 0) |
| `healthy lb:r_oundRobin k` | `Num a => a -> Int -> Int` | the instances `k` requests go to in turn |
| `weights lb:s_mooth k` | `(Num a, Truthy a) => a -> Int -> Int` | smooth weighted round robin (nginx's): each instance its weight's share, spread out |
| `(active, healthy) lb:l_eastOutstanding k` | `(Num a, Truthy a, Num b) => (a, b) -> Int -> Int` | each request to the healthy instance with the fewest in progress, counting those sent before it |
| `(seed, active, healthy) lb:t_woChoices k` | `(Num a, Truthy a, Num b) => (Int, a, b) -> Int -> Int` | the power of two choices: two different healthy instances drawn, the less busy one chosen |
| `seed lb:h_ash keys` | `Int -> Int -> Int` | each key's place on the ring, 0 to 2^32 - 1 |
| `(seed, vnodes) lb:r_ing healthy` | `Num a => (Int, Int) -> a -> (Int, Int)` | the ring: (places, owners), each healthy instance at `vnodes` places, sorted |
| `ring lb:o_wner places` | `Ord a => (a, b) -> a -> b` | the instance owning each place: the first ring place at or after it, wrapping |
| `n lb:c_ounts picks` | `Int -> Int -> Int` | how many picks went to each of the `n` instances |

## Semantics

- Least cost uses fixed scales (the value that counts as 1), not the
  largest value seen, so one instance's cost does not change when
  another joins or leaves. With the research's scales (CPU 100 %, a
  queue of 20, 50 ms) and weights 25 35 40 it reproduces page 15's
  costs exactly: A 0.246, B 0.639, D 0.2015, E 0.881, C excluded, D
  chosen.
- Least cost on one set of measurements sends every request to the
  same instance until the measurements change: the herd the research
  warns of. Least outstanding and the power of two choices count what
  they send; the power of two choices looks at two instances only, so
  many balancers choosing at once do not all pick the same idle one.
- Smooth weighted round robin adds each weight to a running score,
  picks the highest (the lower number on a tie) and takes the sum of
  the weights off it: weights 5 1 1 give A A B A C A A.
- Consistent hashing places each instance at `vnodes` points of a
  ring of 2^32 places and a key at one; the key goes to the next
  instance point clockwise. When an instance leaves, only its keys
  move; hashing modulo the number of instances moves most keys.

## Examples

From `../tests/page15.xtl`, the research's five instances (rows A to
E: CPU %, queue, latency ms; C unhealthy):

```
      m := 5 3 r_eshape 32 4 12  68 14 28  10 0 0  41 2 8  85 19 42
      (100 20 50, 25 35 40) lb:c_ost m
0.246 0.639 0.025 0.2015 0.881
      (100 20 50, 25 35 40, 1 1 0 1 1) lb:r_anked m
4 1 2 5
      (8 24 0 6 32, 1 1 0 1 1) lb:l_eastOutstanding 5
4 4 1 4 1
      5 1 1 lb:s_mooth 7
1 1 2 1 3 1 1
```

From `../tests/ring.xtl`: five instances with 100 virtual nodes each
own 2057, 1626, 2015, 2085 and 2217 of 10000 keys; when instance 3
leaves, exactly its 2015 keys move, and they come back when it
returns; hashing modulo 5, then 4, would move 8039.

`../demos/compare.xtl` sends 40 requests to page 15's instances by
each algorithm:

```
                         A    B    C    D    E
least cost, stale        0    0    0   40    0
round robin             10   10    0   10   10
smooth 3 1 0 3 1        15    5    0   15    5
least outstanding       18    2    0   20    0
two choices, seed 1     16    5    0   19    0
hashing 40 keys         11   10    0    8   11
```

## Notes

- Measurements are taken as given; a balancer working from stale ones
  (the research's page 15 warning) is modeled by keeping `m` fixed
  while requests go out, as the demo's first row does.
- Least outstanding and the power of two choices assume no request
  finishes while the `k` are sent; the simulations of the proof of
  concept add completions.
