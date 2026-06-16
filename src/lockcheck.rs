//! Concurrency lock-contention caveat for shared target-dir.
#![allow(clippy::print_stdout)]

use anyhow::{Context, Result};
use std::path::Path;

/// Print the lock-contention caveat.
///
/// If `survey_path` is given, read concurrency estimate from
/// `hold-survey.json` and include it in the warning. Otherwise print the
/// static caveat.
///
/// # Errors
/// Returns an error if the survey file cannot be read or parsed.
pub(crate) fn print_caveat(survey_path: &Path) -> Result<()> {
    let content = std::fs::read_to_string(survey_path)
        .with_context(|| format!("read survey file {}", survey_path.display()))?;
    let survey: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("parse JSON in {}", survey_path.display()))?;

    let concurrency = survey
        .get("concurrency")
        .and_then(serde_json::Value::as_u64);

    match concurrency {
        Some(c) if c > 1 => {
            println!(
                "warning: shared target-dir serializes concurrent cargo builds on the same package. \
                Survey reports {c} concurrent builds; this may add contention on build.lock. \
                Consider staggering builds or using sccache as a non-locking cache layer."
            );
        }
        Some(_) => {
            println!(
                "info: survey reports concurrency <= 1; shared target-dir lock contention \
                is not a concern for this fleet."
            );
        }
        None => {
            println!(
                "warning: shared target-dir serializes concurrent cargo builds on the same package. \
                A shared target holds build.lock; parallel invocations on the same package will queue. \
                Pass --survey <hold-survey.json> for a fleet-specific concurrency estimate."
            );
        }
    }

    Ok(())
}
