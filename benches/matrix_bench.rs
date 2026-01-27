//! Comprehensive benchmarks for DOMMatrix operations
//!
//! This benchmark suite tests the performance of DOMMatrix and DOMPoint operations
//! including creation, transformations, multiplication, inversion, point transformation,
//! and array conversions.
//!
//! Run with: cargo bench --bench matrix_bench
//!
//! Benchmark groups:
//! - creation: DOMMatrix construction methods
//! - translate: Translation operations
//! - rotate: Rotation operations
//! - scale: Scaling operations
//! - multiply: Matrix multiplication
//! - inverse: Matrix inversion
//! - transform_point: Single and batch point transformation
//! - is_identity: Identity check operations
//! - conversions: Array conversion methods
//! - chained: Combined transform operations

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use skia_graphics_rs::{DOMMatrix, DOMPoint};
use std::f64::consts::PI;

// =============================================================================
// CREATION BENCHMARKS
// =============================================================================

fn bench_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/creation");

    // Identity matrix creation
    group.bench_function("new_identity", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::new();
            black_box(matrix)
        });
    });

    // Default trait (same as new)
    group.bench_function("default", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::default();
            black_box(matrix)
        });
    });

    // from_2d with identity values
    group.bench_function("from_2d_identity", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::from_2d(
                black_box(1.0),
                black_box(0.0),
                black_box(0.0),
                black_box(1.0),
                black_box(0.0),
                black_box(0.0),
            );
            black_box(matrix)
        });
    });

    // from_2d with arbitrary values
    group.bench_function("from_2d_arbitrary", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::from_2d(
                black_box(2.0),
                black_box(0.1),
                black_box(-0.1),
                black_box(2.0),
                black_box(100.0),
                black_box(50.0),
            );
            black_box(matrix)
        });
    });

    // from_2d with complex transform (scale + rotation + translate)
    group.bench_function("from_2d_complex", |b| {
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let scale = 2.0_f32;

        b.iter(|| {
            let matrix = DOMMatrix::from_2d(
                black_box(scale * cos_45),
                black_box(scale * sin_45),
                black_box(-scale * sin_45),
                black_box(scale * cos_45),
                black_box(150.0),
                black_box(75.0),
            );
            black_box(matrix)
        });
    });

    // from_float32_array with 6 elements (2D)
    group.bench_function("from_float32_array_6", |b| {
        let values: [f32; 6] = [2.0, 0.1, -0.1, 2.0, 100.0, 50.0];

        b.iter(|| {
            let matrix = DOMMatrix::from_float32_array(black_box(&values));
            black_box(matrix)
        });
    });

    // from_float32_array with 16 elements (3D)
    group.bench_function("from_float32_array_16", |b| {
        let values: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0, // column 1
            0.0, 1.0, 0.0, 0.0, // column 2
            0.0, 0.0, 1.0, 0.0, // column 3
            10.0, 20.0, 0.0, 1.0, // column 4
        ];

        b.iter(|| {
            let matrix = DOMMatrix::from_float32_array(black_box(&values));
            black_box(matrix)
        });
    });

    // from_float32_array with 16 elements that is actually 2D
    group.bench_function("from_float32_array_16_as_2d", |b| {
        let values: [f32; 16] = [
            2.0, 0.0, 0.0, 0.0, // column 1
            0.0, 2.0, 0.0, 0.0, // column 2
            0.0, 0.0, 1.0, 0.0, // column 3
            50.0, 25.0, 0.0, 1.0, // column 4
        ];

        b.iter(|| {
            let matrix = DOMMatrix::from_float32_array(black_box(&values));
            black_box(matrix)
        });
    });

    group.finish();
}

// =============================================================================
// TRANSLATE BENCHMARKS
// =============================================================================

