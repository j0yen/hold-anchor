//! Read-only status report for hold-anchor.
#![allow(clippy::print_stdout)]

use anyhow::{Context, Result};
use std::path::Path;
use toml_edit::DocumentMut;

/// Print a read-only report: anchored/not, hold path, hold size.
///
/// # Errors
/// Returns an error on I/O or TOML parse failure.
pub(crate) fn print_status(root: &Path, config_path: &Path) -> Result<()> {
    if !config_path.exists() {
        println!("anchored: false");
        println!("config: {} (not found)", config_path.display());
        return Ok(());
    }

    let existing = std::fs::read_to_string(config_path)
        .with_context(|| format!("read {}", config_path.display()))?;
    let doc: DocumentMut = existing
        .parse()
        .with_context(|| format!("parse TOML in {}", config_path.display()))?;

    let target_dir = doc
        .get("build")
        .and_then(|b| b.as_table())
        .and_then(|t| t.get("target-dir"))
        .and_then(|v| v.as_str());

    match target_dir {
        None => {
            println!("anchored: false");
            println!("config: {}", config_path.display());
            println!("target-dir: (not set)");
        }
        Some(dir) => {
            println!("anchored: true");
            println!("config: {}", config_path.display());
            println!("target-dir: {dir}");

            let hold_path = std::path::Path::new(dir);
            let size = dir_size(hold_path);
            println!(
                "hold-size: {}",
                format_size(size.unwrap_or(0))
            );

            // Also show unrelated keys so the user knows what else is in the config.
            let other_tables: Vec<&str> = doc
                .as_table()
                .iter()
                .filter(|(k, _)| *k != "build")
                .map(|(k, _)| k)
                .collect();
            if !other_tables.is_empty() {
                println!("other-tables: {}", other_tables.join(", "));
            }

            // Sanity check root.
            println!("root: {}", root.display());
        }
    }

    Ok(())
}

/// Recursively sum the size of all files in `dir`.
fn dir_size(dir: &Path) -> Option<u64> {
    if !dir.exists() {
        return Some(0);
    }
    let mut total: u64 = 0;
    for entry in std::fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        let meta = entry.metadata().ok()?;
        if meta.is_file() {
            total = total.saturating_add(meta.len());
        } else if meta.is_dir() {
            total = total.saturating_add(dir_size(&entry.path()).unwrap_or(0));
        }
    }
    Some(total)
}

/// Format bytes into human-readable string using integer arithmetic only.
fn format_size(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;
    const KIB: u64 = 1024;
    if bytes >= GIB {
        let whole = bytes / GIB;
        let frac = (bytes % GIB) * 10 / GIB;
        format!("{whole}.{frac} GiB")
    } else if bytes >= MIB {
        let whole = bytes / MIB;
        let frac = (bytes % MIB) * 10 / MIB;
        format!("{whole}.{frac} MiB")
    } else if bytes >= KIB {
        let whole = bytes / KIB;
        let frac = (bytes % KIB) * 10 / KIB;
        format!("{whole}.{frac} KiB")
    } else {
        format!("{bytes} B")
    }
}
