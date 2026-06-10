use anyhow::{Context, Result};
use std::process::Command;

pub fn run_linter(dir: &str) -> Result<()> {
    println!("🧹 Running `cargo fmt` on {dir}…");
    Command::new("cargo")
        .arg("fmt")
        .current_dir(dir)
        .status()
        .context("Failed to run cargo fmt")?;

    println!("🔍 Running `cargo clippy` on {dir}…");
    Command::new("cargo")
        .args(["clippy", "--", "-D", "warnings"])
        .current_dir(dir)
        .status()
        .context("Failed to run cargo clippy")?;

    println!("🔧 Linting & formatting complete.");
    Ok(())
}
