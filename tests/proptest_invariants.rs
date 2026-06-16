//! Property-based invariant tests for hold-anchor config round-trips.
//!
//! These tests exercise the TOML parsing logic directly without going through
//! the binary (CLI integration tests live in acceptance_*.rs). We inline the
//! core document helpers here since the crate is a binary (no lib target).

use toml_edit::{DocumentMut, Item, Table, Value};

/// Apply `build.target-dir = val` to a fresh [`DocumentMut`].
fn make_doc(val: &str) -> DocumentMut {
    let mut doc = DocumentMut::new();
    let mut build = Table::new();
    build["target-dir"] = toml_edit::value(Value::from(val));
    doc["build"] = Item::Table(build);
    doc
}

/// Read `build.target-dir` from a [`DocumentMut`].
fn get_target_dir(doc: &DocumentMut) -> Option<String> {
    doc.get("build")?
        .as_table()?
        .get("target-dir")?
        .as_str()
        .map(str::to_owned)
}

proptest::proptest! {
    /// Any ASCII path: if we apply it to a fresh doc, then parse target-dir
    /// back, we always get the same string.
    #[test]
    fn roundtrip_target_dir(s in "[a-zA-Z0-9/_.-]{1,64}") {
        let doc = make_doc(&s);
        let parsed = get_target_dir(&doc).expect("should parse after apply");
        proptest::prop_assert_eq!(parsed, s);
    }

    /// Serializing and re-parsing a doc always preserves the target-dir value.
    #[test]
    fn serialize_deserialize_roundtrip(s in "[a-zA-Z0-9/_.-]{1,64}") {
        let doc = make_doc(&s);
        let serialized = doc.to_string();
        let reparsed: DocumentMut = serialized.parse().expect("reparse");
        let val = get_target_dir(&reparsed).expect("target-dir in reparsed");
        proptest::prop_assert_eq!(val, s);
    }
}
