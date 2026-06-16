//! AC7: `status` on an anchored root reports `anchored: true`, the hold path,
//! and a size; on an un-anchored root reports `anchored: false`. Exits 0 in both.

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
fn test_status_anchored_and_unanchored() {
    // --- unanchored case ---
    let tmp = tempfile::TempDir::new().expect("tempdir");
    let root = tmp.path();

    let out_unanchored = Command::new(bin())
        .args(["--root", root.to_str().expect("root utf8"), "status"])
        .output()
        .expect("run status (unanchored)");

    assert!(
        out_unanchored.status.success(),
        "status (unanchored) non-zero exit: {}",
        String::from_utf8_lossy(&out_unanchored.stderr)
    );
    let stdout_unanchored = String::from_utf8_lossy(&out_unanchored.stdout);
    assert!(
        stdout_unanchored.contains("anchored: false"),
        "expected 'anchored: false': {stdout_unanchored}"
    );

    // --- anchored case ---
    let tmp2 = tempfile::TempDir::new().expect("tempdir2");
    let root2 = tmp2.path();
    let hold = root2.join("hold").join("target");
    let config_dir = root2.join(".cargo");
    std::fs::create_dir_all(&config_dir).expect("create .cargo dir");
    std::fs::create_dir_all(&hold).expect("create hold dir");

    let hold_str = hold.to_str().expect("hold utf8");
    let config_content = format!("[build]\ntarget-dir = \"{hold_str}\"\n");
    std::fs::write(config_dir.join("config.toml"), &config_content).expect("write config");

    let out_anchored = Command::new(bin())
        .args(["--root", root2.to_str().expect("root utf8"), "status"])
        .output()
        .expect("run status (anchored)");

    assert!(
        out_anchored.status.success(),
        "status (anchored) non-zero exit: {}",
        String::from_utf8_lossy(&out_anchored.stderr)
    );
    let stdout_anchored = String::from_utf8_lossy(&out_anchored.stdout);
    assert!(
        stdout_anchored.contains("anchored: true"),
        "expected 'anchored: true': {stdout_anchored}"
    );
    assert!(
        stdout_anchored.contains(hold_str),
        "expected hold path in status: {stdout_anchored}"
    );
    assert!(
        stdout_anchored.contains("hold-size:"),
        "expected hold-size in status: {stdout_anchored}"
    );
}
