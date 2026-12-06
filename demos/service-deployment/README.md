# Service deployment: the first proof of concept

Three trivial services in a path, a new version of the middle one
rolled out by a canary, and the version withdrawn automatically when it
is bad: the research's first proof of concept, as a pure, seeded
simulation at the level of service calls. Every number comes from the
libraries here, Rollout, Balance, Envelope and Health, with
X_eTaL-libraries' Random.

On the live demo:
<https://softwarewrighter.github.io/X_eTaL-microservices/#poc>, one
candidate at a time, at a fifth of the scale (200 transactions a
window, a minimum sample of 20), so a run takes seconds in the browser.
The page writes those settings into the program's settings block.

```bash
just poc                          # run it (about half a minute)
just test-demos service-deployment   # check it against its baseline
```

## The system

| Service | Does | Latency |
| ------- | ---- | ------- |
| A | transforms the input array (squares it) | 10 to 19 ms |
| B | aggregates it (sums it); two instances per version, chosen by Balance's round robin (the second 5 ms slower) | v1 30 to 59 ms |
| C | validates the sum and records it | 20 to 39 ms |

The workload, for two minutes in windows of 10 seconds: 100 domain
transactions a second, each with an input array of four digits drawn
from the seed, and for each deployed version of B a heartbeat a second
whose input is one of three known arrays with a known answer (30, 16,
162).

- **Routing.** In window 3 the candidate version of B is deployed and a
  canary starts at 5 %, then 25, 50 and 100 %. Rollout puts each domain
  transaction in a stable cohort by its id (`ro:c_ohort`).
- **Outcomes.** Each call's outcome is typed by Envelope against a
  200 ms deadline (`tx:o_utcome`): ok, or a timeout when it comes back
  late.
- **Health.** The heartbeats are verified by Health (`hl:v_erify`: a
  wrong answer, slower than 150 ms, missing), summarized per version
  each window and turned into a level (`hl:a_ssess`, `hl:l_evel`).
- **Withdrawal.** The candidate is rolled back when its error rate
  passes 2 % (Rollout's decision, `ro:d_ecide`, with a minimum sample of
  100 and a window below 1 % needed to move on), or as soon as its
  heartbeats fall below semantic health.

## The three candidates

| Candidate | What happens |
| --------- | ------------ |
| faster and correct (B 25 to 54 ms) | the canary moves 5, 25, 50, 100 % and is promoted in window 8; its mean latency, 85 ms, against v1's 90 |
| stalls: 5 % of its calls wait 250 ms more | timeouts; Rollout rolls it back in window 5, once it has the minimum sample (4 timeouts in 142, above 2 %); its heartbeats stayed healthy |
| saturates its sum at 150 | wrong answers that C cannot tell from right ones (10 of 45 domain transactions); the heartbeat with the answer 162 gets 150, so Health withdraws it in its first window, before Rollout has a sample to decide on |

Each candidate's table gives per window the candidate's weight, per
version the domain transactions, their mean latency, timeouts and wrong
answers, the heartbeats passed, each version's health level (`-` before
the candidate is deployed) and the rollout's state; then the totals per
version and how B's instances shared the calls.

The point the research makes is visible in the third: every process
stays up and every call succeeds in time, so neither process checks
nor error rates see anything, while a known answer does.

## Notes

- The services are functions over a batch of transactions at a time;
  their ports and packets are X_eTaL-FBP's, and running the same path
  as an FBP network is planned (see the plan).
- Withdrawing the candidate's traffic does not undo the wrong answers
  it already returned: that takes compensations, a later library.
