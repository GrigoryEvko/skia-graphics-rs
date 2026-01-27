//! Comprehensive benchmarks for Context2D transformation operations
//!
//! This benchmark suite tests the performance of core Context2D transformation operations
//! including translate, rotate, scale, transform matrix operations, save/restore cycles,
//! inverse matrix caching, and point mapping.
//!
//! Run with: cargo bench --bench context_transform_bench
//!
//! Benchmark groups:
//! - translate: Single and batch translate operations
//! - rotate: Single and batch rotate operations
//! - scale: Single and batch scale operations
//! - transform: 6-component matrix transform operations
//! - set_transform: Direct matrix assignment and reset
//! - chained: Combined transform operations
//! - save_restore: State cloning and stack operations
//! - inverse: Inverse matrix caching via in_local_coordinates
//! - map_points: Point array transformation with various sizes

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Context2D, DOMMatrix};
use std::f32::consts::PI;

/// Create a canvas with the specified dimensions and return its context.
///
/// SAFETY: Returns a raw pointer cast to &mut Context2D to avoid borrow checker
/// issues in benchmarks. The Canvas must outlive the context reference.
fn setup_canvas(width: f32, height: f32) -> (Canvas, &'static mut Context2D) {
    let mut canvas = Canvas::new(width, height).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();
    let ctx_ptr = ctx as *mut Context2D;
    // SAFETY: The canvas is kept alive in the tuple, and the benchmark
    // iteration will not move the canvas while ctx is in use.
    (canvas, unsafe { &mut *ctx_ptr })
}

// =============================================================================
// TRANSLATE BENCHMARKS
// =============================================================================

fn bench_translate_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/translate/single");

    // Benchmark single translate call
    group.bench_function("identity_start", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.translate(black_box(10.0), black_box(20.0));
        });
    });

    // Benchmark translate without reset (cumulative)
    group.bench_function("cumulative", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.reset_transform();

        b.iter(|| {
            ctx.translate(black_box(1.0), black_box(1.0));
        });
    });

    // Benchmark various translation magnitudes
    for magnitude in [0.1, 1.0, 100.0, 10000.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("magnitude", magnitude),
            magnitude,
            |b, &mag| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    ctx.reset_transform();
                    ctx.translate(black_box(mag), black_box(mag));
                });
            },
        );
    }

    group.finish();
}

fn bench_translate_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/translate/batch");

    // Batch translate operations
    for count in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("count", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    ctx.reset_transform();
                    for i in 0..count {
                        let offset = (i as f32) * 0.1;
                        ctx.translate(black_box(offset), black_box(offset));
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// ROTATE BENCHMARKS
// =============================================================================

fn bench_rotate_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/rotate/single");

    // Benchmark single rotate call
    group.bench_function("identity_start", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.rotate(black_box(PI / 4.0)); // 45 degrees
        });
    });

    // Benchmark rotate without reset (cumulative)
    group.bench_function("cumulative", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.reset_transform();

        b.iter(|| {
            ctx.rotate(black_box(0.01)); // Small rotation
        });
    });

    // Benchmark various rotation angles
    for angle in [PI / 12.0, PI / 4.0, PI / 2.0, PI].iter() {
        let degrees = angle.to_degrees() as i32;
        group.bench_with_input(
            BenchmarkId::new("angle_deg", degrees),
            angle,
            |b, &angle| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    ctx.reset_transform();
                    ctx.rotate(black_box(angle));
                });
            },
        );
    }

    group.finish();
}

fn bench_rotate_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/rotate/batch");

    // Batch rotate operations
    for count in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("count", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    ctx.reset_transform();
                    let angle_step = (2.0 * PI) / (count as f32);
                    for i in 0..count {
                        ctx.rotate(black_box(angle_step));
                        let _ = i; // Suppress unused warning
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// SCALE BENCHMARKS
// =============================================================================

fn bench_scale_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/scale/single");

    // Benchmark single scale call
    group.bench_function("identity_start", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.scale(black_box(2.0), black_box(2.0));
        });
    });

    // Benchmark scale without reset (cumulative)
    group.bench_function("cumulative", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.reset_transform();

        b.iter(|| {
            ctx.scale(black_box(1.01), black_box(1.01)); // Small scale
        });
    });

    // Benchmark uniform scaling
    for factor in [0.5, 1.0, 2.0, 10.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("uniform", factor),
            factor,
            |b, &factor| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    ctx.reset_transform();
                    ctx.scale(black_box(factor), black_box(factor));
                });
            },
        );
    }

    // Benchmark non-uniform scaling
    group.bench_function("non_uniform", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.scale(black_box(2.0), black_box(0.5));
        });
    });

    // Benchmark negative scale (flip)
    group.bench_function("flip_x", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.scale(black_box(-1.0), black_box(1.0));
        });
    });

    group.finish();
}