fn bench_translate(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/translate");

    // Translate on identity matrix (2D)
    group.bench_function("2d_identity_start", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(10.0), black_box(20.0), black_box(0.0));
            black_box(matrix)
        });
    });

    // Translate on existing 2D matrix
    group.bench_function("2d_existing_transform", |b| {
        let base = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 50.0, 25.0);

        b.iter(|| {
            let mut matrix = base.clone();
            matrix.translate(black_box(10.0), black_box(20.0), black_box(0.0));
            black_box(matrix)
        });
    });

    // Translate with zero values (should still work)
    group.bench_function("2d_zero_translate", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(0.0), black_box(0.0), black_box(0.0));
            black_box(matrix)
        });
    });

    // 3D translate (non-zero z)
    group.bench_function("3d_with_z", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(10.0), black_box(20.0), black_box(30.0));
            black_box(matrix)
        });
    });

    // Multiple translate operations in sequence
    group.bench_function("2d_cumulative_5x", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(10.0), black_box(5.0), black_box(0.0));
            matrix.translate(black_box(20.0), black_box(10.0), black_box(0.0));
            matrix.translate(black_box(30.0), black_box(15.0), black_box(0.0));
            matrix.translate(black_box(40.0), black_box(20.0), black_box(0.0));
            matrix.translate(black_box(50.0), black_box(25.0), black_box(0.0));
            black_box(matrix)
        });
    });

    // Various translation magnitudes
    for magnitude in [0.001, 1.0, 100.0, 10000.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("magnitude", format!("{:.0e}", magnitude)),
            magnitude,
            |b, &mag| {
                b.iter(|| {
                    let mut matrix = DOMMatrix::new();
                    matrix.translate(black_box(mag), black_box(mag), black_box(0.0));
                    black_box(matrix)
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// ROTATE BENCHMARKS
// =============================================================================

fn bench_rotate(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/rotate");

    // Rotate on identity matrix
    group.bench_function("identity_start", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.rotate(black_box(45.0)); // degrees
            black_box(matrix)
        });
    });

    // Rotate on existing transform
    group.bench_function("existing_transform", |b| {
        let base = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 100.0, 50.0);

        b.iter(|| {
            let mut matrix = base.clone();
            matrix.rotate(black_box(45.0));
            black_box(matrix)
        });
    });

    // Various rotation angles
    for angle in [15.0, 45.0, 90.0, 180.0, 360.0].iter() {
        group.bench_with_input(BenchmarkId::new("angle_deg", angle), angle, |b, &angle| {
            b.iter(|| {
                let mut matrix = DOMMatrix::new();
                matrix.rotate(black_box(angle));
                black_box(matrix)
            });
        });
    }

    // Small rotation (common in animations)
    group.bench_function("small_rotation_1deg", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.rotate(black_box(1.0));
            black_box(matrix)
        });
    });

    // Cumulative rotations
    group.bench_function("cumulative_10x", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            for i in 0..10 {
                matrix.rotate(black_box((i as f64) * 3.6));
            }
            black_box(matrix)
        });
    });

    group.finish();
}

// =============================================================================
// SCALE BENCHMARKS
// =============================================================================

fn bench_scale(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/scale");

    // Uniform scale (2D)
    group.bench_function("2d_uniform", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));
            black_box(matrix)
        });
    });

    // Non-uniform scale (2D)
    group.bench_function("2d_non_uniform", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(2.0), black_box(0.5), black_box(1.0));
            black_box(matrix)
        });
    });

    // Scale on existing transform
    group.bench_function("2d_existing_transform", |b| {
        let base = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 100.0, 50.0);

        b.iter(|| {
            let mut matrix = base.clone();
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));
            black_box(matrix)
        });
    });

    // 3D scale
    group.bench_function("3d_scale", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(2.0), black_box(2.0), black_box(2.0));
            black_box(matrix)
        });
    });

    // Flip (negative scale)
    group.bench_function("flip_x", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(-1.0), black_box(1.0), black_box(1.0));
            black_box(matrix)
        });
    });

    // Various scale factors
    for factor in [0.1, 0.5, 1.0, 2.0, 10.0].iter() {
        group.bench_with_input(BenchmarkId::new("factor", factor), factor, |b, &factor| {
            b.iter(|| {
                let mut matrix = DOMMatrix::new();
                matrix.scale(black_box(factor), black_box(factor), black_box(1.0));
                black_box(matrix)
            });
        });
    }

    group.finish();
}

// =============================================================================
// MULTIPLY BENCHMARKS
// =============================================================================

