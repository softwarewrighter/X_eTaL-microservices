//! The live demo of X_eTaL-microservices: the libraries embedded at
//! build time (build.rs), served to xetal-play from a store in memory,
//! so a program's `u_se<` finds them in the browser; the progressive
//! deployment simulator's program (simulator.xtl); and the
//! cross-reference of every export. Made from X_eTaL-FBP's site.

pub mod poc;
pub mod render;
pub mod simulator;
pub mod store;
pub mod studio;

/// A library as the site shows it.
pub struct Library {
    pub name: &'static str,
    pub summary: &'static str,
    pub alias: &'static str,
    pub source: &'static str,
    /// Its macro library (`Name.xtlm`), empty when it has none.
    pub macros: &'static str,
    /// Its reference page, rendered to HTML.
    pub docs: &'static str,
    /// `xetal type` of it, as its tests pin.
    pub types: &'static str,
    pub demos: &'static [Demo],
}

/// A demo program and its recorded output (tests/demo-NAME.out).
pub struct Demo {
    pub name: &'static str,
    pub source: &'static str,
    pub expected: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// The libraries in the order they build on each other, as the README
/// lists them (a test requires every library to be here once).
pub const ORDER: &[&str] = &["Topology", "Balance", "Rollout", "Envelope", "Health", "System"];

/// The library named `name`.
pub fn library(name: &str) -> Option<&'static Library> {
    LIBRARIES.iter().find(|l| l.name == name)
}

/// The libraries in ORDER, then any not named there.
pub fn ordered() -> Vec<&'static Library> {
    let mut v: Vec<&'static Library> = ORDER.iter().filter_map(|n| library(n)).collect();
    v.extend(LIBRARIES.iter().filter(|l| !ORDER.contains(&l.name)));
    v
}

/// The exported names of a library (`l:` definitions), in source order.
pub fn exports(lib: &Library) -> Vec<&'static str> {
    lib.source
        .lines()
        .filter_map(|l| l.strip_prefix("l:"))
        .filter_map(|l| l.split([' ', ':']).next())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Where a program is: a library's source, one of its demos, the
/// simulator or the proof of concept.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Source(&'static str),
    Demo(&'static str, &'static str),
    Simulator,
    Poc,
    Studio,
}

/// Whether `text` uses `name` under some alias (`lb:s_mooth`), outside
/// comments; or, in its own library, as `l:name` beyond its definition.
fn uses(text: &str, name: &str, own: bool) -> usize {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .filter(|code| !code.trim_start().starts_with(&format!("l:{name} :=")) || !own)
        .map(|code| {
            let mut n = 0;
            let mut rest = code;
            while let Some(i) = rest.find(name) {
                let before = &rest[..i];
                let after = &rest[i + name.len()..];
                let bounded = after.chars().next().is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '?' || c == '!'));
                // `l:name` and `h:name` (bare, not the end of an alias such as `hl:`) are this file's own names.
                let local = |p: &str| before.strip_suffix(p).is_some_and(|b| !b.ends_with(|c: char| c.is_alphanumeric() || c == '_'));
                let qualified = before.ends_with(':') && (own || !local("l:") && !local("h:"));
                if bounded && qualified {
                    n += 1;
                }
                rest = &rest[i + name.len()..];
            }
            n
        })
        .sum()
}

/// Every place an export of `lib` is used: other libraries' sources,
/// its own source (other exports built on it), every demo, and the
/// simulator.
pub fn used_by(lib: &Library, name: &str) -> Vec<Place> {
    let mut v = Vec::new();
    for other in ordered() {
        if uses(other.source, name, other.name == lib.name) > 0 {
            v.push(Place::Source(other.name));
        }
        for d in other.demos {
            if uses(d.source, name, false) > 0 {
                v.push(Place::Demo(other.name, d.name));
            }
        }
    }
    if uses(simulator::PROGRAM, name, false) > 0 {
        v.push(Place::Simulator);
    }
    if uses(poc::PROGRAM, name, false) > 0 {
        v.push(Place::Poc);
    }
    if uses(&studio::System::example().run_program(10, 1), name, false) > 0 {
        v.push(Place::Studio);
    }
    v
}

/// The library functions a program calls, as (library, export) pairs,
/// in the order the libraries build on each other.
pub fn calls(src: &str) -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    for lib in ordered() {
        for name in exports(lib) {
            if uses(src, name, false) > 0 && src.contains(&format!("{}{name}", lib.alias)) {
                v.push((lib.name, name));
            }
        }
    }
    v
}
