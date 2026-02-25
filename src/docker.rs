use crate::config::{DockerConfig, HealthCheck};
use crate::env::{fatal, log};
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

/// Run `docker compose up -d` in the given directory.
pub fn compose_up(root: &Path, config: &DockerConfig) {
    log("Starting Docker services...");
    let status = Command::new("docker")
        .args(["compose", "-f", &config.compose_file, "up", "-d"])
        .current_dir(root)
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => fatal(&format!("docker compose up exited with {s}")),
        Err(e) => fatal(&format!("Failed to run docker compose: {e}")),
    }
}

/// Run `docker compose down` in the given directory. Best-effort (ignores errors).
pub fn compose_down(root: &Path, config: &DockerConfig) {
    log("Stopping Docker services...");
    let _ = Command::new("docker")
        .args(["compose", "-f", &config.compose_file, "down"])
        .current_dir(root)
        .status();
    log("Docker services stopped.");
}

/// Wait for all health checks to pass.
pub fn wait_for_health(root: &Path, checks: &[HealthCheck]) {
    for check in checks {
        log(&format!("Waiting for {}...", check.name));
        let ok = wait_for(check.timeout, || run_check(root, check));
        if !ok {
            fatal(&format!(
                "Timed out waiting for {} ({}s)",
                check.name, check.timeout
            ));
        }
        log(&format!("{} ready.", check.name));
    }
}

fn run_check(root: &Path, check: &HealthCheck) -> bool {
    if let Some(cmd) = &check.cmd {
        return run_cmd_check(root, cmd);
    }
    if let Some(url) = &check.url {
        return run_url_check(url);
    }
    true
}

fn run_cmd_check(root: &Path, cmd: &[String]) -> bool {
    if cmd.is_empty() {
        return true;
    }
    Command::new(&cmd[0])
        .args(&cmd[1..])
        .current_dir(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn run_url_check(url: &str) -> bool {
    ureq::get(url)
        .call()
        .map(|resp| resp.status().is_success())
        .unwrap_or(false)
}

fn wait_for(timeout_secs: u64, check: impl Fn() -> bool) -> bool {
    for _ in 0..timeout_secs {
        if check() {
            return true;
        }
        thread::sleep(Duration::from_secs(1));
    }
    false
}
