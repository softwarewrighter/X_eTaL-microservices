# Progressive deployment simulator

The research's progressive deployment simulator (its pages 12 and 13)
as a live page: incoming transactions a second, the candidate's share,
its error rate and the rollback limit as controls; canary, A/B and
shadow as modes; the split, the candidate's errors a second, the total
executions, the deployment state, the A/B cohorts and a canary
timeline as what X_eTaL computes from them.

| File | What |
| ---- | ---- |
| [`simulator.xtl`](simulator.xtl) | the X_eTaL program: its settings block is what the controls write; run as it is, it prints page 13's numbers (`just simulator`) |
| [`src/lib.rs`](src/lib.rs) | runs the program with X_eTaL's engine (`xetal-play`), the Rollout, Balance, Random and Bits libraries in its in-memory store, and reads the printed lines back |
| [`src/main.rs`](src/main.rs) | the page (yew): controls, and the numbers laid out |
| [`golden/`](golden/) | the program's output at page 13's settings (reg-rs) |
| [`tests/page13.rs`](tests/page13.rs) | the same, read back as the page reads it, natively: page 13, shadow's 1200, a rollback |

```bash
just simulator      # the program at the command line
just test-pages     # its golden and the native tests (the gate runs both)
just pages          # build the site into pages/
just serve-pages    # http://127.0.0.1:8491/X_eTaL-microservices/simulator/
```

At page 13's settings (1000 tx/s, 20 %, 0.8 %, rolled back above 2 %):
800 and 200 tx/s, 1.60 candidate errors a second, 1000 executions a
second (1200 in shadow), healthy; the canary 1 5 20 50 100 advances a
step every two good minutes and is promoted after ten. At 3 % errors it
is rolled back in its first minute.
