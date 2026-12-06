//! The first proof of concept as a page: pick a candidate version of
//! service B, run the X_eTaL program in the browser, and see its canary
//! window by window (weight, state, who withdrew it) and the program's
//! own output; then the program, rendered, with the library functions
//! it calls.

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use yew::prelude::*;

use xetal_microservices_site::poc::{program, simulate, Run, Settings, CANDIDATES};
use xetal_microservices_site::render::decorated;

use crate::sim::function_links;

fn state_name(s: u32) -> &'static str {
    match s {
        2 => "rolled back",
        3 => "promoted",
        _ => "running",
    }
}

fn chart(run: &Run) -> Html {
    html! {
        <>
        <div class="bars">
            { for run.windows.iter().map(|w| {
                let class = match w.state { 2 => "bar bad", 3 => "bar done", _ => "bar" };
                let mut title = format!("window {} ({}-{} s): candidate at {}%, {}", w.window, 10 * (w.window - 1), 10 * w.window, w.weight, state_name(w.state));
                if let Some(by) = &w.withdrawn {
                    title.push_str(&format!(", withdrawn by {by}"));
                }
                html! {
                    <div class="slot" {title}>
                        <div class={class} style={format!("height: {}%", w.weight.max(1))}></div>
                        <div class="blabel">{ format!("{}%", w.weight) }</div>
                    </div>
                }
            }) }
        </div>
        { for run.windows.iter().filter_map(|w| w.withdrawn.as_ref().map(|by| html! {
            <p class="verdict bad">{ format!("Withdrawn in window {} by {by}.", w.window) }</p>
        })) }
        if run.windows.last().is_some_and(|w| w.state == 3) {
            <p class="verdict good">{ format!("Promoted in window {}.", run.windows.iter().find(|w| w.state == 3).map_or(0, |w| w.window)) }</p>
        }
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Show a library (its name): the links to the functions it calls.
    pub open: Callback<&'static str>,
}

#[function_component(Poc)]
pub fn poc(props: &Props) -> Html {
    let candidate = use_state(|| 1u32);
    let running = use_state(|| false);
    let result = use_state(|| None::<(u32, Result<Run, String>)>);
    // A run takes seconds: let "Running..." paint first, then run.
    {
        let (running, result, candidate) = (running.clone(), result.clone(), candidate.clone());
        use_effect_with(*running, move |&now| {
            if now {
                let k = *candidate;
                let f = Closure::once_into_js(move || {
                    result.set(Some((k, simulate(&Settings::page(k)))));
                    running.set(false);
                });
                if let Some(w) = web_sys::window() {
                    let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), 30);
                }
            }
        });
    }
    let text = program(&Settings::page(*candidate));
    let rendered = use_memo(text.clone(), |t| Html::from_html_unchecked(AttrValue::from(format!("<pre class=\"xtl\">{}</pre>", decorated(t)))));
    let choose = |k: u32| {
        let (candidate, running, result) = (candidate.clone(), running.clone(), result.clone());
        Callback::from(move |_| {
            if !*running {
                candidate.set(k);
                result.set(None);
                running.set(true);
            }
        })
    };
    let shown = match &*result {
        Some((k, r)) if *k == *candidate => Some(r),
        _ => None,
    };
    html! {
        <div class="simulator">
            <p class="summary">{"The research's first proof of concept. Three services in a path: A transforms an input array, B aggregates it, C validates and records it. A new version of B is deployed in window 3 and a canary starts (5, 25, 50, 100 %). Rollout routes each transaction to a stable cohort, Balance picks B's instance, Envelope types each call's outcome against a 200 ms deadline, and Health checks a heartbeat a second per version against known answers. The candidate is withdrawn when its error rate passes 2 % or its heartbeats fall below semantic health."}</p>
            <div class="chips">
                { for (1..=3u32).map(|k| html! {
                    <button class={classes!("chip", (*candidate == k).then_some("current"))} disabled={*running} onclick={choose(k)}>
                        { format!("Run: {}", CANDIDATES[(k - 1) as usize]) }
                    </button>
                }) }
            </div>
            <p class="hint">{"On this page a window has 200 domain transactions (20 a second) and Rollout's minimum sample is 20, a fifth of just poc's, so a run takes a few seconds; the outcomes are the same. Hover a bar for its window."}</p>
            if *running {
                <p class="verdict">{ format!("Running \"{}\" in X_eTaL...", CANDIDATES[(*candidate - 1) as usize]) }</p>
            }
            { match shown {
                Some(Ok(run)) => html! {
                    <>
                    <h3>{"The candidate's weight, window by window"}</h3>
                    { chart(run) }
                    <h3>{"What the program printed"}</h3>
                    <pre class="out">{ run.text.clone() }</pre>
                    </>
                },
                Some(Err(e)) => html! { <pre class="err">{ e.clone() }</pre> },
                None => html! {},
            } }
            <h3>{"The program"}</h3>
            <p class="hint">{"demos/service-deployment/service-deployment.xtl, with the page's settings block; the library functions it calls:"}</p>
            { function_links(&text, &props.open) }
            { (*rendered).clone() }
        </div>
    }
}
