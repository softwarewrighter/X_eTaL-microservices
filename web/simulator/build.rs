//! Build provenance for the footer: this repository's short commit and
//! the X_eTaL commit the page is built with (XETAL_COMMIT).

use std::process::Command;

fn main() {
    let sha = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    let xetal: String = std::fs::read_to_string("../../XETAL_COMMIT").unwrap_or_default().trim().chars().take(7).collect();
    println!("cargo:rustc-env=BUILD_SHA={sha}");
    println!("cargo:rustc-env=XETAL_SHA={xetal}");
    println!("cargo:rerun-if-changed=../../XETAL_COMMIT");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
}
