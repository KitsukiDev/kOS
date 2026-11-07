//! Build tool for kOS, invoked with `cargo xtask <command>`.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let result = match env::args().nth(1).as_deref() {
        Some("build") => build_kernel(),
        _ => Err("usage: cargo xtask <build>".to_string()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Returns the root of the workspace, one level above this crate.
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives inside the workspace")
        .to_path_buf()
}

/// Builds the kernel for its bare-metal target.
fn build_kernel() -> Result<(), String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args([
            "build",
            "--package", "kernel",
            "--target", "x86_64-unknown-none"
        ])
        .current_dir(workspace_root())
        .status()
        .map_err(|error| format!("cannot run cargo: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err("kernel build failed".to_string())
    }
}
