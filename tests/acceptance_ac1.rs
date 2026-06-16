//! AC1: `hold-anchor --help` lists `apply`, `status`, `unset`; exits 0.

use std::process::Command;

/// Get the path to the compiled binary.
fn bin() -> std::path::PathBuf {
    let mut p = std::env::current_exe().expect("current exe");
    p.pop();
    if p.ends_with("deps") {
        p.pop();
    }
    p.join("hold-anchor")
}

#[test]
fn test_help_lists_subcommands() {
    let out = Command::new(bin())
        .arg("--help")
        .output()
        .expect("run hold-anchor --help");

    assert!(out.status.success(), "exit code: {}", out.status);

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("apply"),
        "help missing 'apply': {stdout}"
    );
    assert!(
        stdout.contains("status"),
        "help missing 'status': {stdout}"
    );
    assert!(
        stdout.contains("unset"),
        "help missing 'unset': {stdout}"
    );
}