fn bench_multiply(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/multiply");

    // Identity x Identity
    group.bench_function("identity_x_identity", |b| {
        let m1 = DOMMatrix::new();
        let m2 = DOMMatrix::new();

        b.iter(|| {
            let result = m1.multiply(black_box(&m2));
            black_box(result)
        });
    });

    // Identity x Transform
    group.bench_function("identity_x_transform", |b| {
        let identity = DOMMatrix::new();
        let transform = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let result = identity.multiply(black_box(&transform));
            black_box(result)
        });
    });

    // Translation x Rotation
    group.bench_function("translate_x_rotate", |b| {
        let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 100.0, 50.0);
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let rotate = DOMMatrix::from_2d(cos_45, sin_45, -sin_45, cos_45, 0.0, 0.0);

        b.iter(|| {
            let result = translate.multiply(black_box(&rotate));
            black_box(result)
        });
    });

    // Scale x Rotate x Translate
    group.bench_function("scale_x_rotate_x_translate", |b| {
        let scale = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        let cos_30 = (PI / 6.0).cos() as f32;
        let sin_30 = (PI / 6.0).sin() as f32;
        let rotate = DOMMatrix::from_2d(cos_30, sin_30, -sin_30, cos_30, 0.0, 0.0);
        let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 50.0, 25.0);

        b.iter(|| {
            let temp = scale.multiply(black_box(&rotate));
            let result = temp.multiply(black_box(&translate));
            black_box(result)
        });
    });

    // Complex x Complex
    group.bench_function("complex_x_complex", |b| {
        let m1 = DOMMatrix::from_2d(1.5, 0.3, -0.2, 1.8, 75.0, 40.0);
        let m2 = DOMMatrix::from_2d(0.8, -0.1, 0.15, 1.2, -30.0, 60.0);

        b.iter(|| {
            let result = m1.multiply(black_box(&m2));
            black_box(result)
        });
    });

    // Chain of 3 multiplications
    group.bench_function("chain_3_matrices", |b| {
        let m1 = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 50.0, 25.0);
        let m2 = DOMMatrix::from_2d(1.0, 0.1, -0.1, 1.0, 0.0, 0.0);
        let m3 = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 10.0, 20.0);

        b.iter(|| {
            let temp = m1.multiply(black_box(&m2));
            let result = temp.multiply(black_box(&m3));
            black_box(result)
        });
    });

    // Chain of 5 multiplications
    group.bench_function("chain_5_matrices", |b| {
        let matrices: Vec<DOMMatrix> = (0..5)
            .map(|i| {
                let angle = (i as f64) * 15.0 * PI / 180.0;
                let cos_a = angle.cos() as f32;
                let sin_a = angle.sin() as f32;
                DOMMatrix::from_2d(cos_a, sin_a, -sin_a, cos_a, (i as f32) * 10.0, (i as f32) * 5.0)
            })
            .collect();

        b.iter(|| {
            let mut result = matrices[0].clone();
            for m in matrices.iter().skip(1) {
                result = result.multiply(black_box(m));
            }
            black_box(result)
        });
    });

    group.finish();
}

// =============================================================================
// INVERSE BENCHMARKS
// =============================================================================

