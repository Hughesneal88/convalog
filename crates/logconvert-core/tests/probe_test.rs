//! Tests for video metadata probing

use logconvert_core::probe;
use std::path::Path;

#[test]
fn test_probe_returns_metadata() {
    let metadata = probe(Path::new("test_assets/slog3_1080p.mov")).unwrap();
    assert_eq!(metadata.width, 1920);
    assert_eq!(metadata.height, 1080);
    assert_eq!(metadata.bit_depth, 10);
    assert!(metadata.detected_log_format.is_some());
}