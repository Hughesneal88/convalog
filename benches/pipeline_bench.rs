//! Benchmarks for critical pipeline paths

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use logconvert_core::{
    pipeline::{ConversionPipeline, VideoInput, OutputConfig, Codec},
    color::{ColorConfig, CurveParams, LogFormat},
    grade::GradeParams,
    lut::Lut3D,
};
use std::path::PathBuf;

fn bench_pipeline_throughput(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_throughput");

    // Create a test pipeline
    let pipeline = ConversionPipeline {
        input: VideoInput::File("test_assets/slog3_1080p.mov".into()),
        target_log: LogFormat::LogC3,
        color_config: logconvert_core::color::ColorConfig::Custom {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            curve: logconvert_core::color::CurveParams::default(),
        },
        luts: vec![],
        grade: logconvert_core::grade::GradeParams::default(),
        output: logconvert_core::pipeline::OutputConfig::default().with_codec(logconvert_core::pipeline::Codec::ProRes422),
    };

    group.bench_function("pipeline_conversion", |b| {
        b.iter(|| {
            let result = logconvert_core::pipeline::convert(black_box(&pipeline));
            black_box(result);
        });
    });

    group.finish();
}

fn bench_frame_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame_processing");

    // Create test frame data
    let width = 1920;
    let height = 1080;
    let frame_data = vec![0.5f32; width * height * 3];

    // Test primary grade application
    let primary_grade = logconvert_core::grade::PrimaryGrade::default();

    group.bench_function("primary_grade_lgg", |b| {
        b.iter(|| {
            let mut frame_data = vec![0.5f32; 1920 * 1080 * 3];
            logconvert_core::grade::apply_primary(&mut frame_data, &logconvert_core::grade::PrimaryGrade::default());
            black_box(&frame_data);
        });
    });

    group.finish();
}

fn bench_lut_interpolation(c: &mut Criterion) {
    let mut group = c.benchmark_group("lut_interpolation");

    let lut = logconvert_core::lut::Lut3D::identity(33);

    group.bench_function("interpolate_tetrahedral", |b| {
        b.iter(|| {
            let result = lut.interpolate(black_box([0.5, 0.5, 0.5]));
            black_box(result);
        });
    });

    group.bench_function("interpolate_trilinear", |b| {
        b.iter(|| {
            let result = lut.interpolate_trilinear(black_box([0.5, 0.5, 0.5]));
            black_box(result);
        });
    });

    group.finish();
}

fn bench_color_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("color_conversion");

    // Test log-to-linear and linear-to-log conversions
    let slog3 = logconvert_core::color::LogFormat::SLog3;

    group.bench_function("slog3_to_linear", |b| {
        b.iter(|| {
            let result = logconvert_core::color::slog3_to_linear(black_box(0.5));
            black_box(result);
        });
    });

    group.bench_function("linear_to_slog3", |b| {
        b.iter(|| {
            let result = logconvert_core::color::linear_to_slog3(black_box(0.5));
            black_box(result);
        });
    });

    // Test matrix multiplication
    let matrix = [
        [0.629, 0.318, 0.053],
        [0.188, 0.645, 0.167],
        [0.045, 0.072, 0.883],
    ];

    group.bench_function("matrix_multiply", |b| {
        b.iter(|| {
            let rgb = [0.5, 0.5, 0.5];
            let result = [
                matrix[0][0] * 0.5 + matrix[0][1] * 0.5 + matrix[0][2] * 0.5,
                matrix[1][0] * 0.5 + matrix[1][1] * 0.5 + matrix[1][2] * 0.5,
                matrix[2][0] * 0.5 + matrix[2][1] * 0.5 + matrix[2][2] * 0.5,
            ];
            black_box(result);
        });
    });

    group.finish();
}

fn bench_lut_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("lut_operations");

    // Test LUT parsing
    let cube_data = include_bytes!("../../test_assets/identity.cube");

    group.bench_function("parse_cube", |b| {
        b.iter(|| {
            let lut = logconvert_core::lut_parser::parse_cube(black_box(cube_data));
            black_box(lut);
        });
    });

    // Test LUT interpolation with different sizes
    for size in [17, 33, 65] {
        let lut = logconvert_core::lut::Lut3D::identity(size);

        group.bench_with_input(
            BenchmarkId::new("interpolate_tetrahedral", size),
            &lut,
            |b, lut| {
                b.iter(|| {
                    let result = lut.interpolate(black_box([0.5, 0.5, 0.5]));
                    black_box(result);
                });
            },
        );
    }

    group.finish();
}

fn bench_curve_evaluation(c: &mut Criterion) {
    let mut group = c.benchmark_group("curve_evaluation");

    // Test Catmull-Rom spline evaluation
    let curve = vec![
        [0.0, 0.0],
        [0.25, 0.25],
        [0.5, 0.5],
        [0.75, 0.75],
        [1.0, 1.0],
    ];

    group.bench_function("catmull_rom_evaluation", |b| {
        b.iter(|| {
            let result = logconvert_core::color::evaluate_curve(black_box(&curve), black_box(0.5));
            black_box(result);
        });
    });

    // Test with different curve sizes
    for size in [4, 8, 16, 32] {
        let curve: Vec<[f32; 2]> = (0..size)
            .map(|i| {
                let x = i as f32 / (size - 1) as f32;
                [x, x * x] // Simple quadratic curve
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("catmull_rom_size", size),
            &curve,
            |b, curve| {
                b.iter(|| {
                    let result = logconvert_core::color::evaluate_curve(black_box(curve), black_box(0.5));
                    black_box(result);
                });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_pipeline_throughput,
    bench_frame_processing,
    bench_lut_interpolation,
    bench_color_conversion,
    bench_lut_operations,
    bench_curve_evaluation,
);

criterion_main!(benches);