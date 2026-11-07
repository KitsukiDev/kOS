//! Build tool for kOS, invoked with `cargo xtask <command>`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::{env, fs};

/// Target triple of the kernel.
const KERNEL_TARGET: &str = "x86_64-unknown-none";

fn main() -> ExitCode {
    let result = match env::args().nth(1).as_deref() {
        Some("build") => build_kernel(),
        Some("iso") => build_iso().map(|_| ()),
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

/// Runs a command and fails if it does not exit successfully.
fn run(command: &mut Command) -> Result<(), String> {
    let status = command
        .status()
        .map_err(|error| format!("cannot run {command:?}: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} failed with {status}").to_string())
    }
}

/// Copies a file, naming both paths in the error message.
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to).map(|_| ()).map_err(|error| {
        format!(
            "cannot copy {} to {}: {error}",
            from.display(),
            to.display()
        )
    })
}

/// Builds the kernel for its bare-metal target.
fn build_kernel() -> Result<(), String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    run(Command::new(cargo)
        .args(["build", "--package", "kernel", "--target", KERNEL_TARGET])
        .current_dir(workspace_root()))
}

/// Builds the kernel, then a hybrid BIOS/UEFI ISO image booting it with Limine.
fn build_iso() -> Result<PathBuf, String> {
    build_kernel()?;

    let root = workspace_root();
    let build = root.join("build");
    let limine = build.join("limine");
    let limine_files = limine.join("share/limine");
    let iso_root = build.join("iso_root");
    let iso = build.join("kos.iso");

    // Start from an empty tree so that no stale file ends up in the image.
    if iso_root.exists() {
        fs::remove_dir_all(&iso_root)
            .map_err(|error| format!("cannot remove {}: {error}", iso_root.display()))?;
    }
    for dir in ["boot/limine", "EFI/BOOT"] {
        fs::create_dir_all(iso_root.join(dir))
            .map_err(|error| format!("cannot create {dir}: {error}"))?;
    }

    let kernel = root.join("target").join(KERNEL_TARGET).join("debug/kernel");
    copy(&kernel, &iso_root.join("boot/kernel"))?;
    copy(
        &root.join("boot/limine.conf"),
        &iso_root.join("boot/limine/limine.conf"),
    )?;
    for file in [
        "limine-bios.sys",
        "limine-bios-cd.bin",
        "limine-uefi-cd.bin",
    ] {
        copy(
            &limine_files.join("BOOTX64.EFI"),
            &iso_root.join("boot/limine").join(file),
        )?;
    }
    copy(
        &limine_files.join("BOOTX64.EFI"),
        &iso_root.join("EFI/BOOT/BOOTX64.EFI"),
    )?;

    run(Command::new("xorriso")
        .args(["-as", "mkisofs", "-R", "-r", "-J"])
        .args(["-b", "boot/limine/limine-bios-cd.bin"])
        .args(["-no-emul-boot", "-boot-load-size", "4", "-boot-info-table"])
        .args(["-hfsplus", "-apm-block-size", "2048"])
        .args(["--efi-boot", "boot/limine/limine-uefi-cd.bin"])
        .args([
            "-efi-boot-part",
            "--efi-boot-image",
            "--protective-msdos-label",
        ])
        .arg(&iso_root)
        .arg("-o")
        .arg(&iso))?;

    run(Command::new(limine.join("bin/limine"))
        .arg("bios-install")
        .arg(&iso))?;

    Ok(iso)
}
