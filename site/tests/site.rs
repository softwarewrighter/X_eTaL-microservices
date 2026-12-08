//! Every demo, run through xetal-play with the site's store (as the
//! browser runs it, seed 1, ASCII frames), prints what its reg-rs
//! baseline recorded; every library's types are what the page shows;
//! every library is listed once; the simulator reproduces page 13 and
//! the cross-reference finds what uses what; the proof of concept's
//! page gives each candidate its outcome. Made from X_eTaL-FBP's
//! site/tests/demos.rs.

use xetal_microservices_site::simulator::{simulate, Mode, Settings};
use xetal_microservices_site::poc;
use xetal_microservices_site::studio::{self, System};
use xetal_microservices_site::{exports, library, store, used_by, Place, LIBRARIES, ORDER};

#[test]
fn every_demo_runs_as_recorded() {
    store::install();
    xetal_grid::set_ascii(true);
    let mut n = 0;
    for lib in LIBRARIES {
        assert!(!lib.demos.is_empty(), "{} has no demo", lib.name);
        for demo in lib.demos {
            let run = xetal_play::run(demo.source, 1);
            assert_eq!(run.err, "", "{}/{}: error", lib.name, demo.name);
            let expected: String = demo.expected.lines().filter(|l| !l.starts_with("drawn ")).map(|l| format!("{l}\n")).collect();
            assert_eq!(run.out, expected, "{}/{}: output", lib.name, demo.name);
            n += 1;
        }
    }
    assert!(n >= LIBRARIES.len());
}

#[test]
fn every_library_checks_to_its_pinned_types() {
    store::install();
    for lib in LIBRARIES {
        let lines = xetal_play::check(lib.source);
        assert_eq!(lines.join("\n") + "\n", lib.types, "{} types", lib.name);
    }
}

#[test]
fn every_library_is_listed_once() {
    for lib in LIBRARIES {
        assert_eq!(ORDER.iter().filter(|n| **n == lib.name).count(), 1, "{} in ORDER", lib.name);
        assert!(lib.alias.ends_with(':'), "{} alias", lib.name);
        assert!(lib.docs.contains("<table>"), "{} docs", lib.name);
    }
    assert_eq!(ORDER.len(), LIBRARIES.len());
}

