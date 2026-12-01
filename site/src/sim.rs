//! The progressive deployment simulator (the research's pages 12 and
//! 13): the controls, then what X_eTaL computed with them, laid out;
//! then the program behind the numbers, rendered, with the library
//! functions it calls, each a link to that library.

use web_sys::HtmlInputElement;
use yew::prelude::*;

use xetal_microservices_site::simulator::{program, simulate, Mode, Outcome, Settings};
use xetal_microservices_site::{exports, ordered, render::decorated};

fn slider(label: &str, value: String, min: &str, max: &str, step: &str, now: f64, on: Callback<f64>) -> Html {
    let oninput = Callback::from(move |e: InputEvent| {
        let input: HtmlInputElement = e.target_unchecked_into();
        if let Ok(v) = input.value().parse::<f64>() {
            on.emit(v);
        }
    });
    html! {
        <label class="control">
            <span class="cname">{ label.to_string() }</span>
            <input type="range" min={min.to_string()} max={max.to_string()} step={step.to_string()} value={now.to_string()} {oninput} />
            <span class="cvalue">{ value }</span>
        </label>
    }
}

fn state_name(s: i64) -> &'static str {
    match s {
        1 => "Healthy",
        2 => "Rolled back",
        3 => "Promoted",
        _ => "?",
    }
}

fn version_box(name: &str, tx: i64, note: &str, class: &str) -> Html {
    html! {
        <div class={classes!("version", class.to_string())}>
            <div class="vname">{ name.to_string() }</div>
            <div class="vtx">{ format!("{tx} tx/s") }</div>
            <div class="vnote">{ note.to_string() }</div>
        </div>
    }
}

fn results(s: &Settings, o: &Outcome) -> Html {
    let shadow = s.mode == Mode::Shadow;
    let cand_note = if shadow { "shadow: compared, never returned" } else { "production responses" };
    let state_class = if o.state == 2 { "bad" } else { "good" };
    let split = if shadow {
        "100% to stable; the candidate also runs".to_string()
    } else {
        format!("{}% stable / {}% candidate", 100 - s.share.min(100), s.share.min(100))
    };
    html! {
        <>
        <div class="flow">
            <div class="incoming">{ format!("Incoming traffic: {} tx/s", s.rate) }</div>
            <div class="splitnote">{ split }</div>
            <div class="versions">
                { version_box("Stable v1", o.runs[0], "production responses", "stable") }
                { version_box("Candidate v2", o.runs[1], cand_note, "candidate") }
            </div>
        </div>
        <div class="figures">
            <div class="figure"><div class="fname">{"Deployment state"}</div><div class={classes!("fvalue", state_class)}>{ state_name(o.state) }</div></div>
            <div class="figure"><div class="fname">{"Estimated candidate errors/sec"}</div><div class="fvalue">{ format!("{:.2}", o.errors_per_sec) }</div></div>
            <div class="figure"><div class="fname">{"Total service executions/sec"}</div><div class="fvalue">{ o.executions }</div></div>
            if s.mode == Mode::AB {
                <div class="figure"><div class="fname">{"A/B cohorts of 1000 users"}</div><div class="fvalue">{ format!("{} / {}", o.cohorts[0], o.cohorts[1]) }</div></div>
            }
        </div>
        <h3>{"A canary at this error rate: 1 5 20 50 100 %, a decision a minute"}</h3>
        <div class="bars">
            { for o.canary.iter().enumerate().map(|(i, w)| {
                let class = match w.state { 2 => "bar bad", 3 => "bar done", _ => "bar" };
                let title = format!("minute {}: {} requests, {} errors -> {}% {}", i + 1, w.requests, w.errors, w.weight, state_name(w.state).to_lowercase());
                html! {
                    <div class="slot" {title}>
                        <div class={class} style={format!("height: {}%", w.weight.max(1))}></div>
                        <div class="blabel">{ format!("{}%", w.weight) }</div>
                    </div>
                }
            }) }
        </div>
        <p class="hint">{"Two good minutes (below half the limit) advance a step; above the limit the candidate is rolled back for good; in between it holds. Hover a bar for its numbers."}</p>
        </>
    }
}

