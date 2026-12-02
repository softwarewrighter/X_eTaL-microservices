# Envelope

What travels with every transaction between services, and what can
come back.

```
"tx:" u_se< "Envelope"
```

Put each library's `src/` directory on `XETAL_PATH` (`just path`
prints them; see the [README](../../../README.md)); `tx:` is the
recommended alias. It imports nothing.

`n` envelopes are an `n` by 10 matrix of Ints, one row per
transaction, one column per field; the payload travels beside them,
row for row. An envelope is never changed: stamping a field, making a
call or a retry returns new rows. Times (deadlines, now) are whole
milliseconds of the simulation's clock.

| Field | Column | What |
| ----- | ------ | ---- |
| `tx:Id` | 1 | the transaction's own id |
| `tx:Trace` | 2 | the trace it belongs to |
| `tx:Parent` | 3 | the transaction that made this call, 0 for none |
| `tx:Correlation` | 4 | the id a reply carries back to its request |
| `tx:Schema` | 5 | the contract version of the payload |
| `tx:Class` | 6 | domain, heartbeat, synthetic, replay or shadow |
| `tx:Deadline` | 7 | the time by which an answer is useless |
| `tx:Key` | 8 | the idempotency key: a retry or duplicate carries the same one |
| `tx:Epoch` | 9 | the version of the routing policy that routed it |
| `tx:Cohort` | 10 | its experiment cohort (an A/B version), 0 for none |

`tx:Fields` is 10.

| Class | Code | Irreversible effects |
| ----- | ---- | -------------------- |
| `tx:Domain` | 1 | carried out |
| `tx:Heartbeat` | 2 | refused |
| `tx:Synthetic` | 3 | refused |
| `tx:Replay` | 4 | refused |
| `tx:Shadow` | 5 | refused |

| Outcome | Code | Meaning | Retried |
| ------- | ---- | ------- | ------- |
| `tx:Ok` | 1 | carried out; the answer is here | no |
| `tx:Rejected` | 2 | the service refused it | no: it is refused again |
| `tx:TransportFailure` | 3 | it never reached the service | yes |
| `tx:Timeout` | 4 | the deadline passed with no answer | only if idempotent |
| `tx:Unknown` | 5 | the reply was lost | only if idempotent |

## Functions

| Function | Type | What |
| -------- | ---- | ---- |
| `(class, schema, deadline) tx:s_tart ids` | `Num a => (a, a, a) -> a -> a` | new transactions, each the root of its trace; trace, correlation and key are its id |
| `f tx:f_ield es` | `Int -> a -> a` | field `f` of every envelope (a column) |
| `(f, v) tx:s_et es` | `(Num a, Truthy a) => (Int, a) -> a -> a` | the envelopes with field `f` set to `v` (one value, or one per envelope) |
| `ids tx:c_hild es` | `(Num a, Truthy a) => a -> a -> a` | the calls they make: new ids, the caller as parent, the same trace, class, deadline, epoch and cohort |
| `ids tx:r_etry es` | `(Num a, Truthy a) => a -> a -> a` | sent again: new ids, the same idempotency key and everything else |
| `now tx:e_xpired es` | `(Ord a, Truthy b) => a -> a -> b` | 1 where the deadline has passed |
| `now tx:r_emaining es` | `(Num a, Truthy a) => a -> a -> a` | milliseconds left, 0 once passed |
| `(now, timeout) tx:b_ound es` | `(Num a, Truthy a) => (a, a) -> a -> a` | deadlines brought forward to `now + timeout` where sooner |
| `deadlines tx:o_utcome (reached, answered, accepted)` | `Num a => a -> (Int, a, Int) -> Int` | each call's outcome code from what happened to it |
| `idempotent tx:r_etryable outcomes` | `(Num a, Truthy a) => a -> Int -> a` | 1 where the call may be sent again |
| `irreversible tx:g_uard es` | `(Num a, Truthy a) => a -> Int -> a` | 1 where the effect may be carried out: irreversible ones only for domain transactions |
| `seen tx:n_ovel es` | `Eq a => a -> a -> Int` | 1 where the key is new: not seen before, nor earlier in `es` |
| `seen tx:a_ccept es` | `Eq a => a -> a -> (a, Int)` | the idempotent consumer's step: (seen', the `tx:n_ovel` mask) |

## Semantics

- A call (`tx:c_hild`) keeps its caller's deadline: a deadline travels
  downstream. `tx:b_ound` applies a call's own timeout, which can only
  bring the deadline forward, never extend it.
- `tx:o_utcome` reads three facts about each call: whether the request
  reached the service, when its answer came back (0 for never) and
  whether the service accepted it. A request that never arrived is a
  transport failure; an answer after the deadline is a timeout; a
  request that arrived with no answer is unknown; an answer at or
  before the deadline is ok or rejected.
- A timeout or an unknown outcome may have been carried out, so it is
  retried only when the operation is idempotent; a retry
  (`tx:r_etry`) keeps the idempotency key, so the receiver processes it
  once (`tx:a_ccept`).
- Heartbeat, synthetic, replay and shadow transactions go through the
  same code as domain ones, but `tx:g_uard` refuses their irreversible
  effects (a payment, a shipment, an email): a test must not bypass what
  it tests, and must not cause what it only tests.

## Examples

```
      (tx:Domain, 1, 500) tx:s_tart 7 8
7 7 0 7 1 1 500 7 0 0
8 8 0 8 1 1 500 8 0 0
      30 tx:r_etry 20 tx:c_hild (tx:Domain, 1, 500) tx:s_tart 7
30 7 7 20 1 1 500 20 0 0
      100 tx:o_utcome (1 1 0 1 1, 50 50 0 150 0, 1 0 0 1 1)
1 2 3 4 5
      1 tx:r_etryable 1 2 3 4 5
0 0 1 1 1
      (0 r_eshape 0) tx:a_ccept (tx:Domain, 1, 500) tx:s_tart 4 5 4
(4 5, 1 1 0)
```

`../demos/checkout.xtl`: a checkout calls Payments for four orders, a
heartbeat and a shadow copy. The first try has a timeout (carried out,
answered late), a transport failure, a declined card and a lost reply;
the three that may be retried are sent again with the same keys.
Payments charges three cards, each once: the timed-out order's retry is
recognized as a duplicate, and the heartbeat and the shadow copy charge
nothing.

## Notes

- Ids and keys are Ints here; text or UUID keys would need a column of
  boxes or a hash of them (Balance's `lb:h_ash`).
- The seen-set grows without bound; a real consumer keeps keys for a
  retention window (Messaging, a later library).
