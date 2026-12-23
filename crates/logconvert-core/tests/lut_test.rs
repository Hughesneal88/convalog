//! Tests for 3D LUT parsing and interpolation

use logconvert_core::error::LogConvertError;
use logconvert_core::lut::{bake_luts, GradeParams, Lut1D, Lut3D};
use logconvert_core::lut_parser::{parse_3dl, parse_cube};

#[test]
fn test_parse_cube_and_interpolate() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();
    assert_eq!(lut.size, 33);
    let out = lut.interpolate([0.5, 0.5, 0.5]);
    assert!((out[0] - 0.5).abs() < 0.001);
}

#[test]
fn test_parse_cube_identity() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();

    // Test corners
    assert!((lut.interpolate([0.0, 0.0, 0.0])[0] - 0.0).abs() < 0.001);
    assert!((lut.interpolate([1.0, 1.0, 1.0])[0] - 1.0).abs() < 0.001);

    // Test mid-gray
    let mid = lut.interpolate([0.5, 0.5, 0.5]);
    assert!((mid[0] - 0.5).abs() < 0.001);
    assert!((mid[1] - 0.5).abs() < 0.001);
    assert!((mid[2] - 0.5).abs() < 0.001);
}

#[test]
fn test_parse_cube_with_domain() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();
    assert_eq!(lut.domain_min, [0.0, 0.0, 0.0]);
    assert_eq!(lut.domain_max, [1.0, 1.0, 1.0]);
}

#[test]
fn test_lut1d_interpolation() {
    // Create a simple 1D LUT: gamma 2.2
    let size: u32 = 1024;
    let mut data = Vec::with_capacity(size as usize);
    for i in 0..size {
        let x = i as f32 / (size - 1) as f32;
        data.push(x.powf(2.2));
    }
    let lut1d = Lut1D::new(size, data, [0.0], [1.0]);

    // Test interpolation
    assert!((lut1d.interpolate(0.0) - 0.0).abs() < 0.001);
    assert!((lut1d.interpolate(1.0) - 1.0).abs() < 0.001);

    // Test mid value
    let mid = lut1d.interpolate(0.5);
    assert!((mid - 0.5_f32.powf(2.2)).abs() < 0.001);
}

#[test]
fn test_tetrahedral_interpolation_accuracy() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();

    // Test multiple points
    let test_points = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.25, 0.25, 0.25],
        [0.5, 0.5, 0.5],
        [0.75, 0.75, 0.75],
    ];

    for point in test_points {
        let out = lut.interpolate(point);
        for i in 0..3 {
            assert!(
                (out[i] - point[i]).abs() < 0.001,
                "Point {:?} failed: got {:?}",
                point,
                out
            );
        }
    }
}

#[test]
fn test_lut3d_size_variations() {
    // Test with different LUT sizes
    let sizes = [17, 33, 65];
    for size in sizes {
        let mut data = Vec::with_capacity((size * size * size) as usize);
        for z in 0..size {
            for y in 0..size {
                for x in 0..size {
                    let r = x as f32 / (size - 1) as f32;
                    let g = y as f32 / (size - 1) as f32;
                    let b = z as f32 / (size - 1) as f32;
                    data.push([r, g, b]);
                }
            }
        }
        let lut = Lut3D::new(size, data, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert_eq!(lut.size, size);
        assert_eq!(lut.data.len(), (size * size * size) as usize);

        // Test interpolation at center
        let out = lut.interpolate([0.5, 0.5, 0.5]);
        assert!((out[0] - 0.5).abs() < 0.01);
        assert!((out[1] - 0.5).abs() < 0.01);
        assert!((out[2] - 0.5).abs() < 0.01);
    }
}

#[test]
fn test_parse_3dl_basic() {
    // Test with a valid 5x5x5 identity LUT (125 values - manageable for inline test)
    let size = 5;
    let mut content = format!("3dlut\n{}\n", size);
    for z in 0..size {
        for y in 0..size {
            for x in 0..size {
                let r = x as f32 / (size - 1) as f32;
                let g = y as f32 / (size - 1) as f32;
                let b = z as f32 / (size - 1) as f32;
                content.push_str(&format!("{:.6} {:.6} {:.6}\n", r, g, b));
            }
        }
    }

    let lut = parse_3dl(content.as_bytes()).unwrap();
    assert_eq!(lut.size, size);

    // Test identity interpolation
    let out = lut.interpolate([0.5, 0.5, 0.5]);
    assert!((out[0] - 0.5).abs() < 0.01);
    assert!((out[1] - 0.5).abs() < 0.01);
    assert!((out[2] - 0.5).abs() < 0.01);
}

#[test]
fn test_parse_3dl_invalid_data_size() {
    // Test that parser rejects invalid data size
    let lut3dl_content = b"3dlut\n17\n0.0 0.0 0.0\n1.0 1.0 1.0\n";
    let result = parse_3dl(lut3dl_content);
    assert!(result.is_err());
    match result {
        Err(LogConvertError::Lut(msg)) => {
            assert!(msg.contains("data size mismatch"));
        }
        _ => panic!("Expected Lut error"),
    }
}

#[test]
fn test_lut3d_clamping() {
    let lut = parse_cube(include_bytes!("../test_assets/identity.cube")).unwrap();

    // Test out-of-bounds inputs are clamped
    let out = lut.interpolate([-0.5, 0.5, 0.5]);
    assert!((out[0] - 0.0).abs() < 0.001);

    let out = lut.interpolate([1.5, 0.5, 0.5]);
    assert!((out[0] - 1.0).abs() < 0.001);
}

#[test]
fn test_bake_luts_not_implemented() {
    // bake_luts should return an error until fully implemented
    let base = Lut3D::identity(17);
    let grade = GradeParams::default();
    let overlays = vec![];

    let result = bake_luts(&base, &grade, &overlays);
    assert!(result.is_err());
    match result {
        Err(LogConvertError::Lut(msg)) => {
            assert!(msg.contains("not yet implemented"));
        }
        _ => panic!("Expected Lut error"),
    }
}
