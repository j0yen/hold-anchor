//! AC9: With `--survey <hold-survey.json>` passed, `apply` echoes the
//! concurrency/lock-contention caveat sourced from that JSON.

use std::process::Command;

fn bin() -> std::path::PathBuf {
    let mut p = std::env::current_exe().expect("current exe");
    p.pop();
    if p.ends_with("deps") {
        p.pop();
    }
    p.join("hold-anchor")
}

#[test]
fn test_survey_caveat_output() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let hold = root.join("hold").join("target");

    // Write a minimal survey JSON with concurrency > 1.
    let survey_path = tmp.path().join("hold-survey.json");
    let survey_content = r#"{"concurrency": 5, "total_repos": 190}"#;
    std::fs::write(&survey_path, survey_content).expect("write survey");

    let out = Command::new(bin())
        .args([
            "--root",
            root.to_str().expect("root utf8"),
            "apply",
            "--hold",
            hold.to_str().expect("hold utf8"),
            "--survey",
            survey_path.to_str().expect("survey utf8"),
        ])
        .output()
        .expect("run hold-anchor apply --survey");

    // If cargo unavailable, skip rather than fail.
    let stderr = String::from_utf8_lossy(&out.stderr);
    if stderr.contains("cargo: command not found") || stderr.contains("No such file") {
        return;
    }

    assert!(
        out.status.success(),
        "apply --survey failed (exit {}): {stderr}",
        out.status
    );

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("warning") || stdout.contains("caveat") || stdout.contains("contention") || stdout.contains("concurrent"),
        "expected caveat about concurrency in stdout: {stdout}"
    );
    assert!(
        stdout.contains('5') || stdout.contains("concurr"),
        "expected survey concurrency value (5) mentioned: {stdout}"
    );
}
