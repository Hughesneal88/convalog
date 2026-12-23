//! Tests for video metadata probing

use logconvert_core::probe;
use std::path::Path;

#[test]
fn test_probe_returns_metadata() {
    // Test asset is at workspace root, but tests run from crate directory
    // Use CARGO_MANIFEST_DIR to find workspace root
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = Path::new(&manifest_dir).parent().unwrap().parent().unwrap();
    let asset_path = workspace_root.join("test_assets").join("slog3_1080p.mov");

    let metadata = probe(&asset_path).unwrap();
    assert_eq!(metadata.width, 3840);
    assert_eq!(metadata.height, 2160);
    assert_eq!(metadata.bit_depth, 8);
    // This asset has no log-format metadata tags.
    assert!(metadata.detected_log_format.is_none());
}
