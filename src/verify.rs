//! Verify that cargo actually picks up the anchored target-dir.
#![allow(clippy::print_stdout)]

use anyhow::{bail, Context, Result};
use std::path::Path;

/// Run `cargo metadata` from inside a temporary crate under `root` and confirm
/// the resolved `target_directory` matches `hold_dir`.
///
/// This uses `cargo metadata --no-deps --format-version 1` which is stable and
/// emits a JSON object with a `target_directory` field reflecting the effective
/// target dir (honouring `CARGO_TARGET_DIR` and `.cargo/config.toml`).
///
/// # Errors
/// Returns an error if cargo is not on PATH, the invocation fails, or the
/// reported value does not match `hold_dir`.
pub(crate) fn verify(root: &Path, hold_dir: &Path) -> Result<()> {
    let hold_str = hold_dir
        .to_str()
        .context("hold dir path is not valid UTF-8")?;

    // Create a minimal temp crate under root so cargo can walk up to root/.cargo/
    let tmp = tempfile::TempDir::with_prefix_in("hold-anchor-verify-", root)
        .context("create temp dir under root for verification")?;
    let tmp_path = tmp.path();

    // Write a minimal Cargo.toml so cargo recognizes the directory as a package.
    let cargo_toml =
        "[package]\nname = \"_hold_verify\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";
    std::fs::write(tmp_path.join("Cargo.toml"), cargo_toml)
        .context("write temp Cargo.toml")?;
    std::fs::create_dir_all(tmp_path.join("src")).context("create temp src dir")?;
    std::fs::write(tmp_path.join("src").join("lib.rs"), "")
        .context("write temp lib.rs")?;

    let output = std::process::Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(tmp_path)
        .output()
        .context("run `cargo metadata`")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "verify failed: `cargo metadata` exited {}: {}",
            output.status,
            stderr.trim()
        );
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(stdout.trim()).context("parse cargo metadata JSON")?;

    let observed = json
        .get("target_directory")
        .and_then(serde_json::Value::as_str)
        .context("cargo metadata JSON missing target_directory")?;

    if observed == hold_str {
        println!("verify: ok — effective target-dir = {observed}");
        Ok(())
    } else {
        bail!(
            "verify failed: expected target-dir = `{hold_str}` \
            but cargo reported `{observed}`"
        );
    }
}
