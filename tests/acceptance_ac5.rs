//! AC5: `apply` preserves unrelated pre-existing keys in `config.toml` (e.g.
//! `[net]` or `[registries]` table).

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
fn test_apply_preserves_other_keys() {
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();
    let config_dir = root.join(".cargo");
    let config = config_dir.join("config.toml");
    std::fs::create_dir_all(&config_dir).expect("create .cargo dir");

    // Write config with some existing non-build keys.
    let initial = "[net]\nretry = 3\ngit-fetch-with-cli = true\n\n[registries]\ncrates-io = { protocol = \"sparse\" }\n";
    std::fs::write(&config, initial).expect("write initial config");

    let hold = root.join("hold").join("target");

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

    assert!(
        out.status.success(),
        "apply failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let after = std::fs::read_to_string(&config).expect("read config after apply");

    // Non-build keys must still be present.
    assert!(after.contains("[net]"), "missing [net] table: {after}");
    assert!(after.contains("retry"), "missing retry key: {after}");
    assert!(after.contains("git-fetch-with-cli"), "missing git-fetch-with-cli: {after}");
    assert!(after.contains("[registries]"), "missing [registries] table: {after}");
    assert!(after.contains("crates-io"), "missing crates-io key: {after}");

    // target-dir must be present.
    assert!(after.contains("target-dir"), "missing target-dir: {after}");
    let hold_str = hold.to_str().expect("hold utf8");
    assert!(after.contains(hold_str), "missing hold path: {after}");
}