fn bench_inverse(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/inverse");

    // Invert identity (trivial case)
    group.bench_function("identity", |b| {
        let matrix = DOMMatrix::new();

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert simple translation
    group.bench_function("translation_only", |b| {
        let matrix = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 100.0, 50.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert simple scale
    group.bench_function("scale_only", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.0, 0.0, 3.0, 0.0, 0.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert rotation
    group.bench_function("rotation_only", |b| {
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let matrix = DOMMatrix::from_2d(cos_45, sin_45, -sin_45, cos_45, 0.0, 0.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert complex transform
    group.bench_function("complex_transform", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.2, 1.5, 100.0, 50.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert with skew
    group.bench_function("with_skew", |b| {
        let matrix = DOMMatrix::from_2d(1.0, 0.5, 0.3, 1.0, 50.0, 25.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    // Invert then verify (multiply with original)
    group.bench_function("invert_and_verify", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.2, 1.5, 100.0, 50.0);

        b.iter(|| {
            let inv = matrix.inverse().unwrap();
            let result = matrix.multiply(black_box(&inv));
            black_box(result)
        });
    });

    // 3D matrix inversion (uses M44 internally)
    group.bench_function("3d_matrix", |b| {
        let values: [f32; 16] = [
            2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 10.0, 20.0, 30.0, 1.0,
        ];
        let matrix = DOMMatrix::from_float32_array(&values).unwrap();

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv)
        });
    });

    group.finish();
}

// =============================================================================
// TRANSFORM POINT BENCHMARKS
// =============================================================================

fn bench_transform_point_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/transform_point/single");

    // Transform point with identity matrix
    group.bench_function("identity_matrix", |b| {
        let matrix = DOMMatrix::new();
        let point = DOMPoint::new(100.0, 50.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform point with translation
    group.bench_function("translation", |b| {
        let matrix = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 100.0, 50.0);
        let point = DOMPoint::new(10.0, 20.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform point with scale
    group.bench_function("scale", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.0, 0.0, 3.0, 0.0, 0.0);
        let point = DOMPoint::new(10.0, 20.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform point with rotation
    group.bench_function("rotation", |b| {
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let matrix = DOMMatrix::from_2d(cos_45, sin_45, -sin_45, cos_45, 0.0, 0.0);
        let point = DOMPoint::new(10.0, 0.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform point with complex transform
    group.bench_function("complex_transform", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.2, 1.5, 100.0, 50.0);
        let point = DOMPoint::new(25.0, 30.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform 3D point
    group.bench_function("3d_point", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 50.0, 25.0);
        let point = DOMPoint::new_3d(10.0, 20.0, 5.0, 1.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Transform point at origin
    group.bench_function("origin_point", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.2, 1.5, 100.0, 50.0);
        let point = DOMPoint::new(0.0, 0.0);

        b.iter(|| {
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    group.finish();
}

fn bench_transform_point_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/transform_point/batch");

    /// Generate a batch of test points
    fn generate_points(count: usize) -> Vec<DOMPoint> {
        (0..count)
            .map(|i| {
                let x = (i as f64) * 10.0;
                let y = (i as f64) * 15.0 + 5.0;
                DOMPoint::new(x, y)
            })
            .collect()
    }

    // Batch sizes
    for count in [4, 16, 64, 256, 1000].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(BenchmarkId::new("points", count), count, |b, &count| {
            let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);
            let points = generate_points(count);

            b.iter(|| {
                let transformed: Vec<DOMPoint> = points
                    .iter()
                    .map(|p| p.matrix_transform(black_box(&matrix)))
                    .collect();
                black_box(transformed)
            });
        });
    }

    // Compare: batch with identity matrix (should be faster)
    group.bench_function("64_points_identity", |b| {
        let matrix = DOMMatrix::new();
        let points = generate_points(64);

        b.iter(|| {
            let transformed: Vec<DOMPoint> = points
                .iter()
                .map(|p| p.matrix_transform(black_box(&matrix)))
                .collect();
            black_box(transformed)
        });
    });

    // Compare: batch with complex transform
    group.bench_function("64_points_complex", |b| {
        let matrix = DOMMatrix::from_2d(1.5, 0.3, -0.2, 1.8, 75.0, 40.0);
        let points = generate_points(64);

        b.iter(|| {
            let transformed: Vec<DOMPoint> = points
                .iter()
                .map(|p| p.matrix_transform(black_box(&matrix)))
                .collect();
            black_box(transformed)
        });
    });

    // In-place transformation simulation (reusing the same point)
    group.bench_function("64_points_reuse_point", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);
        let coords: Vec<(f64, f64)> = (0..64).map(|i| (i as f64 * 10.0, i as f64 * 15.0)).collect();

        b.iter(|| {
            let transformed: Vec<DOMPoint> = coords
                .iter()
                .map(|(x, y)| {
                    let p = DOMPoint::new(*x, *y);
                    p.matrix_transform(black_box(&matrix))
                })
                .collect();
            black_box(transformed)
        });
    });

    group.finish();
}

// =============================================================================
// IS_IDENTITY CHECK BENCHMARKS
// =============================================================================

fn bench_is_identity(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/is_identity");

    // Check identity matrix (should return true)
    group.bench_function("true_identity", |b| {
        let matrix = DOMMatrix::new();

        b.iter(|| {
            let result = matrix.is_identity();
            black_box(result)
        });
    });

    // Check non-identity (translation only)
    group.bench_function("false_translation", |b| {
        let matrix = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 10.0, 0.0);

        b.iter(|| {
            let result = matrix.is_identity();
            black_box(result)
        });
    });

    // Check non-identity (scale)
    group.bench_function("false_scale", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);

        b.iter(|| {
            let result = matrix.is_identity();
            black_box(result)
        });
    });

    // Check non-identity (rotation)
    group.bench_function("false_rotation", |b| {
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let matrix = DOMMatrix::from_2d(cos_45, sin_45, -sin_45, cos_45, 0.0, 0.0);

        b.iter(|| {
            let result = matrix.is_identity();
            black_box(result)
        });
    });

    // Check non-identity (complex)
    group.bench_function("false_complex", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.2, 1.5, 100.0, 50.0);

        b.iter(|| {
            let result = matrix.is_identity();
            black_box(result)
        });
    });

    // Also check is_2d
    group.bench_function("is_2d_true", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 50.0, 25.0);

        b.iter(|| {
            let result = matrix.is_2d();
            black_box(result)
        });
    });

    group.finish();
}

// =============================================================================
// CONVERSION BENCHMARKS
// =============================================================================

fn bench_conversions(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/conversions");

    // to_float32_array (2D matrix - returns 6 elements)
    group.bench_function("to_float32_array_2d", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let array = matrix.to_float32_array();
            black_box(array)
        });
    });

    // to_float32_array (3D matrix - returns 16 elements)
    group.bench_function("to_float32_array_3d", |b| {
        let values: [f32; 16] = [
            2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 10.0, 20.0, 30.0, 1.0,
        ];
        let matrix = DOMMatrix::from_float32_array(&values).unwrap();

        b.iter(|| {
            let array = matrix.to_float32_array();
            black_box(array)
        });
    });

    // to_float64_array
    group.bench_function("to_float64_array", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let array = matrix.to_float64_array();
            black_box(array)
        });
    });

    // to_skia_matrix
    group.bench_function("to_skia_matrix", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let skia_matrix = matrix.to_skia_matrix();
            black_box(skia_matrix)
        });
    });

    // to_json
    group.bench_function("to_json", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let json = matrix.to_json();
            black_box(json)
        });
    });

    // Component getters (a, b, c, d, e, f)
    group.bench_function("get_2d_components", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let a = matrix.a();
            let b_val = matrix.b();
            let c = matrix.c();
            let d = matrix.d();
            let e = matrix.e();
            let f = matrix.f();
            black_box((a, b_val, c, d, e, f))
        });
    });

    // Component getters (m11-m44)
    group.bench_function("get_4x4_components", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let values = (
                matrix.m11(),
                matrix.m12(),
                matrix.m13(),
                matrix.m14(),
                matrix.m21(),
                matrix.m22(),
                matrix.m23(),
                matrix.m24(),
                matrix.m31(),
                matrix.m32(),
                matrix.m33(),
                matrix.m34(),
                matrix.m41(),
                matrix.m42(),
                matrix.m43(),
                matrix.m44(),
            );
            black_box(values)
        });
    });

    // DOMPoint to_json
    group.bench_function("dom_point_to_json", |b| {
        let point = DOMPoint::new(100.0, 50.0);

        b.iter(|| {
            let json = point.to_json();
            black_box(json)
        });
    });

    group.finish();
}