#[test]
fn simulator_page13() {
    store::install();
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
fn simulator_shadow_runs_1200() {
    store::install();
    let o = simulate(&Settings { mode: Mode::Shadow, ..Settings::page13() }).unwrap();
    assert_eq!(o.runs, [1000, 200]);
    assert_eq!(o.answers, [1000, 0]);
    assert_eq!(o.executions, 1200);
}

#[test]
fn simulator_above_the_limit_rolls_back() {
    store::install();
    let o = simulate(&Settings { errors: 3.0, ..Settings::page13() }).unwrap();
    assert_eq!(o.state, 2);
    assert_eq!(o.canary[0].state, 2);
    assert!(o.canary.iter().skip(1).all(|w| w.weight == 0));
}

#[test]
fn cross_reference() {
    let balance = library("Balance").unwrap();
    let rollout = library("Rollout").unwrap();
    assert!(exports(balance).contains(&"s_mooth"));
    // Rollout's r_oute is built on Balance's s_mooth.
    assert!(used_by(balance, "s_mooth").contains(&Place::Source("Rollout")));
    // Balance's c_ounts is used by its own t_woChoices example? Its demo, at least.
    assert!(used_by(balance, "c_ounts").contains(&Place::Demo("Balance", "compare")));
    // The simulator calls Rollout's d_ecide.
    assert!(used_by(rollout, "d_ecide").contains(&Place::Simulator));
    // Rollout's t_imeline is built on its own r_un.
    assert!(used_by(rollout, "r_un").contains(&Place::Source("Rollout")));
    // Envelope's c_hild stamps its fields with s_et; its demo calls a_ccept.
    let envelope = library("Envelope").unwrap();
    assert!(used_by(envelope, "s_et").contains(&Place::Source("Envelope")));
    assert!(used_by(envelope, "a_ccept").contains(&Place::Demo("Envelope", "checkout")));
    // Health builds heartbeats with Envelope's s_tart.
    assert!(used_by(envelope, "s_tart").contains(&Place::Source("Health")));
    assert!(used_by(library("Health").unwrap(), "s_ummary").contains(&Place::Demo("Health", "pipeline")));
    // The proof of concept calls Rollout's d_ecide and Health's a_ssess.
    assert!(used_by(rollout, "d_ecide").contains(&Place::Poc));
    assert!(used_by(library("Health").unwrap(), "a_ssess").contains(&Place::Poc));
    // The studio's program calls System's r_un.
    assert!(used_by(library("System").unwrap(), "r_un").contains(&Place::Studio));
    // An export's definition alone is not a use.
    assert!(!used_by(library("Topology").unwrap(), "p_aths").contains(&Place::Source("Topology")));
}

#[test]
fn poc_page_runs_the_three_candidates() {
    store::install();
    // The page's settings are the command line's at a fifth; the program
    // is the one just poc runs, its settings block rewritten.
    let p = poc::program(&poc::Settings::page(2));
    assert!(p.contains("n := 200\nminimum := 20\nshow := 2\n"));
    assert!(!p.contains("n := 1000"));
    let good = poc::simulate(&poc::Settings::page(1)).unwrap();
    assert_eq!(good.windows.len(), 12);
    assert_eq!(good.windows.iter().map(|w| w.weight).collect::<Vec<_>>(), [0, 0, 5, 5, 25, 50, 100, 100, 100, 100, 100, 100]);
    assert_eq!(good.windows[6].state, 3, "promoted in window 7");
    assert!(good.windows.iter().all(|w| w.withdrawn.is_none()));
    let stalls = poc::simulate(&poc::Settings::page(2)).unwrap();
    assert_eq!(stalls.windows[3].withdrawn.as_deref(), Some("Rollout: error rate above 2 %"));
    assert_eq!(stalls.windows[11].state, 2);
    let wrong = poc::simulate(&poc::Settings::page(3)).unwrap();
    assert_eq!(wrong.windows[2].withdrawn.as_deref(), Some("Health: heartbeats below semantic health"));
    assert!(wrong.text.contains("4 wrong answers returned"));
}

#[test]
fn studio_checks_and_runs_its_description() {
    store::install();
    let s = System::example();
    // The description is System's own example, as X_eTaL prints it.
    let d = s.description();
    assert!(d.contains("hosts := 3 4 r_eshape 1 1 4 1  1 2 4 1  2 1 2 1\n"));
    assert!(d.contains("versions := 4 5 r_eshape 1 1 10 10 100  2 1 30 30 100  2 2 25 30 0  3 1 20 20 100\n"));
    assert!(d.contains("codes := (e_nclose 'u:c_ode1) c_at (e_nclose 'u:c_ode2) c_at (e_nclose 'u:c_ode3) c_at e_nclose 'u:c_ode4\n"));
    assert_eq!(studio::check(&s).unwrap(), []);
    let r = studio::run(&s, 1, 7).unwrap();
    // The same numbers as System's tests/run.xtl.
    assert_eq!(r.instances, [[20, 20, 0, 295], [10, 10, 0, 449], [10, 10, 0, 478], [0, 0, 0, 0], [20, 20, 0, 613]]);
    assert_eq!(r.clients, [[20, 20, 0, 0, 1835, 590]]);

    // Host 2 down: its two instances named; B's v1 unreachable.
    let mut down = s.clone();
    down.hosts[1].up = false;
    assert_eq!(studio::check(&down).unwrap(), [(1, 2), (1, 3)]);
    assert_eq!(down.problem_text(1, 2), "instance on a down host: B v1 on host-2");
    assert_eq!(studio::run(&down, 1, 7).unwrap().clients[0][..4], [20, 0, 0, 20]);

    // Move B's v1 instances to host 1 (over capacity), then a new host.
    let mut moved = down.clone();
    moved.move_instance(1, 0);
    moved.move_instance(2, 0);
    moved.hosts[0].capacity = 3;
    assert_eq!(studio::check(&moved).unwrap(), [(5, 1)]);
    assert_eq!(moved.problem_text(5, 1), "host over capacity: host-1");
    let h = moved.add_host(2, 2).unwrap();
    assert_eq!(moved.hosts[h].name, "host-4");
    moved.move_instance(2, h);
    assert_eq!(studio::check(&moved).unwrap(), []);
    assert_eq!(studio::run(&moved, 1, 7).unwrap().clients[0][..4], [20, 20, 0, 0]);

    // A new service D, called by C: unplaced, then placed; C -> A a cycle.
    let mut grown = s.clone();
    let d = grown.add_service();
    assert_eq!(grown.services[d], "D");
    grown.connect(2, d);
    assert_eq!(studio::check(&grown).unwrap(), [(2, 4)]);
    grown.place(d, 1, 2);
    assert_eq!(studio::check(&grown).unwrap(), []);
    grown.connect(2, 0);
    assert_eq!(studio::check(&grown).unwrap(), [(3, 1), (3, 2), (3, 3), (4, 3)]);
    grown.disconnect(3);
    assert_eq!(grown.add_version(d), Some(2));
    assert_eq!(grown.versions_of(d).len(), 2);
    assert_eq!(studio::run(&grown, 2, 7).unwrap().clients[0][..2], [40, 40]);

    // Removing a host removes its instances; the others keep their hosts.
    let mut fewer = s.clone();
    fewer.remove_host(0);
    assert_eq!(fewer.instances.len(), 3);
    assert!(fewer.instances.iter().all(|i| fewer.hosts[i.host].name != "host-1"));
    assert_eq!(studio::check(&fewer).unwrap(), [(2, 1), (6, 1)]);
}
