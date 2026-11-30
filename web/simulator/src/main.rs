//! The page: the controls, then what X_eTaL computed with them, laid
//! out. Every number shown comes from `simulate` (the program
//! simulator.xtl and the Rollout library, run by X_eTaL's engine).

use simulator_web::{program, simulate, Mode, Outcome, Settings};
use web_sys::HtmlInputElement;
use yew::prelude::*;

fn slider(label: &str, value: String, min: &str, max: &str, step: &str, now: f64, on: Callback<f64>) -> Html {
    let oninput = Callback::from(move |e: InputEvent| {
        let input: HtmlInputElement = e.target_unchecked_into();
        if let Ok(v) = input.value().parse::<f64>() {
            on.emit(v);
        }
    });
    html! {
        <label class="control">
            <span class="name">{ label.to_string() }</span>
            <input type="range" min={min.to_string()} max={max.to_string()} step={step.to_string()} value={now.to_string()} {oninput} />
            <span class="value">{ value }</span>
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
        <section class="flow">
            <div class="incoming">{ format!("Incoming traffic: {} tx/s", s.rate) }</div>
            <div class="splitnote">{ split }</div>
            <div class="versions">
                { version_box("Stable v1", o.runs[0], "production responses", "stable") }
                { version_box("Candidate v2", o.runs[1], cand_note, "candidate") }
            </div>
        </section>
        <section class="figures">
            <div class="figure"><div class="fname">{"Deployment state"}</div><div class={classes!("fvalue", state_class)}>{ state_name(o.state) }</div></div>
            <div class="figure"><div class="fname">{"Estimated candidate errors/sec"}</div><div class="fvalue">{ format!("{:.2}", o.errors_per_sec) }</div></div>
            <div class="figure"><div class="fname">{"Total service executions/sec"}</div><div class="fvalue">{ o.executions }</div></div>
            if s.mode == Mode::AB {
                <div class="figure"><div class="fname">{"A/B cohorts of 1000 users"}</div><div class="fvalue">{ format!("{} / {}", o.cohorts[0], o.cohorts[1]) }</div></div>
            }
        </section>
        <section class="timeline">
            <h2>{"A canary at this error rate: 1 5 20 50 100 %, a decision a minute"}</h2>
            <div class="bars">
                { for o.canary.iter().enumerate().map(|(i, w)| {
                    let class = match w.state { 2 => "bar bad", 3 => "bar done", _ => "bar" };
                    let title = format!("minute {}: {} requests, {} errors -> {}% {}", i + 1, w.requests, w.errors, w.weight, state_name(w.state).to_lowercase());
                    html! {
                        <div class="slot" {title}>
                            <div class={class} style={format!("height: {}%", w.weight.max(1))}></div>
                            <div class="label">{ format!("{}%", w.weight) }</div>
                        </div>
                    }
                }) }
            </div>
            <p class="legend">{"Two good minutes (below half the limit) advance a step; above the limit the candidate is rolled back for good; in between it holds. Hover a bar for its numbers."}</p>
        </section>
        </>
    }
}

const REPO: &str = "https://github.com/softwarewrighter/X_eTaL-microservices";

fn sep() -> Html {
    html! { <span class="sep">{ "\u{00b7}" }</span> }
}

/// The footer, as the X_eTaL live demo and its siblings show it: the
/// copyright, the license, the repository, the way back to all pages,
/// the X_eTaL commit and the build.
fn footer() -> Html {
    html! {
        <footer>
            <span>{ "Copyright (c) 2026 Michael A Wright" }</span>{ sep() }
            <span>{ "MIT License" }</span>{ sep() }
            <a href={REPO} target="_blank">{ "Repository" }</a>{ sep() }
            <a href="../">{ "All pages" }</a>{ sep() }
            <span>{ format!("X_eTaL {}", env!("XETAL_SHA")) }</span>{ sep() }
            <span>{ format!("build (host {}, sha {}, {})", env!("BUILD_HOST"), env!("BUILD_SHA"), env!("BUILD_TIMESTAMP")) }</span>
        </footer>
    }
}

#[function_component(App)]
fn app() -> Html {
    let settings = use_state(Settings::page13);
    let s = *settings;
    let outcome = simulate(&s);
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
        html! { <button class={classes!("mode", (s.mode == m).then_some("on"))} {onclick}>{ label.to_string() }</button> }
    };
    let reset = {
        let settings = settings.clone();
        Callback::from(move |_| settings.set(Settings::page13()))
    };
    html! {
        <main>
            <header>
                <div class="brand">
                    <a href="../" title="All pages"><img class="logo" src="xetal-logo-blue.png" alt="X_eTaL" /></a>
                    <h1>{"Progressive deployment simulator"}</h1>
                </div>
                <p class="lede">{"A routing policy written in X_eTaL decides where each transaction goes and when a candidate version is rolled back. Every number on this page is computed in your browser by the X_eTaL program below, with the Rollout library of "}<a href="https://github.com/softwarewrighter/X_eTaL-microservices">{"X_eTaL-microservices"}</a>{"."}</p>
            </header>
            <section class="controls">
                <div class="modes">
                    { mode_button(Mode::Canary, "Canary") }
                    { mode_button(Mode::AB, "A/B") }
                    { mode_button(Mode::Shadow, "Shadow") }
                    <button class="reset" onclick={reset}>{"Page 13's settings"}</button>
                </div>
                { slider("Incoming transactions/sec", format!("{}", s.rate), "100", "5000", "100", s.rate as f64, set(|n, v| n.rate = v as u32)) }
                { slider("Candidate traffic allocation", format!("{}%", s.share), "0", "100", "1", s.share as f64, set(|n, v| n.share = v as u32)) }
                { slider("Candidate error rate", format!("{:.1}%", s.errors), "0", "5", "0.1", s.errors, set(|n, v| n.errors = v)) }
                { slider("Automatically roll back above", format!("{:.1}% errors", s.limit), "0.5", "5", "0.1", s.limit, set(|n, v| n.limit = v)) }
            </section>
            { match &outcome {
                Ok(o) => results(&s, o),
                Err(e) => html! { <pre class="error">{ e.clone() }</pre> },
            } }
            <details>
                <summary>{"The X_eTaL program behind these numbers"}</summary>
                <pre class="source">{ program(&s) }</pre>
            </details>
            <p class="caveat">{"The research's pages 12 and 13, reproduced. Production rollback also needs observation windows, comparable workloads and state compatibility; withdrawing traffic never undoes what a version already did."}</p>
            { footer() }
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<App>::new().render();
}
