//! Embed every library of ../libs (its name, summary, recommended
//! alias, source, reference page rendered to HTML, demos and pinned
//! types), the simulator's program (simulator.xtl), and the sources
//! they may import -- X_eTaL-FBP's at XETAL_FBP_COMMIT
//! (../work/xetal-fbp) and X_eTaL-libraries' at XETAL_LIBRARIES_COMMIT
//! (../work/xetal-libraries) -- as a generated catalog
//! (OUT_DIR/catalog.rs); and the build's provenance for the footer.
//! Made from X_eTaL-FBP's site/build.rs.

#[path = "src/render.rs"]
mod render;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO: &str = "https://github.com/softwarewrighter/X_eTaL-microservices/blob/main";

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

/// The first seven characters of a pin file (XETAL_COMMIT, LIBRARIES_COMMIT).
fn pin(root: &Path, file: &str) -> String {
    println!("cargo:rerun-if-changed={}", root.join(file).display());
    let sha: String = fs::read_to_string(root.join(file)).unwrap_or_default().trim().chars().take(7).collect();
    if sha.is_empty() { "unknown".into() } else { sha }
}

fn sorted(dir: &Path, keep: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| keep(p)).collect()).unwrap_or_default();
    v.sort();
    v
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    println!("cargo:rustc-env=BUILD_SHA={}", run("git", &["rev-parse", "--short", "HEAD"]));
    println!("cargo:rustc-env=BUILD_HOST={}", run("hostname", &["-s"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={}", run("date", &["-u", "+%Y%m%dT%H%M%S"]));
    println!("cargo:rustc-env=XETAL_SHA={}", pin(&root, "XETAL_COMMIT"));
    println!("cargo:rerun-if-changed={}", root.join(".git/HEAD").display());
    // HEAD names the branch, so it does not change on a commit; the
    // reflog does, so the footer always shows the commit built.
    println!("cargo:rerun-if-changed={}", root.join(".git/logs/HEAD").display());

    let libs = root.join("libs");
    println!("cargo:rerun-if-changed={}", libs.display());
    let mut out = String::from("pub static LIBRARIES: &[Library] = &[\n");
    for dir in sorted(&libs, |p| p.join("src").is_dir()) {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        for sub in ["src", "docs", "demos", "tests"] {
            println!("cargo:rerun-if-changed={}", dir.join(sub).display());
        }
        let src = fs::read_to_string(dir.join("src").join(format!("{name}.xtl"))).unwrap_or_default();
        let macros = fs::read_to_string(dir.join("src").join(format!("{name}.xtlm"))).unwrap_or_default();
        let head = if src.is_empty() { &macros } else { &src };
        // The header's first lines, up to the import line.
        let summary = head
            .lines()
            .take_while(|l| !l.contains("u_se<"))
            .map(|l| l.trim_start_matches('#').trim())
            .collect::<Vec<_>>()
            .join(" ");
        let summary = summary.trim_start_matches(&format!("{name}: ")).to_string();
        let alias = head
            .find("\" u_se<")
            .and_then(|end| head[..end].rfind('"').map(|start| head[start + 1..end].to_string()))
            .unwrap_or_default();
        let docs = html(&name, &fs::read_to_string(dir.join("docs/README.md")).unwrap_or_default());
        let types = fs::read_to_string(dir.join("tests/types.out")).unwrap_or_default();
        let _ = write!(
            out,
            "  Library {{ name: {name:?}, summary: {summary:?}, alias: {alias:?}, source: {src:?}, macros: {macros:?}, docs: {docs:?}, types: {types:?}, demos: &["
        );
        for d in sorted(&dir.join("demos"), |p| p.extension().is_some_and(|x| x == "xtl")) {
            let stem = d.file_stem().unwrap().to_string_lossy().to_string();
            let text = fs::read_to_string(&d).unwrap();
            let expected = fs::read_to_string(dir.join(format!("tests/demo-{stem}.out"))).unwrap_or_default();
            let _ = write!(out, "Demo {{ name: {stem:?}, source: {text:?}, expected: {expected:?} }}, ");
        }
        out.push_str("] },\n");
    }
    out.push_str("];\n");

    // X_eTaL-libraries, then X_eTaL-FBP, for u_se<: every library's
    // source files by name (FBP's later, so it wins a clash, as on
    // XETAL_PATH where it comes first).
    out.push_str("pub static UPSTREAM: &[(&str, &str)] = &[\n");
    for sub in ["work/xetal-libraries/libs", "work/xetal-fbp/libs"] {
        let upstream = root.join(sub);
        println!("cargo:rerun-if-changed={}", upstream.display());
        for dir in sorted(&upstream, |p| p.join("src").is_dir()) {
            for f in sorted(&dir.join("src"), |p| p.extension().is_some_and(|x| x == "xtl" || x == "xtlm")) {
                let file = f.file_name().unwrap().to_string_lossy().to_string();
                let _ = writeln!(out, "  ({file:?}, {:?}),", fs::read_to_string(&f).unwrap());
            }
        }
    }
    out.push_str("];\n");
    let _ = writeln!(out, "pub static FBP_SHA: &str = {:?};", pin(&root, "XETAL_FBP_COMMIT"));
    let _ = writeln!(out, "pub static LIBRARIES_SHA: &str = {:?};", pin(&root, "XETAL_LIBRARIES_COMMIT"));
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("catalog.rs");
    fs::write(dest, out).unwrap();
}

/// A library's page as HTML, its X_eTaL in rendered form: session
/// examples (an expression indented six spaces, its result below) have
/// each expression rendered and results as printed; other blocks of
/// X_eTaL and inline X_eTaL code are rendered; shell blocks, paths,
/// commands and types stay as typed. Links to its demos go to the demo
/// in this site; other relative links go to the file in the repository.
fn html(name: &str, md: &str) -> String {
    use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
    let mut events = Vec::new();
    let mut block: Option<(String, String)> = None; // (language, text)
    for event in Parser::new_ext(md, Options::ENABLE_TABLES) {
        match (&mut block, event) {
            (None, Event::Start(Tag::CodeBlock(kind))) => {
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                block = Some((lang, String::new()));
            }
            (Some((_, text)), Event::Text(t)) => text.push_str(&t),
            (Some(_), Event::End(TagEnd::CodeBlock)) => {
                let (lang, text) = block.take().unwrap();
                events.push(Event::Html(CowStr::from(code_block(&lang, &text))));
            }
            (None, Event::Code(code)) if render::is_xetal(&code) => {
                events.push(Event::Html(CowStr::from(format!(
                    "<code class=\"xtl\">{}</code>",
                    render::decorated(&code)
                ))));
            }
            (None, Event::Start(Tag::Link { link_type, dest_url, title, id })) => {
                let url = dest_url.to_string();
                let url = if let Some(demo) = url.strip_prefix("../demos/").and_then(|d| d.strip_suffix(".xtl")) {
                    format!("#{name}/{demo}")
                } else if url.contains("://") || url.starts_with('#') {
                    url
                } else {
                    format!("{REPO}/libs/{name}/docs/{url}")
                };
                events.push(Event::Start(Tag::Link { link_type, dest_url: CowStr::from(url), title, id }));
            }
            (None, e) => events.push(e),
            (Some(_), _) => {}
        }
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events.into_iter());
    html
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A fenced block: shell stays as typed; a session has its expressions
/// rendered; any other block is X_eTaL, rendered.
fn code_block(lang: &str, text: &str) -> String {
    let body = if lang == "bash" || lang == "sh" {
        escape(text)
    } else if text.lines().any(|l| l.starts_with("      ")) {
        text.lines()
            .map(|l| match l.strip_prefix("      ") {
                Some(expr) => format!("      {}", render::decorated(expr)),
                None => format!("<span class=\"result\">{}</span>", escape(l)),
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        render::decorated(text)
    };
    let class = if lang == "bash" || lang == "sh" { "typed" } else { "xtl" };
    format!("<pre class=\"{class}\">{body}</pre>\n")
}