// =============================================================================
// CHAINED OPERATIONS BENCHMARKS
// =============================================================================

fn bench_chained_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_matrix/chained");

    // translate -> rotate -> scale (TRS order)
    group.bench_function("trs_order", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(100.0), black_box(50.0), black_box(0.0));
            matrix.rotate(black_box(45.0));
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));
            black_box(matrix)
        });
    });

    // scale -> rotate -> translate (SRT order)
    group.bench_function("srt_order", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));
            matrix.rotate(black_box(45.0));
            matrix.translate(black_box(100.0), black_box(50.0), black_box(0.0));
            black_box(matrix)
        });
    });

    // Complex chain: 5 operations
    group.bench_function("5_operations", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(50.0), black_box(50.0), black_box(0.0));
            matrix.rotate(black_box(30.0));
            matrix.scale(black_box(1.5), black_box(1.5), black_box(1.0));
            matrix.translate(black_box(-25.0), black_box(-25.0), black_box(0.0));
            matrix.rotate(black_box(-15.0));
            black_box(matrix)
        });
    });

    // Long chain: 10 operations
    group.bench_function("10_operations", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            for i in 0..10 {
                let offset = (i as f64) * 5.0;
                let angle = (i as f64) * 9.0;
                let scale_factor = 1.0 + (i as f64) * 0.05;

                match i % 3 {
                    0 => {
                        matrix.translate(black_box(offset), black_box(offset), black_box(0.0));
                    }
                    1 => {
                        matrix.rotate(black_box(angle));
                    }
                    _ => {
                        matrix.scale(
                            black_box(scale_factor),
                            black_box(scale_factor),
                            black_box(1.0),
                        );
                    }
                }
            }
            black_box(matrix)
        });
    });

    // Compare: equivalent single matrix vs chained operations
    // This creates the same transformation as translate(100,50) -> rotate(45) -> scale(2,2)
    group.bench_function("equivalent_from_2d", |b| {
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        // Pre-computed combined matrix
        // TRS: first scale, then rotate, then translate (when applied to point)
        // But we construct it as: translate component + rotated scale

        b.iter(|| {
            let matrix = DOMMatrix::from_2d(
                black_box(2.0 * cos_45),
                black_box(2.0 * sin_45),
                black_box(-2.0 * sin_45),
                black_box(2.0 * cos_45),
                black_box(100.0),
                black_box(50.0),
            );
            black_box(matrix)
        });
    });

    // Using multiply() instead of in-place operations
    group.bench_function("multiply_chain_trs", |b| {
        let translate = DOMMatrix::from_2d(1.0, 0.0, 0.0, 1.0, 100.0, 50.0);
        let cos_45 = (PI / 4.0).cos() as f32;
        let sin_45 = (PI / 4.0).sin() as f32;
        let rotate = DOMMatrix::from_2d(cos_45, sin_45, -sin_45, cos_45, 0.0, 0.0);
        let scale = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);

        b.iter(|| {
            let temp = translate.multiply(black_box(&rotate));
            let result = temp.multiply(black_box(&scale));
            black_box(result)
        });
    });

    // Full pipeline: create matrix, chain transforms, transform point
    group.bench_function("full_pipeline_single_point", |b| {
        let point = DOMPoint::new(10.0, 20.0);

        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(100.0), black_box(50.0), black_box(0.0));
            matrix.rotate(black_box(45.0));
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));
            let transformed = point.matrix_transform(black_box(&matrix));
            black_box(transformed)
        });
    });

    // Full pipeline: create matrix, chain transforms, transform multiple points
    group.bench_function("full_pipeline_16_points", |b| {
        let points: Vec<DOMPoint> = (0..16).map(|i| DOMPoint::new(i as f64 * 5.0, i as f64 * 3.0)).collect();

        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(100.0), black_box(50.0), black_box(0.0));
            matrix.rotate(black_box(45.0));
            matrix.scale(black_box(2.0), black_box(2.0), black_box(1.0));

            let transformed: Vec<DOMPoint> = points
                .iter()
                .map(|p| p.matrix_transform(black_box(&matrix)))
                .collect();
            black_box(transformed)
        });
    });

    group.finish();
}

