use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=WORKFLOW_GIT_SHA");
    let sha = std::env::var("WORKFLOW_GIT_SHA")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            Command::new("git")
                .args(["rev-parse", "--short=12", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "dev-local".to_string());
    println!("cargo:rustc-env=WORKFLOW_BUILD_COMMIT={sha}");
}
