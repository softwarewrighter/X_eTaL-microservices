# Asks for X_eTaL

Language features the microservices work needs that X_eTaL does not have yet, and X_eTaL bugs found here: only what X_eTaL-FBP, X_eTaL-libraries and X_eTaL-extensions cannot provide (plan M3, e). This repository does not change X_eTaL: each ask is filed here (and
taken to `../X_eTaL`), the program here uses the workaround noted or
waits, and the workaround is removed when the ask lands at the pin
this repository uses (docs/plan.md, M1, M3).

Each entry: status (open, filed, landed, dropped), kind (feature, bug
or interface), who here needs it, why, a minimal example, and the
workaround in use.

| Status | Kind | Ask | Needed by | Workaround |
| ------ | ---- | --- | --------- | ---------- |
| open | feature (diagnostic) | X1. Say why a name cannot be applied. At 0e0787a, `f := { m -> m + 1 }` then `r := { m -> f m }` stops at `f m` with error[adjacent-values], "two values side by side (only literals of one kind form strands)". The rule (a name holding a function is applied only when it has an underlined letter, `f_n`) is right, but nothing in the message says that `f` holds a function or what to write instead; a local helper inside a function (`rr`, `col`, `in`, `stats`) met it five times while writing one demo. Asked: when the left value is a name bound to a function, a help line such as "`f` holds a function: call it through a name with an underlined letter, `f_`" | the demos (each local helper) | name local functions with an underlined letter (`r_obin`, `c_ol`, `s_tats` in `demos/service-deployment`) |
