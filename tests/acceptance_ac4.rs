//! AC4: `apply` against a root with a *different* `build.target-dir` exits
//! non-zero with a conflict message and leaves the file unchanged; `--force`
//! overwrites and exits 0.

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
fn test_apply_conflict_and_force() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let config_dir = root.join(".cargo");
    let config = config_dir.join("config.toml");
    std::fs::create_dir_all(&config_dir).expect("create .cargo dir");

    let old_hold = root.join("old-hold");
    let new_hold = root.join("new-hold").join("target");

    // Write config with OLD hold.
    let initial = format!(
        "[build]\ntarget-dir = \"{}\"\n",
        old_hold.to_str().expect("old hold utf8")
    );
    std::fs::write(&config, &initial).expect("write initial config");

    // Apply with NEW hold — should conflict.
    let out_conflict = Command::new(bin())
        .args([
            "--root",
            root.to_str().expect("root utf8"),
            "apply",
            "--hold",
            new_hold.to_str().expect("new hold utf8"),
        ])
        .output()
        .expect("run apply (conflict)");

    assert!(
        !out_conflict.status.success(),
        "expected non-zero exit on conflict, got 0"
    );
    let stderr = String::from_utf8_lossy(&out_conflict.stderr);
    assert!(
        stderr.contains("conflict"),
        "expected 'conflict' in stderr: {stderr}"
    );

    // Config must be unchanged.
    let after_conflict = std::fs::read_to_string(&config).expect("read config");
    assert_eq!(initial, after_conflict, "config changed despite conflict");

    // Apply with --force — should succeed.
    let out_force = Command::new(bin())
        .args([
            "--root",
            root.to_str().expect("root utf8"),
            "apply",
            "--force",
            "--hold",
            new_hold.to_str().expect("new hold utf8"),
        ])
        .output()
        .expect("run apply --force");

    assert!(
        out_force.status.success(),
        "apply --force failed: {}",
        String::from_utf8_lossy(&out_force.stderr)
    );

    let after_force = std::fs::read_to_string(&config).expect("read config after force");
    let new_hold_str = new_hold.to_str().expect("new hold utf8");
    assert!(
        after_force.contains(new_hold_str),
        "config after --force does not contain new hold: {after_force}"
    );
}
