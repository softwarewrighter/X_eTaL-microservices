//! The simulator's model: the X_eTaL program `simulator.xtl` with the
//! page's settings written into it, run by X_eTaL's own engine
//! (xetal-play), and what it prints read back. Nothing is computed
//! here: every number comes from the program and the Rollout library.

/// The program, as the command line runs it (page 13's settings).
pub const PROGRAM: &str = include_str!("../simulator.xtl");

/// The libraries the program imports, at this repository's pins:
/// Rollout imports Balance, Balance imports X_eTaL-libraries' Random,
/// Random imports Bits.
const LIBRARIES: [(&str, &str); 4] = [
    ("Rollout", include_str!("../../../libs/Rollout/src/Rollout.xtl")),
    ("Balance", include_str!("../../../libs/Balance/src/Balance.xtl")),
    ("Random", include_str!("../../../work/xetal-libraries/libs/Random/src/Random.xtl")),
    ("Bits", include_str!("../../../work/xetal-libraries/libs/Bits/src/Bits.xtl")),
];

/// Canary and A/B split the traffic; shadow runs the candidate beside.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Canary,
    AB,
    Shadow,
}

/// The page's controls.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub rate: u32,
    pub share: u32,
    /// The candidate's error rate in percent.
    pub errors: f64,
    /// Roll back above this error rate, in percent.
    pub limit: f64,
    pub mode: Mode,
}

impl Settings {
    /// The research's page 13.
    pub fn page13() -> Settings {
        Settings { rate: 1000, share: 20, errors: 0.8, limit: 2.0, mode: Mode::Canary }
    }
}

/// One minute of the canary: the candidate's requests and errors, then
/// its weight and state after the decision.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Window {
    pub requests: i64,
    pub errors: i64,
    pub weight: i64,
    pub state: i64,
}

/// What the program prints, line by line.
#[derive(Clone, PartialEq, Debug)]
pub struct Outcome {
    pub split: [i64; 2],
    pub runs: [i64; 2],
    pub answers: [i64; 2],
    pub errors_per_sec: f64,
    pub executions: i64,
    /// 1 healthy, 2 rolled back (Rollout's states).
    pub state: i64,
    pub canary: Vec<Window>,
    pub cohorts: [i64; 2],
}

/// A Float literal X_eTaL reads back exactly (always with a point).
fn float(x: f64) -> String {
    let s = format!("{x}");
    if s.contains('.') { s } else { format!("{s}.0") }
}

/// The program with the settings block replaced by these settings.
pub fn program(s: &Settings) -> String {
    let start = PROGRAM.find("# settings").expect("settings block");
    let end = PROGRAM.find("# end of settings").expect("end of settings");
    let mode = if s.mode == Mode::Shadow { 2 } else { 1 };
    let block = format!(
        "# settings (the page writes these lines)\nrate := {}\nshare := {}\nerrors := {}\nmode := {}\nlimit := {}\n",
        s.rate,
        s.share.min(100),
        float(s.errors / 100.0),
        mode,
        float(s.limit / 100.0)
    );
    format!("{}{}{}", &PROGRAM[..start], block, &PROGRAM[end..])
}

/// Put the libraries in the engine's store (once: the browser has no
/// files; natively the same in-memory store is used, so the tests see
/// what the page sees).
fn libraries() {
    static STORE: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    STORE.get_or_init(|| {
        xetal_store::install(std::sync::Arc::new(xetal_store::Memory::default()));
        for (name, text) in LIBRARIES {
            let _ = xetal_store::write(&format!("{name}.xtl"), text);
        }
    });
}

fn numbers(line: &str) -> Result<Vec<f64>, String> {
    line.split_whitespace()
        .map(|w| w.parse::<f64>().map_err(|e| format!("unexpected output {line:.60}: {e}")))
        .collect()
}

fn pair(line: &str) -> Result<[i64; 2], String> {
    match numbers(line)?.as_slice() {
        [a, b] => Ok([*a as i64, *b as i64]),
        _ => Err(format!("expected two numbers, got {line:.60}")),
    }
}

fn one(line: &str) -> Result<f64, String> {
    match numbers(line)?.as_slice() {
        [a] => Ok(*a),
        _ => Err(format!("expected one number, got {line:.60}")),
    }
}

/// Run the program with these settings and read back what it prints.
pub fn simulate(s: &Settings) -> Result<Outcome, String> {
    libraries();
    let run = xetal_play::run(&program(s), 1);
    if !run.err.is_empty() {
        return Err(run.err);
    }
    let lines: Vec<&str> = run.out.lines().collect();
    if lines.len() != 8 {
        return Err(format!("expected 8 lines of output, got {}", lines.len()));
    }
    let t = numbers(lines[6])?;
    if t.len() % 4 != 0 {
        return Err("the canary table is not 4 columns".into());
    }
    let canary = t
        .chunks(4)
        .map(|r| Window { requests: r[0] as i64, errors: r[1] as i64, weight: r[2] as i64, state: r[3] as i64 })
        .collect();
    Ok(Outcome {
        split: pair(lines[0])?,
        runs: pair(lines[1])?,
        answers: pair(lines[2])?,
        errors_per_sec: one(lines[3])?,
        executions: one(lines[4])? as i64,
        state: one(lines[5])? as i64,
        canary,
        cohorts: pair(lines[7])?,
    })
}
