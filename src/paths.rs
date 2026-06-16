//! Path resolution for hold-anchor.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// Resolve the anchor root. If `explicit` is given, use it; otherwise default
/// to `~/wintermute`.
///
/// # Errors
/// Returns an error if the home directory cannot be determined.
pub(crate) fn resolve_root(explicit: Option<&Path>) -> Result<PathBuf> {
    explicit.map_or_else(
        || {
            let home = std::env::var("HOME")
                .context("HOME environment variable is not set")?;
            Ok(PathBuf::from(home).join("wintermute"))
        },
        |p| Ok(p.to_path_buf()),
    )
}

/// Return the path to `<root>/.cargo/config.toml`.
#[must_use]
pub(crate) fn config_path(root: &Path) -> PathBuf {
    root.join(".cargo").join("config.toml")
}

/// Return the hold directory. If `explicit` is given, use it; otherwise
/// default to `<root>/.hold/target`.
#[must_use]
pub(crate) fn hold_dir(root: &Path, explicit: Option<&Path>) -> PathBuf {
    explicit.map_or_else(|| root.join(".hold").join("target"), Path::to_path_buf)
}
