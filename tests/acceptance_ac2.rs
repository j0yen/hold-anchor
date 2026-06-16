//! AC2: `apply` against a fixture root with no `.cargo/config.toml` creates
//! `<root>/.cargo/config.toml` containing `[build] target-dir = "<hold>"` and
//! creates the hold dir; exits 0.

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
fn test_apply_creates_config() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let hold = root.join("hold").join("target");
    let config = root.join(".cargo").join("config.toml");

    assert!(!config.exists(), "precondition: config should not exist");
    assert!(!hold.exists(), "precondition: hold dir should not exist");

    let out = Command::new(bin())
        .args([
            "--root",
            root.to_str().expect("root utf8"),
            "apply",
            "--hold",
            hold.to_str().expect("hold utf8"),
        ])
        .output()
        .expect("run hold-anchor apply");

    assert!(out.status.success(), "exit {}: {}", out.status, String::from_utf8_lossy(&out.stderr));

    assert!(config.exists(), "config.toml was not created");
    assert!(hold.exists(), "hold dir was not created");

    let contents = std::fs::read_to_string(&config).expect("read config");
    assert!(
        contents.contains("[build]"),
        "config missing [build]: {contents}"
    );
    let hold_str = hold.to_str().expect("hold utf8");
    assert!(
        contents.contains(hold_str),
        "config missing hold path `{hold_str}`: {contents}"
    );
    assert!(
        contents.contains("target-dir"),
        "config missing target-dir key: {contents}"
    );
}
