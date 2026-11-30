//! Build provenance for the footer (as the X_eTaL live demo shows it):
//! the build host, this repository's short commit, the build time, and
//! the X_eTaL commit it is built with (XETAL_COMMIT).

use std::process::Command;

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn main() {
    let xetal: String = std::fs::read_to_string("../../XETAL_COMMIT").unwrap_or_default().trim().chars().take(7).collect();
    println!("cargo:rustc-env=BUILD_SHA={}", run("git", &["rev-parse", "--short", "HEAD"]));
    println!("cargo:rustc-env=BUILD_HOST={}", run("hostname", &["-s"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={}", run("date", &["-u", "+%Y%m%dT%H%M%S"]));
    println!("cargo:rustc-env=XETAL_SHA={}", if xetal.is_empty() { "unknown".into() } else { xetal });
    println!("cargo:rerun-if-changed=../../XETAL_COMMIT");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    // HEAD names the branch, so it does not change on a commit; the
    // reflog does, so the footer always shows the commit built.
    println!("cargo:rerun-if-changed=../../.git/logs/HEAD");
}
