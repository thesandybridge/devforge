use crate::config::{CustomCommand, DevConfig, Hook};
use crate::env::{fatal, log};
use std::path::Path;
use std::process::{self, Command};

/// Execute pre-launch hooks.
pub fn run_hooks(root: &Path, hooks: &[Hook]) {
    for hook in hooks {
        if let Some(condition) = &hook.condition {
            if let Some(missing) = &condition.missing {
                if root.join(missing).exists() {
                    continue;
                }
            }
        }

        let dir = match &hook.cwd {
            Some(cwd) => root.join(cwd),
            None => root.to_path_buf(),
        };

        log(&format!("Running hook: {}", hook.cmd));
        run_shell(&dir, &hook.cmd);
    }
}

/// Launch mprocs with the given config file. Returns the exit status.
pub fn launch_mprocs(root: &Path, config: &DevConfig) -> process::ExitStatus {
    log("Launching mprocs...");
    let config_path = root.join(&config.mprocs_config);
    match Command::new("mprocs")
        .arg("--config")
        .arg(&config_path)
        .current_dir(root)
        .status()
    {
        Ok(status) => status,
        Err(e) => fatal(&format!("Failed to run mprocs: {e}")),
    }
}

/// Run a custom command.
pub fn run_custom(root: &Path, command: &CustomCommand) {
    if command.cmd.is_empty() {
        fatal(&format!("Command '{}' has an empty cmd", command.name));
    }
    log(&format!("Running: {}", command.name));
    let status = Command::new(&command.cmd[0])
        .args(&command.cmd[1..])
        .current_dir(root)
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => process::exit(s.code().unwrap_or(1)),
        Err(e) => fatal(&format!("Failed to run {}: {e}", command.name)),
    }
}

fn run_shell(dir: &Path, cmd: &str) {
    let status = Command::new("sh")
        .args(["-c", cmd])
        .current_dir(dir)
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => fatal(&format!("Hook `{cmd}` exited with {s}")),
        Err(e) => fatal(&format!("Failed to run hook `{cmd}`: {e}")),
    }
}
