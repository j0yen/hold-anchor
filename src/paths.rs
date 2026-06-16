//! Path resolution for hold-anchor.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Resolve the anchor root. If `explicit` is given, use it; otherwise default
/// to `~/wintermute`.
///
/// # Errors
/// Returns an error if the home directory cannot be determined.
pub fn resolve_root(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    let home = std::env::var("HOME")
        .context("HOME environment variable is not set")?;
    Ok(PathBuf::from(home).join("wintermute"))
}

/// Return the path to `<root>/.cargo/config.toml`.
#[must_use]
pub fn config_path(root: &Path) -> PathBuf {
    root.join(".cargo").join("config.toml")
}

/// Return the hold directory. If `explicit` is given, use it; otherwise
/// default to `<root>/.hold/target`.
#[must_use]
pub fn hold_dir(root: &Path, explicit: Option<&Path>) -> PathBuf {
    if let Some(p) = explicit {
        p.to_path_buf()
    } else {
        root.join(".hold").join("target")
    }
}
