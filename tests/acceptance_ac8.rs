//! AC8: `unset` removes only the `target-dir` key (other keys preserved), is
//! idempotent, and does not delete the hold directory or its contents.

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
fn test_unset_removes_key_only() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let config_dir = root.join(".cargo");
    let config = config_dir.join("config.toml");
    std::fs::create_dir_all(&config_dir).expect("create .cargo dir");

    let hold = root.join("hold").join("target");
    std::fs::create_dir_all(&hold).expect("create hold dir");

    // Write a config with target-dir AND an unrelated [net] table.
    let hold_str = hold.to_str().expect("hold utf8");
    let initial = format!(
        "[build]\ntarget-dir = \"{hold_str}\"\n\n[net]\nretry = 2\n"
    );
    std::fs::write(&config, &initial).expect("write initial config");

    // Also put a file in the hold dir.
    std::fs::write(hold.join("marker.txt"), "keep me").expect("write marker");

    // First unset.
    let out1 = Command::new(bin())
        .args(["--root", root.to_str().expect("root utf8"), "unset"])
        .output()
        .expect("run unset");
    assert!(
        out1.status.success(),
        "unset failed: {}",
        String::from_utf8_lossy(&out1.stderr)
    );

    let after1 = std::fs::read_to_string(&config).expect("read config after unset");
    assert!(
        !after1.contains("target-dir"),
        "target-dir still present after unset: {after1}"
    );
    assert!(
        after1.contains("[net]"),
        "[net] table removed after unset: {after1}"
    );
    assert!(
        after1.contains("retry"),
        "retry key removed after unset: {after1}"
    );

    // Hold dir and its contents must still exist.
    assert!(hold.exists(), "hold dir was deleted by unset");
    assert!(
        hold.join("marker.txt").exists(),
        "hold dir contents were deleted by unset"
    );

    // Second unset — idempotent.
    let out2 = Command::new(bin())
        .args(["--root", root.to_str().expect("root utf8"), "unset"])
        .output()
        .expect("run second unset");
    assert!(
        out2.status.success(),
        "second unset failed: {}",
        String::from_utf8_lossy(&out2.stderr)
    );

    let after2 = std::fs::read_to_string(&config).expect("read config after second unset");
    assert_eq!(after1, after2, "config changed on second unset (not idempotent)");
}
