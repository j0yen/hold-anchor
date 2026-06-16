//! Verify that cargo actually picks up the anchored target-dir.

use anyhow::{bail, Context, Result};
use std::path::Path;

/// Run `cargo config get build.target-dir` from inside a temporary crate
/// under `root` and confirm the resolved value matches `hold_dir`.
///
/// # Errors
/// Returns an error if cargo is not on PATH, the invocation fails, or the
/// reported value does not match `hold_dir`.
pub fn verify(root: &Path, hold_dir: &Path) -> Result<()> {
    let hold_str = hold_dir
        .to_str()
        .context("hold dir path is not valid UTF-8")?;

    // Create a minimal temp crate under root so cargo can walk up to root/.cargo/
    let tmp = tempfile::TempDir::with_prefix_in("hold-anchor-verify-", root)
        .context("create temp dir under root for verification")?;
    let tmp_path = tmp.path();

    // Write a minimal Cargo.toml so cargo recognizes the directory as a package.
    let cargo_toml = "[package]\nname = \"_hold_verify\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    std::fs::write(tmp_path.join("Cargo.toml"), cargo_toml)
        .context("write temp Cargo.toml")?;
    std::fs::create_dir_all(tmp_path.join("src"))
        .context("create temp src dir")?;
    std::fs::write(tmp_path.join("src").join("lib.rs"), "")
        .context("write temp lib.rs")?;

    let output = std::process::Command::new("cargo")
        .args(["config", "get", "build.target-dir", "--format", "json-value"])
        .current_dir(tmp_path)
        .output()
        .context("run `cargo config get build.target-dir`")?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.trim();

    // cargo config get --format json-value emits a JSON string (quoted).
    // Strip surrounding quotes.
    let observed = stdout.trim_matches('"');

    if observed == hold_str {
        println!("verify: ok — effective target-dir = {observed}");
        Ok(())
    } else if output.status.success() {
        bail!(
            "verify failed: expected target-dir = `{hold_str}` \
            but cargo reported `{observed}`"
        );
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "verify failed: `cargo config get` exited {}: {}",
            output.status,
            stderr.trim()
        );
    }
}
