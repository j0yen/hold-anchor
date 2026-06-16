//! AC3: Running `apply` a second time reports `already-anchored` and leaves
//! the config file byte-identical (idempotent).

use std::process::Command;

fn bin() -> std::path::PathBuf {
    let mut p = std::env::current_exe().expect("current exe");
    p.pop();
    if p.ends_with("deps") {
        p.pop();
    }
    p.join("hold-anchor")
}

fn apply(root: &std::path::Path, hold: &std::path::Path) -> std::process::Output {
    Command::new(bin())
        .args([
            "--root",
            root.to_str().expect("root utf8"),
            "apply",
            "--hold",
            hold.to_str().expect("hold utf8"),
        ])
        .output()
        .expect("run hold-anchor apply")
}

#[test]
fn test_apply_idempotent() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let hold = root.join("hold").join("target");
    let config = root.join(".cargo").join("config.toml");

    // First apply.
    let out1 = apply(root, &hold);
    assert!(out1.status.success(), "first apply failed: {}", String::from_utf8_lossy(&out1.stderr));

    let contents_after_first = std::fs::read_to_string(&config).expect("read config after first");

    // Second apply.
    let out2 = apply(root, &hold);
    assert!(out2.status.success(), "second apply failed: {}", String::from_utf8_lossy(&out2.stderr));

    let stdout2 = String::from_utf8_lossy(&out2.stdout);
    assert!(
        stdout2.contains("already-anchored"),
        "second apply should report already-anchored, got: {stdout2}"
    );

    let contents_after_second = std::fs::read_to_string(&config).expect("read config after second");
    assert_eq!(
        contents_after_first, contents_after_second,
        "config.toml changed after idempotent apply"
    );
}
