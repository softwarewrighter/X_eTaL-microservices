//! The page: the simulator and the libraries down the side; for the
//! library chosen, its demos (editable and runnable), its reference, its
//! source, its types and the cross-reference of its exports. The address
//! names what is shown: #Rollout/canary, #simulator. Made from
//! X_eTaL-FBP's site.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

use xetal_microservices_site::render::decorated;
use xetal_microservices_site::{exports, library, ordered, used_by, Library, Place};

use crate::pocview::Poc;
use crate::studioview::Studio;
use crate::sim::Simulator;

const REPOSITORY: &str = "https://github.com/softwarewrighter/X_eTaL-microservices";

/// The address of the simulator.
const SIMULATOR: &str = "simulator";

/// The address of the proof of concept.
const POC: &str = "poc";

/// The address of the studio.
const STUDIO: &str = "studio";

/// The page an address names besides a library: the simulator, the
/// proof of concept, the studio, or none ("").
fn special(hash: &str) -> &'static str {
    match hash {
        SIMULATOR => SIMULATOR,
        POC => POC,
        STUDIO => STUDIO,
        _ => "",
    }
}

/// A program in its rendered form, as a block.
fn rendered(src: &str) -> Html {
    let body: String = xetal_play::decorated(src).iter().map(|s| xetal_view::html(std::slice::from_ref(s))).collect();
    Html::from_html_unchecked(AttrValue::from(format!("<pre class=\"xtl\">{body}</pre>")))
}

/// An export's type line (`l:s_tep : ...`): its name rendered under
/// the library's alias, its type as written.
fn type_line(alias: &str, line: &str) -> Html {
    let (name, ty) = line.split_once(" : ").unwrap_or((line, ""));
    let name = format!("{alias}{}", name.trim_start_matches("l:"));
    let html = format!(
        "<span class=\"tname\">{}</span> <span class=\"ttype\">: {}</span>",
        decorated(&name),
        ty.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    );
    Html::from_html_unchecked(AttrValue::from(format!("<div class=\"typeline\">{html}</div>")))
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Demos,
    Reference,
    Source,
    Types,
    CrossReference,
}

/// The address, without the #.
fn hash_now() -> String {
    let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
    hash.trim_start_matches('#').to_string()
}

/// What the address names: a library and one of its demos, or nothing
/// (the landing page).
fn from_hash() -> Option<(&'static Library, usize)> {
    let hash = hash_now();
    let (name, demo) = hash.split_once('/').unwrap_or((&hash, ""));
    let lib = library(name)?;
    Some((lib, lib.demos.iter().position(|d| d.name == demo).unwrap_or(0)))
}

/// The address of a library and demo, without the #.
fn hash_of(lib: &Library, demo: usize) -> String {
    let tail = lib.demos.get(demo).map(|d| format!("/{}", d.name)).unwrap_or_default();
    format!("{}{}", lib.name, tail)
}

fn set_hash(hash: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.location().set_hash(hash);
    }
}

