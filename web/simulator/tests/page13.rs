//! The page's model natively: X_eTaL computes page 13's numbers, and
//! the controls change them as Rollout says.

use simulator_web::{simulate, Mode, Settings};

#[test]
fn page13() {
    let o = simulate(&Settings::page13()).unwrap();
    assert_eq!(o.split, [800, 200]);
    assert_eq!(o.answers, [800, 200]);
    assert!((o.errors_per_sec - 1.6).abs() < 1e-9);
    assert_eq!(o.executions, 1000);
    assert_eq!(o.state, 1);
    assert_eq!(o.canary.len(), 12);
    assert_eq!(o.canary[9].state, 3, "promoted after ten minutes");
}

#[test]
fn shadow_runs_1200() {
    let o = simulate(&Settings { mode: Mode::Shadow, ..Settings::page13() }).unwrap();
    assert_eq!(o.runs, [1000, 200]);
    assert_eq!(o.answers, [1000, 0]);
    assert_eq!(o.executions, 1200);
}

#[test]
fn above_the_limit_rolls_back() {
    let o = simulate(&Settings { errors: 3.0, ..Settings::page13() }).unwrap();
    assert_eq!(o.state, 2);
    assert_eq!(o.canary[0].state, 2);
    assert!(o.canary.iter().skip(1).all(|w| w.weight == 0));
}
