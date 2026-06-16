//! Read, merge, and write `.cargo/config.toml` for hold-anchor.
#![allow(clippy::print_stdout)]

use anyhow::{bail, Context, Result};
use std::path::Path;
use toml_edit::{DocumentMut, Item, Table, Value};

/// Outcome of an `apply` call.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ApplyOutcome {
    /// The config already had the correct target-dir.
    AlreadyAnchored,
    /// The config was written (created or updated).
    Written,
}

/// Apply `build.target-dir = <hold_dir>` to `config_path`.
///
/// - If `config_path` doesn't exist: create it with the key.
/// - If it exists and already has the correct key: return `AlreadyAnchored`.
/// - If it exists with a *different* target-dir: return an error unless `force`.
/// - If it exists with no target-dir: merge the key, preserving other keys.
///
/// Writes atomically (tmp file + rename). Creates `<root>/.cargo/` and
/// `hold_dir` as needed.
///
/// # Errors
/// Returns an error on I/O failure or on conflicting target-dir without `--force`.
pub(crate) fn apply(
    _root: &Path,
    config_path: &Path,
    hold_dir: &Path,
    force: bool,
) -> Result<ApplyOutcome> {
    // Ensure hold directory exists.
    std::fs::create_dir_all(hold_dir)
        .with_context(|| format!("create hold dir {}", hold_dir.display()))?;

    // Ensure .cargo/ directory exists.
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create .cargo dir {}", parent.display()))?;
    }

    let hold_str = hold_dir
        .to_str()
        .context("hold dir path is not valid UTF-8")?;

    if !config_path.exists() {
        let doc = make_doc_with_target_dir(hold_str);
        write_atomic(config_path, &doc.to_string())?;
        println!("anchored: {hold_str}");
        return Ok(ApplyOutcome::Written);
    }

    // Parse existing config.
    let existing = std::fs::read_to_string(config_path)
        .with_context(|| format!("read {}", config_path.display()))?;
    let mut doc: DocumentMut = existing
        .parse()
        .with_context(|| format!("parse TOML in {}", config_path.display()))?;

    // Check for existing target-dir.
    if let Some(current) = get_target_dir(&doc) {
        if current == hold_str {
            println!("already-anchored: {hold_str}");
            return Ok(ApplyOutcome::AlreadyAnchored);
        }
        if !force {
            bail!(
                "conflict: build.target-dir is already set to `{current}` in {}. \
                Use --force to overwrite.",
                config_path.display()
            );
        }
        // force: fall through to overwrite.
    }

    // Merge or set the key.
    set_target_dir(&mut doc, hold_str);
    write_atomic(config_path, &doc.to_string())?;
    println!("anchored: {hold_str}");
    Ok(ApplyOutcome::Written)
}

/// Remove `build.target-dir` from `config_path` (idempotent).
/// Preserves other keys. Does NOT delete the hold directory or its contents.
///
/// # Errors
/// Returns an error on I/O or TOML parse failure.
pub(crate) fn unset(config_path: &Path) -> Result<()> {
    if !config_path.exists() {
        println!("unset: config not found, nothing to do");
        return Ok(());
    }

    let existing = std::fs::read_to_string(config_path)
        .with_context(|| format!("read {}", config_path.display()))?;
    let mut doc: DocumentMut = existing
        .parse()
        .with_context(|| format!("parse TOML in {}", config_path.display()))?;

    if get_target_dir(&doc).is_none() {
        println!("unset: target-dir not set, nothing to do");
        return Ok(());
    }

    remove_target_dir(&mut doc);

    // If [build] table is now empty, remove it to keep the file clean.
    let build_empty = doc
        .get("build")
        .and_then(|b| b.as_table())
        .is_some_and(toml_edit::Table::is_empty);
    if build_empty {
        doc.remove("build");
    }

    write_atomic(config_path, &doc.to_string())?;
    println!("unset: target-dir removed");
    Ok(())
}

/// Read `build.target-dir` from a parsed document.
fn get_target_dir(doc: &DocumentMut) -> Option<String> {
    doc.get("build")?
        .as_table()?
        .get("target-dir")?
        .as_str()
        .map(str::to_owned)
}

/// Set `[build] target-dir = val` in a document, creating the table if needed.
fn set_target_dir(doc: &mut DocumentMut, val: &str) {
    if doc.get("build").is_none() {
        doc.insert("build", Item::Table(Table::new()));
    }
    if let Some(t) = doc.get_mut("build").and_then(|b| b.as_table_mut()) {
        t.insert("target-dir", toml_edit::value(Value::from(val)));
    }
}

/// Remove `build.target-dir` from a document.
fn remove_target_dir(doc: &mut DocumentMut) {
    if let Some(build) = doc.get_mut("build").and_then(|b| b.as_table_mut()) {
        build.remove("target-dir");
    }
}

/// Build a fresh [`DocumentMut`] with only `[build] target-dir`.
fn make_doc_with_target_dir(val: &str) -> DocumentMut {
    let mut doc = DocumentMut::new();
    let mut build = Table::new();
    build.insert("target-dir", toml_edit::value(Value::from(val)));
    doc.insert("build", Item::Table(build));
    doc
}

/// Write `content` to `path` atomically via a sibling tmp file + rename.
fn write_atomic(path: &Path, content: &str) -> Result<()> {
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, content)
        .with_context(|| format!("write tmp {}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .with_context(|| format!("rename {} -> {}", tmp.display(), path.display()))?;
    Ok(())
}