/// The library functions the program calls, as (library, export) pairs,
/// in the order the libraries build on each other.
fn calls(src: &str) -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    for lib in ordered() {
        for name in exports(lib) {
            if src.contains(&format!("{}{name}", lib.alias)) {
                v.push((lib.name, name));
            }
        }
    }
    v
}

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Show a library (its name): the links to the functions it calls.
    pub open: Callback<&'static str>,
}

#[function_component(Simulator)]
pub fn simulator(props: &Props) -> Html {
    let settings = use_state(Settings::page13);
    let s = *settings;
    let outcome = use_memo(s, |s| simulate(s));
    let text = program(&s);
    let rendered = use_memo(text.clone(), |t| {
        Html::from_html_unchecked(AttrValue::from(format!("<pre class=\"xtl\">{}</pre>", decorated(t))))
    });
    let set = |f: fn(&mut Settings, f64)| {
        let settings = settings.clone();
        Callback::from(move |v: f64| {
            let mut n = *settings;
            f(&mut n, v);
            settings.set(n);
        })
    };
    let mode_button = |m: Mode, label: &str| {
        let settings = settings.clone();
        let onclick = Callback::from(move |_| settings.set(Settings { mode: m, ..*settings }));
        html! { <button class={classes!("chip", (s.mode == m).then_some("current"))} {onclick}>{ label.to_string() }</button> }
    };
    let reset = {
        let settings = settings.clone();
        Callback::from(move |_| settings.set(Settings::page13()))
    };
    let links = calls(&text).into_iter().map(|(lib, name)| {
        let open = props.open.clone();
        let alias = ordered().into_iter().find(|l| l.name == lib).map(|l| l.alias).unwrap_or("");
        let code = Html::from_html_unchecked(AttrValue::from(format!("<code class=\"xtl\">{}</code>", decorated(&format!("{alias}{name}")))));
        html! { <button class="fnlink" title={format!("{lib}: reference, source, cross-reference")} onclick={Callback::from(move |_| open.emit(lib))}>{ code }</button> }
    });
    html! {
        <div class="simulator">
            <p class="summary">{"A routing policy written in X_eTaL decides where each transaction goes and when a candidate version is rolled back. Every number below is computed in your browser by the X_eTaL program at the bottom of the page, with the Rollout library (which uses Balance, which uses X_eTaL-libraries' Random)."}</p>
            <div class="controls">
                <div class="chips">
                    { mode_button(Mode::Canary, "Canary") }
                    { mode_button(Mode::AB, "A/B") }
                    { mode_button(Mode::Shadow, "Shadow") }
                    <button onclick={reset}>{"Page 13's settings"}</button>
                </div>
                { slider("Incoming transactions/sec", format!("{}", s.rate), "100", "5000", "100", s.rate as f64, set(|n, v| n.rate = v as u32)) }
                { slider("Candidate traffic allocation", format!("{}%", s.share), "0", "100", "1", s.share as f64, set(|n, v| n.share = v as u32)) }
                { slider("Candidate error rate", format!("{:.1}%", s.errors), "0", "5", "0.1", s.errors, set(|n, v| n.errors = v)) }
                { slider("Automatically roll back above", format!("{:.1}% errors", s.limit), "0.5", "5", "0.1", s.limit, set(|n, v| n.limit = v)) }
            </div>
            { match &*outcome {
                Ok(o) => results(&s, o),
                Err(e) => html! { <pre class="err">{ e.clone() }</pre> },
            } }
            <h3>{"The program behind these numbers"}</h3>
            <p class="hint">{"The controls write its settings block; the page runs it and lays out the eight lines it prints. The library functions it calls:"}</p>
            <div class="links">{ for links }</div>
            { (*rendered).clone() }
            <p class="hint">{"The research's pages 12 and 13, reproduced. Production rollback also needs observation windows, comparable workloads and state compatibility; withdrawing traffic never undoes what a version already did."}</p>
        </div>
    }
}
