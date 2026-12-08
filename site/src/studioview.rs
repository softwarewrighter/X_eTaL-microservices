//! The studio: a distributed application on one 2D view, as an IDE is
//! for one program. The explorer (clients, services and their versions,
//! hosts), the grid (hosts as cells, the instances on each, arrows for
//! the calls between services), the inspector (the part selected, to
//! change) and the console (the checks, a run, the description as
//! X_eTaL). Every change is checked by X_eTaL at once; a run is X_eTaL
//! too (the System library).

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use xetal_microservices_site::render::decorated;
use xetal_microservices_site::studio::{check, run, Run, System, COLUMNS, ROWS};

use crate::sim::function_links;

/// A change to the description, giving the selection after it (or none
/// to keep the selection).
type Change = Box<dyn Fn(&mut System) -> Option<Sel>>;

/// A cell's size and the gap between cells on the grid, in pixels.
const CELL_W: f64 = 200.0;
const CELL_H: f64 = 130.0;
const GAP: f64 = 56.0;

/// How many windows a run has.
const WINDOWS: u32 = 10;

/// A color per service.
const COLORS: [&str; 8] = ["#2f6fb0", "#b0602f", "#3d8b4f", "#8a4fa8", "#a83f5a", "#5a7a8a", "#9a8a2f", "#4f5fa8"];

fn color(s: usize) -> &'static str {
    COLORS[s % COLORS.len()]
}

/// What is selected.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sel {
    None,
    Host(usize),
    Cell(u32, u32),
    Service(usize),
    Instance(usize),
    Client(usize),
}

/// The center of a cell.
fn center(row: u32, column: u32) -> (f64, f64) {
    (GAP / 2.0 + (column - 1) as f64 * (CELL_W + GAP) + CELL_W / 2.0, GAP / 2.0 + (row - 1) as f64 * (CELL_H + GAP) + CELL_H / 2.0)
}

/// An arrow from one cell to another, from border to border.
fn arrow(a: (u32, u32), b: (u32, u32), label: &str, offset: f64) -> Html {
    let (x1, y1) = center(a.0, a.1);
    let (x2, y2) = center(b.0, b.1);
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    // Leave each cell at its border (with a margin), shifted sideways so
    // two arrows between the same cells do not overlap.
    let t = ((CELL_W / 2.0 + 6.0) / ux.abs().max(1e-9)).min((CELL_H / 2.0 + 6.0) / uy.abs().max(1e-9));
    let (nx, ny) = (-uy * offset, ux * offset);
    let (sx, sy, ex, ey) = (x1 + ux * t + nx, y1 + uy * t + ny, x2 - ux * t + nx, y2 - uy * t + ny);
    html! {
        <g class="call">
            <line x1={sx.to_string()} y1={sy.to_string()} x2={ex.to_string()} y2={ey.to_string()} marker-end="url(#head)" />
            <text x={((sx + ex) / 2.0 + nx).to_string()} y={((sy + ey) / 2.0 + ny - 4.0).to_string()}>{ label.to_string() }</text>
        </g>
    }
}

fn number_input(value: u32, min: u32, max: u32, on: Callback<u32>) -> Html {
    let onchange = Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        if let Ok(v) = input.value().trim().parse::<u32>() {
            on.emit(v.clamp(min, max));
        }
    });
    html! { <input type="number" class="num" value={value.to_string()} min={min.to_string()} max={max.to_string()} {onchange} /> }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Show a library (its name): the links to the functions it calls.
    pub open: Callback<&'static str>,
}