fn to_top() {
    if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

#[derive(Clone, Default, PartialEq)]
struct Output {
    out: String,
    err: String,
    pictures: Vec<String>,
    ran: bool,
    elapsed_ms: Option<f64>,
}

fn sep() -> Html {
    html! { <span class="sep">{ "\u{00b7}" }</span> }
}

/// The footer, as the X_eTaL live demo and its siblings show it: the
/// copyright, the license, the repository, the X_eTaL commit and the
/// build (build.rs).
fn footer() -> Html {
    html! {
        <footer>
            <span>{ "Copyright (c) 2026 Michael A Wright" }</span>{ sep() }
            <span>{ "MIT License" }</span>{ sep() }
            <a href={REPOSITORY} target="_blank">{ "Repository" }</a>{ sep() }
            <span>{ format!("X_eTaL {}", env!("XETAL_SHA")) }</span>{ sep() }
            <span>{ format!("build (host {}, sha {}, {})", env!("BUILD_HOST"), env!("BUILD_SHA"), env!("BUILD_TIMESTAMP")) }</span>
        </footer>
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let start = from_hash();
    let first = ordered()[0];
    let lib = use_state(|| start.map(|s| s.0).unwrap_or(first));
    let demo = use_state(|| start.map(|s| s.1).unwrap_or(0));
    let page = use_state(|| special(&hash_now()));
    let home = use_state(|| start.is_none() && special(&hash_now()).is_empty());
    let tab = use_state(|| Tab::Demos);
    let text = use_state(|| start.and_then(|(l, i)| l.demos.get(i)).map(|d| d.source.to_string()).unwrap_or_default());
    let output = use_state(Output::default);
    let seed = use_state(|| 1u64);
    let editing = use_state(|| false);
    let library_menu = use_state(|| false);
    let source_view = use_memo((*text).clone(), |src| rendered(src));
    let import_view = use_memo((lib.name, lib.alias), |(name, alias)| rendered(&format!("{alias:?} u_se< {name:?}")));

    // The address last shown, so a change made here is not shown twice.
    let shown: Rc<RefCell<String>> = use_mut_ref(|| start.map(|(l, i)| hash_of(l, i)).unwrap_or_default());
    let choose = {
        let (lib, demo, text, output, shown, home, library_menu, editing, tab, page) =
            (lib.clone(), demo.clone(), text.clone(), output.clone(), shown.clone(), home.clone(), library_menu.clone(), editing.clone(), tab.clone(), page.clone());
        move |l: &'static Library, i: usize| {
            home.set(false);
            page.set("");
            library_menu.set(false);
            editing.set(false);
            tab.set(Tab::Demos);
            let hash = hash_of(l, i);
            *shown.borrow_mut() = hash.clone();
            set_hash(&hash);
            lib.set(l);
            demo.set(i);
            text.set(l.demos.get(i).map(|d| d.source.to_string()).unwrap_or_default());
            output.set(Output::default());
            to_top();
        }
    };

    // Back, forward and links to #Library/demo show what they name.
    {
        let (choose, shown, home, page) = (choose.clone(), shown.clone(), home.clone(), page.clone());
        use_effect_with((), move |_| {
            let on_change = Closure::<dyn Fn()>::new(move || match from_hash() {
                None if !special(&hash_now()).is_empty() => {
                    let p = special(&hash_now());
                    *shown.borrow_mut() = p.to_string();
                    home.set(false);
                    page.set(p);
                }
                None => {
                    *shown.borrow_mut() = String::new();
                    home.set(true);
                    page.set("");
                }
                Some((l, i)) => {
                    if hash_of(l, i) != *shown.borrow() {
                        choose(l, i);
                    }
                }
            });
            let window = web_sys::window();
            if let Some(w) = &window {
                let _ = w.add_event_listener_with_callback("hashchange", on_change.as_ref().unchecked_ref());
            }
            move || {
                if let Some(w) = window {
                    let _ = w.remove_event_listener_with_callback("hashchange", on_change.as_ref().unchecked_ref());
                }
            }
        });
    }

    let run = {
        let (text, output, seed) = (text.clone(), output.clone(), seed.clone());
        Callback::from(move |_| {
            let clock = web_sys::window().and_then(|w| w.performance());
            let start = clock.as_ref().map(|c| c.now());
            let r = xetal_play::run(&text, *seed);
            let elapsed_ms = start.zip(clock.as_ref()).map(|(start, clock)| clock.now() - start);
            output.set(Output { out: r.out, err: r.err, pictures: r.pictures, ran: true, elapsed_ms });
        })
    };
    let reroll = {
        let seed = seed.clone();
        Callback::from(move |_| seed.set(*seed % 1_000_003 * 7919 + 17))
    };
    let toggle_edit = {
        let editing = editing.clone();
        Callback::from(move |_| editing.set(!*editing))
    };
    let reset = {
        let (lib, demo, text, output, editing) = (lib.clone(), demo.clone(), text.clone(), output.clone(), editing.clone());
        Callback::from(move |_| {
            text.set(lib.demos.get(*demo).map(|d| d.source.to_string()).unwrap_or_default());
            output.set(Output::default());
            editing.set(false);
        })
    };
    let edit = {
        let (text, output) = (text.clone(), output.clone());
        Callback::from(move |e: InputEvent| {
            let area: HtmlTextAreaElement = e.target_unchecked_into();
            text.set(area.value());
            output.set(Output::default());
        })
    };
    let start_here = {
        let (home, shown, library_menu, page) = (home.clone(), shown.clone(), library_menu.clone(), page.clone());
        Callback::from(move |_| {
            *shown.borrow_mut() = String::new();
            set_hash("");
            home.set(true);
            page.set("");
            library_menu.set(false);
            to_top();
        })
    };
    let open_simulator = {
        let (home, shown, library_menu, page) = (home.clone(), shown.clone(), library_menu.clone(), page.clone());
        Callback::from(move |_: MouseEvent| {
            *shown.borrow_mut() = SIMULATOR.to_string();
            set_hash(SIMULATOR);
            home.set(false);
            page.set(SIMULATOR);
            library_menu.set(false);
            to_top();
        })
    };
    let open_poc = {
        let (home, shown, library_menu, page) = (home.clone(), shown.clone(), library_menu.clone(), page.clone());
        Callback::from(move |_: MouseEvent| {
            *shown.borrow_mut() = POC.to_string();
            set_hash(POC);
            home.set(false);
            page.set(POC);
            library_menu.set(false);
            to_top();
        })
    };
    let open_studio = {
        let (home, shown, library_menu, page) = (home.clone(), shown.clone(), library_menu.clone(), page.clone());
        Callback::from(move |_: MouseEvent| {
            *shown.borrow_mut() = STUDIO.to_string();
            set_hash(STUDIO);
            home.set(false);
            page.set(STUDIO);
            library_menu.set(false);
            to_top();
        })
    };
    // From the simulator's list of the functions it calls: the library's cross-reference.
    let open_library = {
        let (choose, tab) = (choose.clone(), tab.clone());
        Callback::from(move |name: &'static str| {
            if let Some(l) = library(name) {
                choose(l, 0);
                tab.set(Tab::CrossReference);
            }
        })
    };
    let toggle_library_menu = {
        let library_menu = library_menu.clone();
        Callback::from(move |_| library_menu.set(!*library_menu))
    };

    let nav = ordered().into_iter().map(|l| {
        let choose = choose.clone();
        let current = !*home && page.is_empty() && l.name == lib.name;
        html! {
            <li class={classes!(current.then_some("current"))} onclick={Callback::from(move |_| choose(l, 0))}>
                <span class="name">{ l.name }</span>
                <code class="alias">{ l.alias }</code>
                <span class="summary">{ l.summary }</span>
            </li>
        }
    });

    let landing = {
        let cards = ordered().into_iter().map(|l| {
            let choose = choose.clone();
            html! {
                <button class="card" onclick={Callback::from(move |_| choose(l, 0))}>
                    <span class="name">{ l.name }<code class="alias">{ l.alias }</code></span>
                    <span class="summary">{ l.summary }</span>
                </button>
            }
        });
        let try_it = {
            let open = open_simulator.clone();
            let poc = open_poc.clone();
            let studio = open_studio.clone();
            html! {
                <>
                <p><button class="run" onclick={open}>{ "Try it: the progressive deployment simulator (canary, A/B, shadow, rollback)" }</button></p>
                <p><button class="run" onclick={poc}>{ "Run the first proof of concept: services A -> B -> C, a bad version of B withdrawn automatically" }</button></p>
                <p><button class="run" onclick={studio}>{ "Open the studio: lay out clients, services and hosts on a grid, connect them, check and run them" }</button></p>
                </>
            }
        };
        html! {
            <div class="landing">
                <h2>{ "Microservices in X_eTaL" }</h2>
                <p class="lead">{ "A distributed application as executable data: service topologies, load balancing, progressive deployment and rollback written as pure X_eTaL functions over arrays, after Chris Richardson's Microservices Patterns, and run first as deterministic simulations." }</p>
                <pre class="typed">{ "  1000 tx/s --> [ route: 80 / 20 ] --+--> stable v1     800 tx/s\n                                     +--> candidate v2  200 tx/s  0.8% errors\n  policy' = decide(policy, metrics, history): advance, hold or roll back" }</pre>
                <p>{ "Policies in X_eTaL, mechanisms in Rust: where a transaction goes, which instance serves it and when a version is withdrawn are functions you can read, test and replay. Pick a library to run and edit its demos in your browser (WebAssembly); every library here, every X_eTaL-FBP library and every X_eTaL-libraries library can be imported with u_se<." }</p>
                { try_it }
                <h3>{ "The libraries" }</h3>
                <div class="cards">{ for cards }</div>
                <p class="more">{ "More of X_eTaL: " }
                    <a href="https://softwarewrighter.github.io/X_eTaL/">{ "the language's live demo" }</a>{ ", " }
                    <a href="https://softwarewrighter.github.io/X_eTaL-FBP/">{ "flow-based programming" }</a>{ ", " }
                    <a href="https://softwarewrighter.github.io/X_eTaL-libraries/">{ "the libraries" }</a>{ ", " }
                    <a href="https://softwarewrighter.github.io/X_eTaL-games/">{ "games" }</a>{ "." }
                </p>
            </div>
        }
    };

    let l: &'static Library = *lib;
    let tabs = [(Tab::Demos, "Demos"), (Tab::Reference, "Reference"), (Tab::Source, "Source"), (Tab::Types, "Types"), (Tab::CrossReference, "Cross-reference")].into_iter().map(|(t, label)| {
        let tab = tab.clone();
        let current = *tab == t;
        html! { <button class={classes!("tab", current.then_some("current"))} onclick={Callback::from(move |_| tab.set(t))}>{ label }</button> }
    });
    let body = match *tab {
        Tab::Demos => {
            let chips = l.demos.iter().enumerate().map(|(i, d)| {
                let choose = choose.clone();
                let current = i == *demo;
                html! { <button class={classes!("chip", current.then_some("current"))} onclick={Callback::from(move |_| choose(l, i))}>{ format!("{}.xtl", d.name) }</button> }
            });
            let pictures = output.pictures.iter().map(|svg| Html::from_html_unchecked(AttrValue::from(svg.clone())));
            let source = if *editing {
                html! { <div class="edit">
                    <div class="pane"><div class="label">{ "ASCII (as typed)" }</div>
                        <textarea class="editor" spellcheck="false" value={(*text).clone()} oninput={edit}
                            rows={(text.lines().count() + 1).max(8).to_string()} />
                    </div>
                    <div class="pane"><div class="label">{ "Rendered" }</div>{ (*source_view).clone() }</div>
                </div> }
            } else {
                (*source_view).clone()
            };
            html! {
                <div class="demos">
                    <div class="chips">{ for chips }</div>
                    { source }
                    <div class="actions">
                        <button class="run" onclick={run}>{ "Run" }</button>
                        <button onclick={toggle_edit}>{ if *editing { "Done editing" } else { "Edit" } }</button>
                        <button onclick={reset}>{ "Reset" }</button>
                        <button onclick={reroll} title="a new seed for r_oll!">{ format!("Seed {}", *seed) }</button>
                        if let Some(ms) = output.elapsed_ms {
                            <span class="run-timing" role="status">{ format!("Run time: {:.2} s", ms / 1000.0) }</span>
                        }
                        <span class="hint">{ "Edit types the program in ASCII beside its rendered form; change a rate or a capacity and run it again." }</span>
                    </div>
                    if output.ran {
                        <div class="pictures">{ for pictures }</div>
                        <pre class="out">{ &output.out }</pre>
                        if !output.err.is_empty() { <pre class="err">{ &output.err }</pre> }
                    }
                </div>
            }
        }
        Tab::Reference => html! { <div class="docs">{ Html::from_html_unchecked(AttrValue::from(l.docs)) }</div> },
        Tab::Source => rendered(l.source),
        Tab::Types => html! { <div class="types">{ for l.types.lines().map(|t| type_line(l.alias, t)) }</div> },
        Tab::CrossReference => {
            let rows = exports(l).into_iter().map(|name| {
                let places = used_by(l, name).into_iter().map(|p| match p {
                    Place::Source(lib_name) => {
                        let target = library(lib_name);
                        let (choose, tab) = (choose.clone(), tab.clone());
                        let onclick = Callback::from(move |_| if let Some(t) = target { choose(t, 0); tab.set(Tab::Source); });
                        let label = if lib_name == l.name { format!("{lib_name} (itself)") } else { lib_name.to_string() };
                        html! { <button class="place" {onclick}>{ format!("{label} source") }</button> }
                    }
                    Place::Demo(lib_name, demo_name) => {
                        let target = library(lib_name).and_then(|t| t.demos.iter().position(|d| d.name == demo_name).map(|i| (t, i)));
                        let choose = choose.clone();
                        let onclick = Callback::from(move |_| if let Some((t, i)) = target { choose(t, i); });
                        html! { <button class="place" {onclick}>{ format!("{lib_name} demo {demo_name}.xtl") }</button> }
                    }
                    Place::Simulator => html! { <button class="place" onclick={open_simulator.clone()}>{ "the simulator" }</button> },
                    Place::Poc => html! { <button class="place" onclick={open_poc.clone()}>{ "the proof of concept" }</button> },
                    Place::Studio => html! { <button class="place" onclick={open_studio.clone()}>{ "the studio" }</button> },
                });
                let code = Html::from_html_unchecked(AttrValue::from(format!("<code class=\"xtl\">{}</code>", decorated(&format!("{}{name}", l.alias)))));
                html! { <tr><td>{ code }</td><td class="places">{ for places }</td></tr> }
            });
            html! {
                <div class="xref">
                    <p class="hint">{ "Each export, and where it is used: in this library (other exports built on it), the other libraries, the demos, the simulator, the proof of concept, the studio." }</p>
                    <table><thead><tr><th>{ "Export" }</th><th>{ "Used in" }</th></tr></thead><tbody>{ for rows }</tbody></table>
                </div>
            }
        }
    };

    html! {
        <>
        <header>
            <img src="xetal-logo-blue.png" alt="X_eTaL" />
            <div>
                <h1>{ "X_eTaL-microservices" }</h1>
                <p>{ "Microservices and distributed application architecture written in X_eTaL, the eXperimental Extensible Typed Array Language: run the simulator and the demos, edit them, read the references." }</p>
            </div>
        </header>
        <main>
            <nav aria-label="Libraries">
                <button class="library-toggle" onclick={toggle_library_menu} aria-controls="library-list" aria-expanded={library_menu.to_string()}>{ "Browse libraries" }</button>
                <ul id="library-list" class={classes!("library-list", (*library_menu).then_some("open"))}>
                    <li class={classes!("start", home.then_some("current"))} onclick={start_here}><span class="name">{ "Start here" }</span></li>
                    <li class={classes!((*page == SIMULATOR).then_some("current"))} onclick={open_simulator.clone()}>
                        <span class="name">{ "Deployment simulator" }</span>
                        <span class="summary">{ "canary, A/B and shadow deployment and the rollback decision, live (the research's pages 12 and 13)" }</span>
                    </li>
                    <li class={classes!((*page == POC).then_some("current"))} onclick={open_poc.clone()}>
                        <span class="name">{ "Proof of concept" }</span>
                        <span class="summary">{ "services A -> B -> C, a canary of B, the bad version withdrawn by Rollout or Health (the research's page 28)" }</span>
                    </li>
                    <li class={classes!((*page == STUDIO).then_some("current"))} onclick={open_studio.clone()}>
                        <span class="name">{ "Studio" }</span>
                        <span class="summary">{ "a distributed application on one 2D view: hosts, instances, calls; check and run it" }</span>
                    </li>
                    { for nav }
                </ul>
            </nav>
            if *home {
                <section>{ landing }</section>
            } else if *page == SIMULATOR {
                <section>
                    <h2>{ "Progressive deployment simulator" }</h2>
                    <Simulator open={open_library.clone()} />
                </section>
            } else if *page == POC {
                <section>
                    <h2>{ "First proof of concept: a service deployment" }</h2>
                    <Poc open={open_library.clone()} />
                </section>
            } else if *page == STUDIO {
                <section>
                    <h2>{ "Studio: a distributed application" }</h2>
                    <Studio open={open_library} />
                </section>
            } else {
                <section>
                    <h2>{ l.name }<code class="alias">{ l.alias }</code></h2>
                    <p class="summary">{ l.summary }</p>
                    <div class="import">{ (*import_view).clone() }</div>
                    <div class="tabs">{ for tabs }</div>
                    { body }
                </section>
            }
        </main>
        { footer() }
        </>
    }
}
