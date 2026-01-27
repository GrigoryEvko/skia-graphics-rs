//! Comprehensive benchmarks for gradient operations.
//!
//! This benchmark suite measures the performance of gradient creation, color stop
//! insertion, shader generation, and drawing operations to identify bottlenecks
//! and validate O(1) insertion complexity.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, CanvasGradient, Color, DOMMatrix, Dye};

/// Helper to create a test canvas
fn create_canvas(width: f32, height: f32) -> Canvas {
    Canvas::new(width, height).expect("Failed to create canvas")
}

/// Benchmark gradient construction operations
fn bench_gradient_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/creation");

    // Benchmark linear gradient creation
    group.bench_function("linear", |b| {
        b.iter(|| {
            CanvasGradient::linear(
                black_box(0.0),
                black_box(0.0),
                black_box(100.0),
                black_box(100.0),
            )
        });
    });

    // Benchmark radial gradient creation
    group.bench_function("radial", |b| {
        b.iter(|| {
            CanvasGradient::radial(
                black_box(50.0),
                black_box(50.0),
                black_box(0.0),
                black_box(50.0),
                black_box(50.0),
                black_box(100.0),
            )
        });
    });

    // Benchmark conic gradient creation
    group.bench_function("conic", |b| {
        b.iter(|| {
            CanvasGradient::conic(
                black_box(50.0),
                black_box(50.0),
                black_box(0.0),
            )
        });
    });

    // Benchmark all gradient types with various coordinate ranges
    for coords in [(0.0, 0.0, 100.0, 100.0), (0.0, 0.0, 1000.0, 1000.0), (-500.0, -500.0, 500.0, 500.0)] {
        let (x1, y1, x2, y2) = coords;
        let label = format!("({},{})_to_({},{})", x1, y1, x2, y2);

        group.bench_with_input(
            BenchmarkId::new("linear_coords", &label),
            &coords,
            |b, &(x1, y1, x2, y2)| {
                b.iter(|| {
                    CanvasGradient::linear(black_box(x1), black_box(y1), black_box(x2), black_box(y2))
                });
            },
        );
    }

    group.finish();
}

/// Benchmark color stop insertion with varying stop counts
fn bench_add_color_stop(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/add_color_stop");

    // Test few stops (common case)
    group.bench_function("few_stops_2", |b| {
        b.iter(|| {
            let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
            gradient.add_color_stop(black_box(0.0), black_box(Color::RED)).unwrap();
            gradient.add_color_stop(black_box(1.0), black_box(Color::BLUE)).unwrap();
            gradient
        });
    });

    group.bench_function("few_stops_3", |b| {
        b.iter(|| {
            let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
            gradient.add_color_stop(black_box(0.0), black_box(Color::RED)).unwrap();
            gradient.add_color_stop(black_box(0.5), black_box(Color::GREEN)).unwrap();
            gradient.add_color_stop(black_box(1.0), black_box(Color::BLUE)).unwrap();
            gradient
        });
    });

    // Test many stops to verify O(1) insertion complexity
    // The implementation uses Vec::push (O(1) amortized) instead of sorted insertion (O(n))
    for stop_count in [10, 50, 100] {
        group.throughput(Throughput::Elements(stop_count as u64));
        group.bench_with_input(
            BenchmarkId::new("many_stops", stop_count),
            &stop_count,
            |b, &count| {
                b.iter(|| {
                    let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
                    for i in 0..count {
                        let offset = (i as f32) / ((count - 1) as f32);
                        let color = Color::from_argb(255, (i * 2) as u8, (i * 3) as u8, (i * 5) as u8);
                        gradient.add_color_stop(black_box(offset), black_box(color)).unwrap();
                    }
                    gradient
                });
            },
        );
    }

    // Benchmark insertion order independence
    // Stops are added in reverse order to test unsorted insertion
    group.bench_function("reverse_order_10", |b| {
        b.iter(|| {
            let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
            for i in (0..10).rev() {
                let offset = (i as f32) / 9.0;
                gradient.add_color_stop(black_box(offset), black_box(Color::RED)).unwrap();
            }
            gradient
        });
    });

    // Benchmark random order insertion (worst case for sorted insertion)
    group.bench_function("random_order_10", |b| {
        let offsets = [0.5, 0.9, 0.1, 0.7, 0.3, 0.8, 0.2, 0.6, 0.4, 1.0];
        b.iter(|| {
            let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
            for &offset in &offsets {
                gradient.add_color_stop(black_box(offset), black_box(Color::RED)).unwrap();
            }
            gradient
        });
    });

    // Benchmark add_color_stop_str with color parsing
    group.bench_function("with_string_color", |b| {
        b.iter(|| {
            let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
            gradient.add_color_stop_str(black_box(0.0), black_box("red")).unwrap();
            gradient.add_color_stop_str(black_box(0.5), black_box("#00FF00")).unwrap();
            gradient.add_color_stop_str(black_box(1.0), black_box("rgb(0, 0, 255)")).unwrap();
            gradient
        });
    });

    group.finish();
}