fn bench_scale_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/scale/batch");

    // Batch scale operations
    for count in [10, 50, 100].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("count", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                // Use a scale factor that won't overflow/underflow
                let factor = 1.01_f32.powf(1.0 / count as f32);

                b.iter(|| {
                    ctx.reset_transform();
                    for _ in 0..count {
                        ctx.scale(black_box(factor), black_box(factor));
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// TRANSFORM (6-COMPONENT MATRIX) BENCHMARKS
// =============================================================================

fn bench_transform_matrix(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/matrix");

    // Identity matrix transform
    group.bench_function("identity", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(1.0), black_box(0.0),
                black_box(0.0), black_box(1.0),
                black_box(0.0), black_box(0.0),
            );
        });
    });

    // Translation only matrix
    group.bench_function("translate_only", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(1.0), black_box(0.0),
                black_box(0.0), black_box(1.0),
                black_box(100.0), black_box(50.0),
            );
        });
    });

    // Rotation matrix (45 degrees)
    group.bench_function("rotate_45deg", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        let cos_45 = (PI / 4.0).cos();
        let sin_45 = (PI / 4.0).sin();

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(cos_45), black_box(sin_45),
                black_box(-sin_45), black_box(cos_45),
                black_box(0.0), black_box(0.0),
            );
        });
    });

    // Scale matrix
    group.bench_function("scale_only", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(2.0), black_box(0.0),
                black_box(0.0), black_box(3.0),
                black_box(0.0), black_box(0.0),
            );
        });
    });

    // Skew matrix
    group.bench_function("skew", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(1.0), black_box(0.5),
                black_box(0.3), black_box(1.0),
                black_box(0.0), black_box(0.0),
            );
        });
    });

    // Complex combined matrix
    group.bench_function("combined", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        let cos_30 = (PI / 6.0).cos();
        let sin_30 = (PI / 6.0).sin();

        b.iter(|| {
            ctx.reset_transform();
            ctx.transform(
                black_box(2.0 * cos_30), black_box(2.0 * sin_30),
                black_box(-1.5 * sin_30), black_box(1.5 * cos_30),
                black_box(100.0), black_box(50.0),
            );
        });
    });

    // Cumulative transform (multiply with existing)
    group.bench_function("cumulative", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        // Set initial non-identity transform
        ctx.translate(50.0, 50.0);
        ctx.rotate(PI / 6.0);

        b.iter(|| {
            ctx.transform(
                black_box(1.1), black_box(0.0),
                black_box(0.0), black_box(1.1),
                black_box(1.0), black_box(1.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// SET_TRANSFORM / RESET_TRANSFORM BENCHMARKS
// =============================================================================

fn bench_set_transform(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/set_transform");

    // set_transform with 6 components
    group.bench_function("6_component", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.set_transform(
                black_box(2.0), black_box(0.1),
                black_box(-0.1), black_box(2.0),
                black_box(100.0), black_box(50.0),
            );
        });
    });

    // set_transform_matrix with DOMMatrix
    group.bench_function("dom_matrix", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            ctx.set_transform_matrix(black_box(&matrix));
        });
    });

    // reset_transform
    group.bench_function("reset", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            // Apply some transform first
            ctx.translate(10.0, 10.0);
            ctx.rotate(0.1);
            // Then reset
            ctx.reset_transform();
        });
    });

    // get_transform
    group.bench_function("get_transform", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);

        b.iter(|| {
            let _matrix = ctx.get_transform();
            black_box(_matrix);
        });
    });

    // Round-trip: get then set
    group.bench_function("get_set_roundtrip", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);

        b.iter(|| {
            let matrix = ctx.get_transform();
            ctx.set_transform_matrix(black_box(&matrix));
        });
    });

    group.finish();
}

// =============================================================================
// CHAINED TRANSFORMS BENCHMARKS
// =============================================================================

