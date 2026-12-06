//! The first proof of concept's model (demos/service-deployment): the
//! same X_eTaL program `just poc` runs, with the page's settings written
//! into its settings block (fewer transactions a window, a minimum
//! sample to match, one candidate), run by X_eTaL's own engine
//! (xetal-play), its output shown as printed and its window lines read
//! back for the chart. Nothing is computed here.

/// The program, as the command line runs it (1000 transactions a
/// window, a minimum sample of 100, the three candidates).
pub const PROGRAM: &str = include_str!("../../demos/service-deployment/service-deployment.xtl");

/// The candidates, as the program numbers them.
pub const CANDIDATES: [&str; 3] = ["Faster and correct", "Stalls on 5 % of calls", "Wrong: saturates at 150"];

/// The page's settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// Domain transactions a window (10 seconds).
    pub n: u32,
    /// Rollout's minimum sample before it decides.
    pub minimum: u32,
    /// The candidate, 1 to 3.
    pub candidate: u32,
}

impl Settings {
    /// The page's scale: a fifth of the command line's, so a run takes
    /// seconds in the browser; the minimum sample a fifth too.
    pub fn page(candidate: u32) -> Settings {
        Settings { n: 200, minimum: 20, candidate }
    }
}

/// One window of a run: the candidate's weight in it and the rollout's
/// state after it (1 running, 2 rolled back, 3 promoted), and who
/// withdrew it in that window, if anyone.
#[derive(Clone, PartialEq, Debug)]
pub struct Window {
    pub window: u32,
    pub weight: u32,
    pub state: u32,
    pub withdrawn: Option<String>,
}

/// A run: the program's output and its windows.
#[derive(Clone, PartialEq, Debug)]
pub struct Run {
    pub text: String,
    pub windows: Vec<Window>,
}

/// The program with the settings block replaced by these settings.
pub fn program(s: &Settings) -> String {
    let start = PROGRAM.find("# settings").expect("settings block");
    let end = PROGRAM.find("# end of settings").expect("end of settings");
    let block = format!(
        "# settings (the page writes these lines)\nn := {}\nminimum := {}\nshow := {}\n",
        s.n,
        s.minimum,
        s.candidate.clamp(1, 3)
    );
    format!("{}{}{}", &PROGRAM[..start], block, &PROGRAM[end..])
}

/// A window line: "   3    5 %  v1 ...  running" (then ", withdrawn by ...").
fn window(line: &str) -> Option<Window> {
    let mut words = line.split_whitespace();
    let window = words.next()?.parse().ok()?;
    let weight = words.next()?.parse().ok()?;
    if words.next()? != "%" {
        return None;
    }
    let state = if line.contains("rolled back") {
        2
    } else if line.contains("promoted") {
        3
    } else {
        1
    };
    let withdrawn = line.split_once(", withdrawn by ").map(|(_, w)| w.to_string());
    Some(Window { window, weight, state, withdrawn })
}

/// Run the program with these settings (the site's store must be
/// installed: `store::install`).
pub fn simulate(s: &Settings) -> Result<Run, String> {
    let run = xetal_play::run(&program(s), 1);
    if !run.err.is_empty() {
        return Err(run.err);
    }
    let windows: Vec<Window> = run.out.lines().filter_map(window).collect();
    if windows.is_empty() {
        return Err("no window lines in the output".into());
    }
    Ok(Run { text: run.out, windows })
}