/// Benchmark shader generation (includes sorting)
fn bench_shader_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/shader");

    // Pre-create gradients with color stops for shader generation benchmarks

    // Linear gradient shader generation
    group.bench_function("linear_2_stops", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    group.bench_function("linear_5_stops", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(0.25, Color::from_argb(255, 255, 128, 0)).unwrap();
        gradient.add_color_stop(0.5, Color::YELLOW).unwrap();
        gradient.add_color_stop(0.75, Color::GREEN).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    // Radial gradient shader generation
    group.bench_function("radial_2_stops", |b| {
        let mut gradient = CanvasGradient::radial(50.0, 50.0, 0.0, 50.0, 50.0, 100.0);
        gradient.add_color_stop(0.0, Color::WHITE).unwrap();
        gradient.add_color_stop(1.0, Color::BLACK).unwrap();

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    group.bench_function("radial_5_stops", |b| {
        let mut gradient = CanvasGradient::radial(50.0, 50.0, 0.0, 50.0, 50.0, 100.0);
        gradient.add_color_stop(0.0, Color::WHITE).unwrap();
        gradient.add_color_stop(0.25, Color::from_argb(255, 255, 255, 200)).unwrap();
        gradient.add_color_stop(0.5, Color::YELLOW).unwrap();
        gradient.add_color_stop(0.75, Color::from_argb(255, 100, 100, 100)).unwrap();
        gradient.add_color_stop(1.0, Color::BLACK).unwrap();

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    // Conic gradient shader generation
    group.bench_function("conic_2_stops", |b| {
        let mut gradient = CanvasGradient::conic(50.0, 50.0, 0.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::RED).unwrap();

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    group.bench_function("conic_6_stops_rainbow", |b| {
        let mut gradient = CanvasGradient::conic(50.0, 50.0, 0.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(0.17, Color::from_argb(255, 255, 165, 0)).unwrap(); // orange
        gradient.add_color_stop(0.33, Color::YELLOW).unwrap();
        gradient.add_color_stop(0.5, Color::GREEN).unwrap();
        gradient.add_color_stop(0.67, Color::BLUE).unwrap();
        gradient.add_color_stop(0.83, Color::from_argb(255, 75, 0, 130)).unwrap(); // indigo
        gradient.add_color_stop(1.0, Color::from_argb(255, 238, 130, 238)).unwrap(); // violet

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    // Benchmark shader generation with many stops (tests sorting overhead)
    for stop_count in [10, 50, 100] {
        group.bench_with_input(
            BenchmarkId::new("linear_many_stops", stop_count),
            &stop_count,
            |b, &count| {
                let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
                for i in 0..count {
                    let offset = (i as f32) / ((count - 1) as f32);
                    let color = Color::from_argb(255, (i * 2) as u8, (i * 3) as u8, (i * 5) as u8);
                    gradient.add_color_stop(offset, color).unwrap();
                }

                b.iter(|| {
                    black_box(gradient.shader())
                });
            },
        );
    }

    // Benchmark shader generation with unsorted stops (tests sorting performance)
    group.bench_function("linear_unsorted_20_stops", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        // Add stops in random order
        let offsets = [0.5, 0.9, 0.1, 0.7, 0.3, 0.8, 0.2, 0.6, 0.4, 1.0,
                      0.55, 0.95, 0.15, 0.75, 0.35, 0.85, 0.25, 0.65, 0.45, 0.05];
        for &offset in &offsets {
            gradient.add_color_stop(offset, Color::RED).unwrap();
        }

        b.iter(|| {
            black_box(gradient.shader())
        });
    });

    group.finish();
}

/// Benchmark drawing operations with gradient vs solid color
fn bench_gradient_drawing(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/drawing");

    // Baseline: drawing with solid color
    group.bench_function("fill_rect_solid_color", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        ctx.set_fill_style_string("blue");

        b.iter(|| {
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Linear gradient fill
    group.bench_function("fill_rect_linear_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 200.0, 200.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Radial gradient fill
    group.bench_function("fill_rect_radial_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::radial(100.0, 100.0, 0.0, 100.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::WHITE).unwrap();
        gradient.add_color_stop(1.0, Color::BLACK).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Conic gradient fill
    group.bench_function("fill_rect_conic_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::conic(100.0, 100.0, 0.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(0.33, Color::GREEN).unwrap();
        gradient.add_color_stop(0.66, Color::BLUE).unwrap();
        gradient.add_color_stop(1.0, Color::RED).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Multi-stop gradient fill
    group.bench_function("fill_rect_multi_stop_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 200.0, 200.0);
        for i in 0..20 {
            let offset = (i as f32) / 19.0;
            let color = Color::from_argb(255, (i * 12) as u8, (255 - i * 12) as u8, 128);
            gradient.add_color_stop(offset, color).unwrap();
        }
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Stroke with gradient
    group.bench_function("stroke_rect_linear_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 200.0, 200.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_stroke_style(Dye::Gradient(gradient.clone()));
        ctx.set_line_width(5.0);

        b.iter(|| {
            ctx.stroke_rect(black_box(10.0), black_box(10.0), black_box(200.0), black_box(200.0));
        });
    });

    // Various fill sizes with gradient
    for size in [50.0, 200.0, 500.0] {
        group.bench_with_input(
            BenchmarkId::new("fill_rect_size", size as u32),
            &size,
            |b, &size| {
                let mut canvas = create_canvas(600.0, 600.0);
                let ctx = canvas.get_context_2d();
                let mut gradient = CanvasGradient::linear(0.0, 0.0, size, size);
                gradient.add_color_stop(0.0, Color::RED).unwrap();
                gradient.add_color_stop(1.0, Color::BLUE).unwrap();
                ctx.set_fill_style_gradient(&gradient);

                b.iter(|| {
                    ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(size), black_box(size));
                });
            },
        );
    }

    group.finish();
}

/// Benchmark gradient with transform operations
fn bench_gradient_with_transform(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/transform");

    // Drawing gradient with context transform
    group.bench_function("fill_with_rotation", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.save();
            ctx.translate(250.0, 250.0);
            ctx.rotate(black_box(0.5));
            ctx.translate(-50.0, -50.0);
            ctx.fill_rect(0.0, 0.0, 100.0, 100.0);
            ctx.restore();
        });
    });

    // Drawing gradient with scale transform
    group.bench_function("fill_with_scale", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.save();
            ctx.scale(black_box(2.0), black_box(2.0));
            ctx.fill_rect(10.0, 10.0, 100.0, 100.0);
            ctx.restore();
        });
    });

    // Drawing gradient with matrix transform
    group.bench_function("fill_with_matrix", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_fill_style_gradient(&gradient);
        let matrix = DOMMatrix::from_2d(1.0, 0.2, 0.2, 1.0, 50.0, 50.0);

        b.iter(|| {
            ctx.save();
            ctx.set_transform_matrix(&matrix);
            ctx.fill_rect(0.0, 0.0, 100.0, 100.0);
            ctx.restore();
        });
    });

    // Complex transform chain with gradient
    group.bench_function("fill_with_complex_transform", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(0.5, Color::GREEN).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();
        ctx.set_fill_style_gradient(&gradient);

        b.iter(|| {
            ctx.save();
            ctx.translate(250.0, 250.0);
            ctx.rotate(black_box(0.785)); // 45 degrees
            ctx.scale(1.5, 0.75);
            ctx.translate(-50.0, -50.0);
            ctx.fill_rect(0.0, 0.0, 100.0, 100.0);
            ctx.restore();
        });
    });

    group.finish();
}

/// Benchmark gradient utility methods
fn bench_gradient_utils(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/utils");

    // is_opaque check
    group.bench_function("is_opaque_true", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();

        b.iter(|| {
            black_box(gradient.is_opaque())
        });
    });

    group.bench_function("is_opaque_false", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::from_argb(128, 255, 0, 0)).unwrap();
        gradient.add_color_stop(1.0, Color::from_argb(128, 0, 0, 255)).unwrap();

        b.iter(|| {
            black_box(gradient.is_opaque())
        });
    });

    group.bench_function("is_opaque_many_stops", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        for i in 0..50 {
            let offset = (i as f32) / 49.0;
            gradient.add_color_stop(offset, Color::from_argb(255, i as u8 * 5, 128, 255 - i as u8 * 5)).unwrap();
        }

        b.iter(|| {
            black_box(gradient.is_opaque())
        });
    });

    // gradient_type check
    group.bench_function("gradient_type", |b| {
        let gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);

        b.iter(|| {
            black_box(gradient.gradient_type())
        });
    });

    // Clone performance
    group.bench_function("clone_small", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();

        b.iter(|| {
            black_box(gradient.clone())
        });
    });

    group.bench_function("clone_large", |b| {
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        for i in 0..100 {
            let offset = (i as f32) / 99.0;
            gradient.add_color_stop(offset, Color::RED).unwrap();
        }

        b.iter(|| {
            black_box(gradient.clone())
        });
    });

    group.finish();
}

