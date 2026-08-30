use longan_nano_rust_suite::manifest::CAPABILITIES;
use std::path::Path;

#[test]
fn every_capability_has_a_unique_example() {
    assert!(CAPABILITIES.len() >= 31);
    for (index, capability) in CAPABILITIES.iter().enumerate() {
        assert!(!capability.peripheral.is_empty());
        assert!(!capability.example.is_empty());
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .join(format!("{}.rs", capability.example));
        assert!(source.is_file(), "missing {}", source.display());
        assert!(CAPABILITIES[..index]
            .iter()
            .all(|previous| previous.example != capability.example));
    }
}