fn bench_chained_transforms(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/chained");

    // translate + rotate + scale (common pattern)
    group.bench_function("translate_rotate_scale", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.translate(black_box(250.0), black_box(250.0));
            ctx.rotate(black_box(PI / 4.0));
            ctx.scale(black_box(2.0), black_box(2.0));
        });
    });

    // Method chaining pattern
    group.bench_function("method_chaining", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform()
               .translate(black_box(250.0), black_box(250.0))
               .rotate(black_box(PI / 4.0))
               .scale(black_box(2.0), black_box(2.0));
        });
    });

    // Complex chain: multiple transforms
    group.bench_function("complex_chain_5ops", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            ctx.translate(black_box(100.0), black_box(100.0));
            ctx.rotate(black_box(PI / 6.0));
            ctx.scale(black_box(1.5), black_box(1.5));
            ctx.translate(black_box(-50.0), black_box(-50.0));
            ctx.rotate(black_box(-PI / 12.0));
        });
    });

    // Very long chain: 10 operations
    group.bench_function("long_chain_10ops", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.reset_transform();
            for i in 0..10 {
                let offset = (i as f32) * 10.0;
                let angle = (i as f32) * 0.1;
                let scale_factor = 1.0 + (i as f32) * 0.05;

                match i % 3 {
                    0 => { ctx.translate(black_box(offset), black_box(offset)); }
                    1 => { ctx.rotate(black_box(angle)); }
                    _ => { ctx.scale(black_box(scale_factor), black_box(scale_factor)); }
                }
            }
        });
    });

    // Compare: single transform() vs chained operations
    group.bench_function("equivalent_single_transform", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        // Pre-compute the equivalent matrix for translate(250,250) rotate(45) scale(2,2)
        let cos_45 = (PI / 4.0).cos();
        let sin_45 = (PI / 4.0).sin();
        // Combined: translate then rotate then scale
        // Result: a=2*cos, b=2*sin, c=-2*sin, d=2*cos, e=250, f=250

        b.iter(|| {
            ctx.set_transform(
                black_box(2.0 * cos_45), black_box(2.0 * sin_45),
                black_box(-2.0 * sin_45), black_box(2.0 * cos_45),
                black_box(250.0), black_box(250.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// SAVE/RESTORE BENCHMARKS
// =============================================================================

fn bench_save_restore_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/save_restore/single");

    // Bare save/restore (minimal state)
    group.bench_function("bare_cycle", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.save();
            ctx.restore();
        });
    });

    // Save/restore with transform
    group.bench_function("with_transform", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.save();
            ctx.translate(black_box(10.0), black_box(10.0));
            ctx.rotate(black_box(0.1));
            ctx.scale(black_box(1.1), black_box(1.1));
            ctx.restore();
        });
    });

    // Save/restore with modified state (fill style, etc.)
    group.bench_function("with_full_state", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.save();
            ctx.translate(10.0, 10.0);
            ctx.rotate(0.1);
            ctx.set_fill_style("red".into());
            ctx.set_stroke_style("blue".into());
            ctx.set_line_width(2.0);
            ctx.set_global_alpha(0.5);
            ctx.restore();
        });
    });

    group.finish();
}

fn bench_save_restore_nested(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/save_restore/nested");

    // Nested levels: 2, 5, 10, 20
    for depth in [2, 5, 10, 20].iter() {
        group.bench_with_input(
            BenchmarkId::new("depth", depth),
            depth,
            |b, &depth| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    // Push states
                    for i in 0..depth {
                        ctx.save();
                        let offset = (i as f32) * 5.0;
                        ctx.translate(black_box(offset), black_box(offset));
                    }
                    // Pop states
                    for _ in 0..depth {
                        ctx.restore();
                    }
                });
            },
        );
    }

    // 10 nested levels specifically (per user request)
    group.bench_function("10_levels_detailed", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            // Level 1
            ctx.save();
            ctx.translate(10.0, 10.0);

            // Level 2
            ctx.save();
            ctx.rotate(0.1);

            // Level 3
            ctx.save();
            ctx.scale(1.1, 1.1);

            // Level 4
            ctx.save();
            ctx.translate(5.0, 5.0);

            // Level 5
            ctx.save();
            ctx.rotate(0.05);

            // Level 6
            ctx.save();
            ctx.scale(0.95, 0.95);

            // Level 7
            ctx.save();
            ctx.translate(3.0, 3.0);

            // Level 8
            ctx.save();
            ctx.rotate(-0.1);

            // Level 9
            ctx.save();
            ctx.scale(1.05, 1.05);

            // Level 10
            ctx.save();
            ctx.translate(2.0, 2.0);

            // Restore all 10 levels
            for _ in 0..10 {
                ctx.restore();
            }
        });
    });

    group.finish();
}