#[function_component(Studio)]
pub fn studio(props: &Props) -> Html {
    let sys = use_state(System::example);
    let sel = use_state(|| Sel::None);
    let shown = use_state(|| false);
    let running = use_state(|| false);
    let result = use_state(|| None::<(System, Result<Run, String>)>);
    let problems = use_memo((*sys).clone(), check);

    // A run takes a moment: let "Running..." paint first, then run.
    {
        let (running, result, sys) = (running.clone(), result.clone(), sys.clone());
        use_effect_with(*running, move |&now| {
            if now {
                let s = (*sys).clone();
                let f = Closure::once_into_js(move || {
                    let r = run(&s, WINDOWS, 2026);
                    result.set(Some((s, r)));
                    running.set(false);
                });
                if let Some(w) = web_sys::window() {
                    let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), 30);
                }
            }
        });
    }

    // Change the description (and keep the selection valid).
    let edit = {
        let (sys, sel) = (sys.clone(), sel.clone());
        move |f: Change| {
            let mut s = (*sys).clone();
            if let Some(next) = f(&mut s) {
                sel.set(next);
            }
            sys.set(s);
        }
    };
    let select = |s: Sel| {
        let sel = sel.clone();
        Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            sel.set(s);
        })
    };
    // A click on a host: with an instance selected, move it there.
    let click_host = |h: usize| {
        let (sel, edit) = (sel.clone(), edit.clone());
        Callback::from(move |e: MouseEvent| {
            e.stop_propagation();
            if let Sel::Instance(i) = *sel {
                edit(Box::new(move |s| {
                    s.move_instance(i, h);
                    Some(Sel::Host(h))
                }));
            } else {
                sel.set(Sel::Host(h));
            }
        })
    };

    let s: &System = &sys;
    let issues: Vec<(u32, u32)> = match &*problems {
        Ok(p) => p.clone(),
        Err(_) => Vec::new(),
    };
    let flagged_instance = |i: usize| issues.contains(&(1, i as u32 + 1));
    let flagged_host = |h: usize| issues.contains(&(5, h as u32 + 1));
    let last_run: Option<&Run> = match &*result {
        Some((at, Ok(r))) if at == s => Some(r),
        _ => None,
    };

    // The explorer.
    let explorer = {
        let clients = s.clients.iter().enumerate().map(|(c, x)| {
            html! { <li class={classes!((*sel == Sel::Client(c)).then_some("current"))} onclick={select(Sel::Client(c))}>{ format!("{} -> {}", x.name, s.services.get(x.entry).map_or("?", |n| n.as_str())) }</li> }
        });
        let services = s.services.iter().enumerate().map(|(k, name)| {
            let versions: Vec<String> = s.versions_of(k).iter().map(|&r| format!("v{}", s.versions[r].version)).collect();
            html! {
                <li class={classes!((*sel == Sel::Service(k)).then_some("current"))} onclick={select(Sel::Service(k))}>
                    <span class="dot" style={format!("background: {}", color(k))}></span>{ format!("{name}  {}", versions.join(" ")) }
                </li>
            }
        });
        let hosts = s.hosts.iter().enumerate().map(|(h, x)| {
            html! { <li class={classes!((*sel == Sel::Host(h)).then_some("current"), (!x.up).then_some("down"))} onclick={select(Sel::Host(h))}>{ format!("{}{}", x.name, if x.up { "" } else { " (down)" }) }</li> }
        });
        let add_service = {
            let edit = edit.clone();
            Callback::from(move |_| edit(Box::new(|s| Some(Sel::Service(s.add_service())))))
        };
        html! {
            <div class="explorer">
                <div class="label">{"Clients"}</div><ul>{ for clients }</ul>
                <div class="label">{"Services"}</div><ul>{ for services }</ul>
                <button class="small" onclick={add_service}>{"+ service"}</button>
                <div class="label">{"Hosts"}</div><ul>{ for hosts }</ul>
            </div>
        }
    };

    // The grid.
    let grid = {
        let width = COLUMNS as f64 * (CELL_W + GAP);
        let height = ROWS as f64 * (CELL_H + GAP);
        let mut cells = Vec::new();
        for row in 1..=ROWS {
            for column in 1..=COLUMNS {
                let (x, y) = center(row, column);
                let style = format!("left: {}px; top: {}px; width: {}px; height: {}px", x - CELL_W / 2.0, y - CELL_H / 2.0, CELL_W, CELL_H);
                cells.push(match s.host_at(row, column) {
                    Some(h) => {
                        let host = &s.hosts[h];
                        let on = s.on_host(h);
                        let chips = on.iter().map(|&i| {
                            let x = &s.instances[i];
                            let badge = last_run.and_then(|r| r.instances.get(i)).map(|n| {
                                let mean = if n[0] > 0 { n[3] / n[0] } else { 0 };
                                format!("{} calls, {} ms{}", n[0], mean, if n[2] > 0 { format!(", {} t/o", n[2]) } else { String::new() })
                            });
                            html! {
                                <button class={classes!("inst", (*sel == Sel::Instance(i)).then_some("current"), flagged_instance(i).then_some("bad"))}
                                    style={format!("border-color: {}; color: {}", color(x.service), color(x.service))}
                                    title="select, then click a host to move it" onclick={select(Sel::Instance(i))}>
                                    { s.label(i) }
                                    if let Some(b) = badge { <span class="badge">{ b }</span> }
                                </button>
                            }
                        });
                        let class = classes!("host", (!host.up).then_some("down"), (*sel == Sel::Host(h)).then_some("current"), flagged_host(h).then_some("bad"), matches!(*sel, Sel::Instance(_)).then_some("target"));
                        html! {
                            <div {class} {style} onclick={click_host(h)}>
                                <div class="hname">{ format!("{}  {}/{}{}", host.name, on.len(), host.capacity, if host.up { "" } else { "  DOWN" }) }</div>
                                <div class="insts">{ for chips }</div>
                            </div>
                        }
                    }
                    None => html! {
                        <div class={classes!("cell", (*sel == Sel::Cell(row, column)).then_some("current"))} {style} onclick={select(Sel::Cell(row, column))}>{"empty cell"}</div>
                    },
                });
            }
        }
        // The calls: an arrow from each host running the caller to each
        // running the one called (on another host).
        let mut arrows = Vec::new();
        for c in &s.connections {
            let mut pairs = Vec::new();
            for a in &s.instances {
                for b in &s.instances {
                    if a.service == c.from && b.service == c.to && a.host != b.host && !pairs.contains(&(a.host, b.host)) {
                        pairs.push((a.host, b.host));
                    }
                }
            }
            for (a, b) in pairs {
                let (ha, hb) = (&s.hosts[a], &s.hosts[b]);
                let back = s.connections.iter().any(|d| d.from == c.to && d.to == c.from);
                arrows.push(arrow((ha.row, ha.column), (hb.row, hb.column), &format!("{} -> {}", s.services[c.from], s.services[c.to]), if back || a > b { 8.0 } else { -8.0 }));
            }
        }
        let clients = s.clients.iter().map(|c| {
            html! { <span class="client">{ format!("client {}: {} a window into {}, {} ms deadline", c.name, c.rate, s.services.get(c.entry).map_or("?", |n| n.as_str()), c.deadline) }</span> }
        });
        let local: Vec<String> = s.connections.iter().filter(|c| s.instances.iter().any(|a| a.service == c.from && s.instances.iter().any(|b| b.service == c.to && b.host == a.host))).map(|c| format!("{} -> {}", s.services[c.from], s.services[c.to])).collect();
        html! {
            <div class="gridpane" onclick={select(Sel::None)}>
                <div class="clients">{ for clients }</div>
                <div class="grid" style={format!("width: {width}px; height: {height}px")}>
                    { for cells }
                    <svg class="calls" width={width.to_string()} height={height.to_string()}>
                        <defs><marker id="head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" /></marker></defs>
                        { for arrows }
                    </svg>
                </div>
                if !local.is_empty() {
                    <p class="hint">{ format!("Also within a host: {}.", local.join(", ")) }</p>
                }
            </div>
        }
    };

    // The inspector.
    let inspector = match *sel {
        Sel::None => html! { <p class="hint">{"Select a client, service, host or instance (on the grid or in the explorer). Select an instance, then click a host to move it there (the host is selected after); select an empty cell to add a host."}</p> },
        Sel::Cell(row, column) => {
            let edit = edit.clone();
            let add = Callback::from(move |_| edit(Box::new(move |s| s.add_host(row, column).map(Sel::Host))));
            html! { <><h4>{ format!("Empty cell {row}, {column}") }</h4><button onclick={add}>{"Add a host here"}</button></> }
        }
        Sel::Host(h) if h < s.hosts.len() => {
            let host = &s.hosts[h];
            let toggle = {
                let edit = edit.clone();
                Callback::from(move |_| edit(Box::new(move |s| { s.hosts[h].up = !s.hosts[h].up; None })))
            };
            let capacity = {
                let edit = edit.clone();
                Callback::from(move |v: u32| edit(Box::new(move |s| { s.hosts[h].capacity = v; None })))
            };
            let remove = {
                let edit = edit.clone();
                Callback::from(move |_| edit(Box::new(move |s| { s.remove_host(h); Some(Sel::None) })))
            };
            let on: Vec<String> = s.on_host(h).iter().map(|&i| s.label(i)).collect();
            html! {
                <>
                <h4>{ format!("Host {} (cell {}, {})", host.name, host.row, host.column) }</h4>
                <p>{ if host.up { "Up." } else { "Down: its instances answer nothing." } }</p>
                <button class={classes!((!host.up).then_some("bad"))} onclick={toggle}>{ if host.up { "Mark down" } else { "Bring up" } }</button>
                <p><label>{"Capacity (instances) "}{ number_input(host.capacity, 0, 16, capacity) }</label></p>
                <p>{ format!("Runs: {}", if on.is_empty() { "nothing".to_string() } else { on.join(", ") }) }</p>
                <button onclick={remove}>{"Remove the host and its instances"}</button>
                </>
            }
        }
        Sel::Instance(i) if i < s.instances.len() => {
            let x = &s.instances[i];
            let remove = {
                let edit = edit.clone();
                Callback::from(move |_| edit(Box::new(move |s| { s.remove_instance(i); Some(Sel::None) })))
            };
            let numbers = last_run.and_then(|r| r.instances.get(i)).map(|n| {
                html! { <p>{ format!("Last run: {} calls, {} ok, {} timeouts, mean {} ms.", n[0], n[1], n[2], if n[0] > 0 { n[3] / n[0] } else { 0 }) }</p> }
            });
            html! {
                <>
                <h4>{ format!("Instance {} on {}", s.label(i), s.hosts[x.host].name) }</h4>
                <p class="hint">{"Click a host on the grid to move it there."}</p>
                { numbers.unwrap_or_default() }
                <button onclick={remove}>{"Remove the instance"}</button>
                </>
            }
        }
        Sel::Service(k) if k < s.services.len() => {
            let rows = s.versions_of(k).into_iter().map(|r| {
                let v = &s.versions[r];
                let field = |f: fn(&mut System, usize, u32)| {
                    let edit = edit.clone();
                    Callback::from(move |val: u32| edit(Box::new(move |s| { f(s, r, val); None })))
                };
                let places = s.hosts.iter().enumerate().map(|(h, host)| {
                    let edit = edit.clone();
                    let version = v.version;
                    let onclick = Callback::from(move |_| edit(Box::new(move |s| Some(Sel::Instance(s.place(k, version, h))))));
                    html! { <button class="small" {onclick}>{ host.name.clone() }</button> }
                });
                let n = s.instances.iter().filter(|x| x.service == k && x.version == v.version).count();
                html! {
                    <div class="version">
                        <div><b>{ format!("v{}", v.version) }</b>{ format!("  {n} instance{}", if n == 1 { "" } else { "s" }) }</div>
                        <code class="code">{ format!("{{ x -> {} }}", v.code) }</code>
                        <div class="fields">
                            <label>{"weight "}{ number_input(v.weight, 0, 100, field(|s, r, x| s.versions[r].weight = x)) }</label>
                            <label>{"base ms "}{ number_input(v.base, 1, 1000, field(|s, r, x| s.versions[r].base = x)) }</label>
                            <label>{"spread ms "}{ number_input(v.spread, 0, 1000, field(|s, r, x| s.versions[r].spread = x)) }</label>
                        </div>
                        <div class="place">{"Place on: "}{ for places }</div>
                    </div>
                }
            });
            let add_version = {
                let edit = edit.clone();
                Callback::from(move |_| edit(Box::new(move |s| { s.add_version(k); None })))
            };
            let calls = s.connections.iter().enumerate().filter(|(_, c)| c.from == k).map(|(j, c)| {
                let (e1, e2) = (edit.clone(), edit.clone());
                let timeout = Callback::from(move |v: u32| e1(Box::new(move |s| { s.connections[j].timeout = v; None })));
                let remove = Callback::from(move |_| e2(Box::new(move |s| { s.disconnect(j); None })));
                html! { <div class="conn">{ format!("calls {}, timeout ms ", s.services[c.to]) }{ number_input(c.timeout, 1, 5000, timeout) }<button class="small" onclick={remove}>{"x"}</button></div> }
            });
            let connect = s.services.iter().enumerate().filter(|(j, _)| *j != k && !s.connections.iter().any(|c| c.from == k && c.to == *j)).map(|(j, name)| {
                let edit = edit.clone();
                let onclick = Callback::from(move |_| edit(Box::new(move |s| { s.connect(k, j); None })));
                html! { <button class="small" {onclick}>{ name.clone() }</button> }
            });
            let callers: Vec<String> = s.connections.iter().filter(|c| c.to == k).map(|c| s.services[c.from].clone()).collect();
            html! {
                <>
                <h4>{ format!("Service {}", s.services[k]) }</h4>
                <p>{ format!("Called by: {}", if callers.is_empty() { "none".to_string() } else { callers.join(", ") }) }</p>
                { for calls }
                <div class="place">{"Call: "}{ for connect }</div>
                <div class="label">{"Versions"}</div>
                { for rows }
                <button class="small" onclick={add_version}>{"+ version"}</button>
                <p class="hint">{"Editing a version's code comes next; for now its code is shown."}</p>
                </>
            }
        }
        Sel::Client(c) if c < s.clients.len() => {
            let x = &s.clients[c];
            let field = |f: fn(&mut System, usize, u32)| {
                let edit = edit.clone();
                Callback::from(move |val: u32| edit(Box::new(move |s| { f(s, c, val); None })))
            };
            let entries = s.services.iter().enumerate().map(|(k, name)| {
                let edit = edit.clone();
                let onclick = Callback::from(move |_| edit(Box::new(move |s| { s.clients[c].entry = k; None })));
                html! { <button class={classes!("small", (x.entry == k).then_some("current"))} {onclick}>{ name.clone() }</button> }
            });
            html! {
                <>
                <h4>{ format!("Client {}", x.name) }</h4>
                <div class="place">{"Enters: "}{ for entries }</div>
                <p><label>{"Transactions a window "}{ number_input(x.rate, 1, 1000, field(|s, c, v| s.clients[c].rate = v)) }</label></p>
                <p><label>{"Deadline ms "}{ number_input(x.deadline, 1, 5000, field(|s, c, v| s.clients[c].deadline = v)) }</label></p>
                </>
            }
        }
        _ => html! {},
    };

    // The console.
    let checks = match &*problems {
        Ok(p) if p.is_empty() => html! { <p class="verdict good">{"Checks: no problems."}</p> },
        Ok(p) => html! { <ul class="problems">{ for p.iter().map(|&(code, item)| html! { <li class="verdict bad">{ s.problem_text(code, item) }</li> }) }</ul> },
        Err(e) => html! { <pre class="err">{ e.clone() }</pre> },
    };
    let start_run = {
        let (running, result) = (running.clone(), result.clone());
        Callback::from(move |_| {
            if !*running {
                result.set(None);
                running.set(true);
            }
        })
    };
    let reset = {
        let (sys, sel, result) = (sys.clone(), sel.clone(), result.clone());
        Callback::from(move |_| {
            sys.set(System::example());
            sel.set(Sel::None);
            result.set(None);
        })
    };
    let toggle_shown = {
        let shown = shown.clone();
        Callback::from(move |_| shown.set(!*shown))
    };
    let run_view = match &*result {
        Some((at, Ok(r))) => {
            let stale = at != s;
            let clients = r.clients.iter().enumerate().map(|(c, n)| {
                let name = at.clients.get(c).map_or("?".to_string(), |x| x.name.clone());
                let mean = if n[0] > 0 { n[4] / n[0] } else { 0 };
                html! { <p class={classes!("verdict", if n[1] == n[0] { "good" } else { "bad" })}>{ format!("Client {name}: {} transactions, {} ok, {} timed out, {} failed, mean {mean} ms end to end.", n[0], n[1], n[2], n[3]) }</p> }
            });
            html! {
                <>
                if stale { <p class="hint">{"The description has changed since this run: run it again."}</p> }
                { for clients }
                <table class="numbers"><thead><tr><th>{"instance"}</th><th>{"host"}</th><th>{"calls"}</th><th>{"ok"}</th><th>{"timeouts"}</th><th>{"mean ms"}</th></tr></thead>
                <tbody>{ for r.instances.iter().enumerate().map(|(i, n)| html! {
                    <tr><td>{ if i < at.instances.len() { at.label(i) } else { String::new() } }</td><td>{ at.instances.get(i).map_or(String::new(), |x| at.hosts[x.host].name.clone()) }</td>
                    <td>{ n[0] }</td><td>{ n[1] }</td><td>{ n[2] }</td><td>{ if n[0] > 0 { n[3] / n[0] } else { 0 } }</td></tr>
                }) }</tbody></table>
                </>
            }
        }
        Some((_, Err(e))) => html! { <pre class="err">{ e.clone() }</pre> },
        None => html! {},
    };
    let program = s.run_program(WINDOWS, 2026);
    let console = html! {
        <div class="console">
            <div class="actions">
                <button class="run" disabled={*running} onclick={start_run}>{ format!("Run {WINDOWS} windows") }</button>
                <button onclick={toggle_shown}>{ if *shown { "Hide the X_eTaL" } else { "Show the description as X_eTaL" } }</button>
                <button onclick={reset}>{"Reset to the example"}</button>
                if *running { <span class="hint">{"Running in X_eTaL..."}</span> }
            </div>
            { checks }
            { run_view }
            if *shown {
                <p class="hint">{"The program the page writes from the description and runs (the library functions it calls):"}</p>
                { function_links(&program, &props.open) }
                { Html::from_html_unchecked(AttrValue::from(format!("<pre class=\"xtl\">{}</pre>", decorated(&program)))) }
            }
        </div>
    };

    html! {
        <div class="studio">
            <p class="summary">{"A distributed application on one view: clients and services, their versions placed as instances on hosts, the calls between them. Change anything and X_eTaL checks it at once; run it and the System library sends each client's workload through the services (Rollout picks each transaction's version, Balance its instance on an up host, Envelope types each call's outcome against its timeout). A simulation, computed in your browser."}</p>
            <div class="studio-panes">
                <div class="pane-explorer">{ explorer }</div>
                <div class="pane-grid">{ grid }</div>
                <div class="pane-inspector">{ inspector }</div>
            </div>
            { console }
        </div>
    }
}