// =============================================================================
// DOMPOINT CREATION BENCHMARKS
// =============================================================================

fn bench_dom_point_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("dom_point/creation");

    // 2D point creation
    group.bench_function("new_2d", |b| {
        b.iter(|| {
            let point = DOMPoint::new(black_box(100.0), black_box(50.0));
            black_box(point)
        });
    });

    // 3D point creation
    group.bench_function("new_3d", |b| {
        b.iter(|| {
            let point =
                DOMPoint::new_3d(black_box(100.0), black_box(50.0), black_box(25.0), black_box(1.0));
            black_box(point)
        });
    });

    // Clone operation
    group.bench_function("clone", |b| {
        let point = DOMPoint::new(100.0, 50.0);

        b.iter(|| {
            let cloned = point.clone();
            black_box(cloned)
        });
    });

    group.finish();
}

// =============================================================================
// CRITERION GROUPS AND MAIN
// =============================================================================

criterion_group!(
    name = creation_benches;
    config = Criterion::default();
    targets = bench_creation
);

criterion_group!(
    name = translate_benches;
    config = Criterion::default();
    targets = bench_translate
);

criterion_group!(
    name = rotate_benches;
    config = Criterion::default();
    targets = bench_rotate
);

criterion_group!(
    name = scale_benches;
    config = Criterion::default();
    targets = bench_scale
);

criterion_group!(
    name = multiply_benches;
    config = Criterion::default();
    targets = bench_multiply
);

criterion_group!(
    name = inverse_benches;
    config = Criterion::default();
    targets = bench_inverse
);

criterion_group!(
    name = transform_point_benches;
    config = Criterion::default();
    targets = bench_transform_point_single, bench_transform_point_batch
);

criterion_group!(
    name = is_identity_benches;
    config = Criterion::default();
    targets = bench_is_identity
);

criterion_group!(
    name = conversion_benches;
    config = Criterion::default();
    targets = bench_conversions
);

criterion_group!(
    name = chained_benches;
    config = Criterion::default();
    targets = bench_chained_operations
);

criterion_group!(
    name = dom_point_benches;
    config = Criterion::default();
    targets = bench_dom_point_creation
);

criterion_main!(
    creation_benches,
    translate_benches,
    rotate_benches,
    scale_benches,
    multiply_benches,
    inverse_benches,
    transform_point_benches,
    is_identity_benches,
    conversion_benches,
    chained_benches,
    dom_point_benches
);