fn bench_save_restore_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/save_restore/batch");

    // Repeated save/restore cycles (not nested)
    for count in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("cycles", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

                b.iter(|| {
                    for i in 0..count {
                        ctx.save();
                        let offset = (i as f32) * 0.1;
                        ctx.translate(black_box(offset), black_box(offset));
                        ctx.restore();
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// IN_LOCAL_COORDINATES (INVERSE MATRIX CACHING) BENCHMARKS
// =============================================================================

fn bench_in_local_coordinates(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/inverse_cache");

    // Single call (cold cache)
    group.bench_function("single_cold", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);

        b.iter(|| {
            // Invalidate cache by changing transform
            ctx.translate(0.001, 0.001);
            let point = ctx.in_local_coordinates(black_box(500.0), black_box(500.0));
            black_box(point);
        });
    });

    // Repeated calls (warm cache)
    group.bench_function("repeated_warm", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);
        // Prime the cache
        let _ = ctx.in_local_coordinates(0.0, 0.0);

        b.iter(|| {
            let point = ctx.in_local_coordinates(black_box(500.0), black_box(500.0));
            black_box(point);
        });
    });

    // Multiple points with warm cache
    for count in [4, 16, 64].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("batch_warm", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                ctx.translate(100.0, 50.0);
                ctx.rotate(PI / 4.0);
                // Prime the cache
                let _ = ctx.in_local_coordinates(0.0, 0.0);

                b.iter(|| {
                    for i in 0..count {
                        let x = (i as f32) * 10.0;
                        let y = (i as f32) * 15.0;
                        let point = ctx.in_local_coordinates(black_box(x), black_box(y));
                        black_box(point);
                    }
                });
            },
        );
    }

    // Compare: with cache invalidation between calls
    group.bench_function("with_invalidation", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        b.iter(|| {
            ctx.translate(0.001, 0.001); // Invalidate cache
            let p1 = ctx.in_local_coordinates(black_box(100.0), black_box(100.0));
            ctx.translate(0.001, 0.001); // Invalidate again
            let p2 = ctx.in_local_coordinates(black_box(200.0), black_box(200.0));
            black_box((p1, p2));
        });
    });

    // Identity matrix (special case - should be fast)
    group.bench_function("identity_matrix", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.reset_transform();

        b.iter(|| {
            let point = ctx.in_local_coordinates(black_box(500.0), black_box(500.0));
            black_box(point);
        });
    });

    group.finish();
}

// =============================================================================
// MAP_POINTS BENCHMARKS
// =============================================================================

fn bench_map_points(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/map_points");

    // Generate test coordinate arrays of various sizes
    fn generate_coords(count: usize) -> Vec<f32> {
        (0..count * 2)
            .map(|i| (i as f32) * 10.0)
            .collect()
    }

    // Test with 4 points (8 floats) - fits in SmallVec inline
    group.bench_function("4_points", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);

        let coords = generate_coords(4);

        b.iter(|| {
            let points = ctx.map_points(black_box(&coords));
            black_box(points);
        });
    });

    // Test with 16 points (32 floats) - exceeds SmallVec inline capacity
    group.bench_function("16_points", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);

        let coords = generate_coords(16);

        b.iter(|| {
            let points = ctx.map_points(black_box(&coords));
            black_box(points);
        });
    });

    // Test with 64 points (128 floats) - significant heap allocation
    group.bench_function("64_points", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(100.0, 50.0);
        ctx.rotate(PI / 4.0);
        ctx.scale(2.0, 1.5);

        let coords = generate_coords(64);

        b.iter(|| {
            let points = ctx.map_points(black_box(&coords));
            black_box(points);
        });
    });

    // Parametric benchmark for various point counts
    for count in [1, 2, 4, 8, 16, 32, 64, 128].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("points", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                ctx.translate(100.0, 50.0);
                ctx.rotate(PI / 6.0);

                let coords = generate_coords(count);

                b.iter(|| {
                    let points = ctx.map_points(black_box(&coords));
                    black_box(points);
                });
            },
        );
    }

    // Identity matrix (should be faster)
    group.bench_function("identity_16_points", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.reset_transform();

        let coords = generate_coords(16);

        b.iter(|| {
            let points = ctx.map_points(black_box(&coords));
            black_box(points);
        });
    });

    // Complex transform
    group.bench_function("complex_transform_16_points", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.translate(500.0, 500.0);
        ctx.rotate(PI / 3.0);
        ctx.scale(2.5, 0.8);
        ctx.translate(-250.0, -250.0);

        let coords = generate_coords(16);

        b.iter(|| {
            let points = ctx.map_points(black_box(&coords));
            black_box(points);
        });
    });

    group.finish();
}