/// Benchmark end-to-end gradient workflow
fn bench_gradient_workflow(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/workflow");

    // Complete workflow: create, add stops, apply, draw
    group.bench_function("complete_linear_workflow", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();

        b.iter(|| {
            let mut gradient = CanvasGradient::linear(
                black_box(0.0), black_box(0.0),
                black_box(200.0), black_box(200.0)
            );
            gradient.add_color_stop(0.0, Color::RED).unwrap();
            gradient.add_color_stop(0.5, Color::GREEN).unwrap();
            gradient.add_color_stop(1.0, Color::BLUE).unwrap();
            ctx.set_fill_style_gradient(&gradient);
            ctx.fill_rect(10.0, 10.0, 200.0, 200.0);
        });
    });

    group.bench_function("complete_radial_workflow", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();

        b.iter(|| {
            let mut gradient = CanvasGradient::radial(
                black_box(100.0), black_box(100.0), black_box(0.0),
                black_box(100.0), black_box(100.0), black_box(100.0)
            );
            gradient.add_color_stop(0.0, Color::WHITE).unwrap();
            gradient.add_color_stop(1.0, Color::BLACK).unwrap();
            ctx.set_fill_style_gradient(&gradient);
            ctx.fill_rect(10.0, 10.0, 180.0, 180.0);
        });
    });

    group.bench_function("complete_conic_workflow", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();

        b.iter(|| {
            let mut gradient = CanvasGradient::conic(
                black_box(100.0), black_box(100.0), black_box(0.0)
            );
            gradient.add_color_stop(0.0, Color::RED).unwrap();
            gradient.add_color_stop(0.33, Color::GREEN).unwrap();
            gradient.add_color_stop(0.66, Color::BLUE).unwrap();
            gradient.add_color_stop(1.0, Color::RED).unwrap();
            ctx.set_fill_style_gradient(&gradient);
            ctx.fill_rect(10.0, 10.0, 180.0, 180.0);
        });
    });

    // Reusing gradient (common pattern)
    group.bench_function("reuse_gradient", |b| {
        let mut canvas = create_canvas(500.0, 500.0);
        let ctx = canvas.get_context_2d();
        let mut gradient = CanvasGradient::linear(0.0, 0.0, 100.0, 100.0);
        gradient.add_color_stop(0.0, Color::RED).unwrap();
        gradient.add_color_stop(1.0, Color::BLUE).unwrap();

        b.iter(|| {
            ctx.set_fill_style_gradient(&gradient);
            ctx.fill_rect(black_box(10.0), black_box(10.0), black_box(100.0), black_box(100.0));
            ctx.fill_rect(black_box(120.0), black_box(10.0), black_box(100.0), black_box(100.0));
            ctx.fill_rect(black_box(10.0), black_box(120.0), black_box(100.0), black_box(100.0));
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_gradient_creation,
    bench_add_color_stop,
    bench_shader_generation,
    bench_gradient_drawing,
    bench_gradient_with_transform,
    bench_gradient_utils,
    bench_gradient_workflow,
);

criterion_main!(benches);