// =============================================================================
// DOMMATRIX OPERATIONS BENCHMARKS
// =============================================================================

fn bench_dom_matrix_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform/dom_matrix");

    // Create DOMMatrix
    group.bench_function("create_identity", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::new();
            black_box(matrix);
        });
    });

    group.bench_function("create_from_2d", |b| {
        b.iter(|| {
            let matrix = DOMMatrix::from_2d(
                black_box(2.0), black_box(0.1),
                black_box(-0.1), black_box(2.0),
                black_box(100.0), black_box(50.0),
            );
            black_box(matrix);
        });
    });

    // DOMMatrix multiply
    group.bench_function("multiply", |b| {
        let m1 = DOMMatrix::from_2d(2.0, 0.0, 0.0, 2.0, 100.0, 50.0);
        let m2 = DOMMatrix::from_2d(
            (PI / 4.0).cos(), (PI / 4.0).sin(),
            -(PI / 4.0).sin(), (PI / 4.0).cos(),
            0.0, 0.0,
        );

        b.iter(|| {
            let result = m1.multiply(black_box(&m2));
            black_box(result);
        });
    });

    // DOMMatrix inverse
    group.bench_function("inverse", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.3, -0.3, 1.5, 100.0, 50.0);

        b.iter(|| {
            let inv = matrix.inverse();
            black_box(inv);
        });
    });

    // DOMMatrix translate method
    group.bench_function("translate_method", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.translate(black_box(100.0), black_box(50.0), black_box(0.0));
            black_box(matrix);
        });
    });

    // DOMMatrix scale method
    group.bench_function("scale_method", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.scale(black_box(2.0), black_box(3.0), black_box(1.0));
            black_box(matrix);
        });
    });

    // DOMMatrix rotate method
    group.bench_function("rotate_method", |b| {
        b.iter(|| {
            let mut matrix = DOMMatrix::new();
            matrix.rotate(black_box(45.0)); // degrees
            black_box(matrix);
        });
    });

    // DOMMatrix to_skia_matrix conversion
    group.bench_function("to_skia_matrix", |b| {
        let matrix = DOMMatrix::from_2d(2.0, 0.1, -0.1, 2.0, 100.0, 50.0);

        b.iter(|| {
            let skia_matrix = matrix.to_skia_matrix();
            black_box(skia_matrix);
        });
    });

    group.finish();
}

// =============================================================================
// CRITERION GROUPS AND MAIN
// =============================================================================

criterion_group!(
    name = translate_benches;
    config = Criterion::default();
    targets = bench_translate_single, bench_translate_batch
);

criterion_group!(
    name = rotate_benches;
    config = Criterion::default();
    targets = bench_rotate_single, bench_rotate_batch
);

criterion_group!(
    name = scale_benches;
    config = Criterion::default();
    targets = bench_scale_single, bench_scale_batch
);

criterion_group!(
    name = transform_benches;
    config = Criterion::default();
    targets = bench_transform_matrix
);

criterion_group!(
    name = set_transform_benches;
    config = Criterion::default();
    targets = bench_set_transform
);

criterion_group!(
    name = chained_benches;
    config = Criterion::default();
    targets = bench_chained_transforms
);

criterion_group!(
    name = save_restore_benches;
    config = Criterion::default();
    targets = bench_save_restore_single, bench_save_restore_nested, bench_save_restore_batch
);

criterion_group!(
    name = inverse_cache_benches;
    config = Criterion::default();
    targets = bench_in_local_coordinates
);

criterion_group!(
    name = map_points_benches;
    config = Criterion::default();
    targets = bench_map_points
);

criterion_group!(
    name = dom_matrix_benches;
    config = Criterion::default();
    targets = bench_dom_matrix_operations
);

criterion_main!(
    translate_benches,
    rotate_benches,
    scale_benches,
    transform_benches,
    set_transform_benches,
    chained_benches,
    save_restore_benches,
    inverse_cache_benches,
    map_points_benches,
    dom_matrix_benches
);
