//! Comprehensive benchmarks for Context2D drawing operations
//!
//! This benchmark suite tests the performance of core Context2D drawing operations
//! including fill_rect, stroke_rect, clear_rect, fill, stroke, clip, gradients,
//! and patterns.
//!
//! Run with: cargo bench --bench context_drawing_bench
//!
//! Benchmark groups:
//! - fill_rect: Single and batch rectangle fill operations
//! - stroke_rect: Rectangle stroke with various line widths
//! - clear_rect: Rectangle clearing operations
//! - fill: Path fill with simple and complex paths
//! - stroke: Path stroke with various configurations
//! - clip: Clipping operations with different complexities
//! - gradient: Gradient fill vs solid color comparison
//! - pattern: Pattern fill operations

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Context2D, Path2D};
use skia_graphics_rs::context::Dye;
use skia_safe::PathFillType;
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

/// Create a simple rectangular path (4 vertices, 4 edges)
fn create_simple_path() -> Path2D {
    let mut path = Path2D::new();
    path.rect(10.0, 10.0, 100.0, 100.0);
    path
}

/// Create a moderately complex path (star shape, 10 vertices)
fn create_star_path(cx: f32, cy: f32, outer: f32, inner: f32, points: usize) -> Path2D {
    let mut path = Path2D::new();
    let angle_step = PI / points as f32;

    for i in 0..(points * 2) {
        let radius = if i % 2 == 0 { outer } else { inner };
        let angle = (i as f32) * angle_step - PI / 2.0;
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;

        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close();
    path
}

/// Create a complex path with many curves (spiral with bezier segments)
fn create_complex_path(segments: usize) -> Path2D {
    let mut path = Path2D::new();
    let center = 250.0;

    path.move_to(center, center);

    for i in 0..segments {
        let t = i as f32 / segments as f32;
        let angle = t * 6.0 * PI;
        let radius = 10.0 + t * 200.0;

        let x1 = center + (angle + 0.3).cos() * (radius * 0.7);
        let y1 = center + (angle + 0.3).sin() * (radius * 0.7);
        let x2 = center + (angle + 0.6).cos() * (radius * 0.9);
        let y2 = center + (angle + 0.6).sin() * (radius * 0.9);
        let x = center + angle.cos() * radius;
        let y = center + angle.sin() * radius;

        path.cubic_to(
            skia_safe::Point::new(x1, y1),
            skia_safe::Point::new(x2, y2),
            skia_safe::Point::new(x, y),
        );
    }
    path
}

/// Create a path with many straight line segments
fn create_polygon_path(vertices: usize) -> Path2D {
    let mut path = Path2D::new();
    let center = 250.0;
    let radius = 200.0;

    for i in 0..vertices {
        let angle = (i as f32 / vertices as f32) * 2.0 * PI;
        let x = center + angle.cos() * radius;
        let y = center + angle.sin() * radius;

        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close();
    path
}

// =============================================================================
// FILL_RECT BENCHMARKS
// =============================================================================

fn bench_fill_rect_single(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_rect/single");

    // Benchmark different rectangle sizes
    for size in [10.0, 50.0, 100.0, 250.0, 500.0].iter() {
        group.throughput(Throughput::Elements(1));
        group.bench_with_input(
            BenchmarkId::new("size", size),
            size,
            |b, &size| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                ctx.set_fill_style("blue".into());

                b.iter(|| {
                    ctx.fill_rect(
                        black_box(100.0),
                        black_box(100.0),
                        black_box(size),
                        black_box(size),
                    );
                });
            },
        );
    }

    group.finish();
}

fn bench_fill_rect_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_rect/batch");

    // Benchmark batch operations with different counts
    for count in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*count as u64));
        group.bench_with_input(
            BenchmarkId::new("count", count),
            count,
            |b, &count| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                ctx.set_fill_style("red".into());

                b.iter(|| {
                    for i in 0..count {
                        let offset = (i as f32 * 7.0) % 900.0;
                        ctx.fill_rect(
                            black_box(offset),
                            black_box(offset),
                            black_box(50.0),
                            black_box(50.0),
                        );
                    }
                });
            },
        );
    }

    group.finish();
}

fn bench_fill_rect_overlapping(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill_rect/overlapping");

    // Benchmark overlapping rectangles (tests blend operations)
    group.throughput(Throughput::Elements(100));
    group.bench_function("100_overlapping", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("rgba(255, 0, 0, 0.5)".into());

        b.iter(|| {
            for i in 0..100 {
                let offset = i as f32 * 3.0;
                ctx.fill_rect(
                    black_box(offset),
                    black_box(offset),
                    black_box(100.0),
                    black_box(100.0),
                );
            }
        });
    });

    group.finish();
}

// =============================================================================
// STROKE_RECT BENCHMARKS
// =============================================================================

fn bench_stroke_rect(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke_rect");

    // Benchmark different line widths
    for line_width in [1.0, 2.0, 5.0, 10.0, 20.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("line_width", line_width),
            line_width,
            |b, &line_width| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                ctx.set_stroke_style("black".into());
                ctx.set_line_width(line_width);

                b.iter(|| {
                    ctx.stroke_rect(
                        black_box(50.0),
                        black_box(50.0),
                        black_box(200.0),
                        black_box(200.0),
                    );
                });
            },
        );
    }

    // Benchmark with dashed lines
    group.bench_function("dashed", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.set_stroke_style("black".into());
        ctx.set_line_width(2.0);
        ctx.set_line_dash(vec![5.0, 5.0]);

        b.iter(|| {
            ctx.stroke_rect(
                black_box(50.0),
                black_box(50.0),
                black_box(200.0),
                black_box(200.0),
            );
        });
    });

    // Benchmark batch stroke_rect
    group.throughput(Throughput::Elements(100));
    group.bench_function("batch_100", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.set_stroke_style("green".into());
        ctx.set_line_width(2.0);

        b.iter(|| {
            for i in 0..100 {
                let offset = (i as f32 * 9.0) % 800.0;
                ctx.stroke_rect(
                    black_box(offset),
                    black_box(offset),
                    black_box(100.0),
                    black_box(100.0),
                );
            }
        });
    });

    group.finish();
}

// =============================================================================
// CLEAR_RECT BENCHMARKS
// =============================================================================

fn bench_clear_rect(c: &mut Criterion) {
    let mut group = c.benchmark_group("clear_rect");

    // Benchmark different clear sizes
    for size in [50.0, 100.0, 250.0, 500.0, 1000.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("size", size),
            size,
            |b, &size| {
                let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
                // Fill canvas first so clear_rect has something to clear
                ctx.set_fill_style("blue".into());
                ctx.fill_rect(0.0, 0.0, 1000.0, 1000.0);

                b.iter(|| {
                    ctx.clear_rect(
                        black_box(0.0),
                        black_box(0.0),
                        black_box(size),
                        black_box(size),
                    );
                });
            },
        );
    }

    // Benchmark full canvas clear (common operation)
    group.bench_function("full_canvas", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);
        ctx.set_fill_style("red".into());

        b.iter(|| {
            // Fill and clear cycle
            ctx.fill_rect(0.0, 0.0, 1000.0, 1000.0);
            ctx.clear_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(1000.0),
                black_box(1000.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// FILL PATH BENCHMARKS
// =============================================================================

fn bench_fill_simple_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill/simple_path");

    // Rectangle path
    group.bench_function("rectangle", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let path = create_simple_path();
        ctx.set_fill_style("purple".into());

        b.iter(|| {
            ctx.fill_path(black_box(&path));
        });
    });

    // Triangle path
    group.bench_function("triangle", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut path = Path2D::new();
        path.move_to(250.0, 50.0);
        path.line_to(50.0, 450.0);
        path.line_to(450.0, 450.0);
        path.close();
        ctx.set_fill_style("orange".into());

        b.iter(|| {
            ctx.fill_path(black_box(&path));
        });
    });

    // Star path (10 vertices)
    group.bench_function("star_10pt", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let path = create_star_path(250.0, 250.0, 200.0, 80.0, 5);
        ctx.set_fill_style("gold".into());

        b.iter(|| {
            ctx.fill_path(black_box(&path));
        });
    });

    group.finish();
}

fn bench_fill_complex_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill/complex_path");

    // Polygon with varying vertex counts
    for vertices in [10, 50, 100, 500].iter() {
        group.bench_with_input(
            BenchmarkId::new("polygon_vertices", vertices),
            vertices,
            |b, &vertices| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                let path = create_polygon_path(vertices);
                ctx.set_fill_style("teal".into());

                b.iter(|| {
                    ctx.fill_path(black_box(&path));
                });
            },
        );
    }

    // Complex bezier path with varying segment counts
    for segments in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("bezier_segments", segments),
            segments,
            |b, &segments| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                let path = create_complex_path(segments);
                ctx.set_fill_style("coral".into());

                b.iter(|| {
                    ctx.fill_path(black_box(&path));
                });
            },
        );
    }

    group.finish();
}

fn bench_fill_current_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("fill/current_path");

    // Build and fill path using context's current path
    group.bench_function("build_and_fill", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("navy".into());

        b.iter(|| {
            ctx.begin_path();
            ctx.move_to(100.0, 100.0);
            ctx.line_to(400.0, 100.0);
            ctx.line_to(400.0, 400.0);
            ctx.line_to(100.0, 400.0);
            ctx.close_path();
            ctx.fill();
        });
    });

    // Build arc and fill
    group.bench_function("arc_fill", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("crimson".into());

        b.iter(|| {
            ctx.begin_path();
            ctx.arc(250.0, 250.0, 100.0, 0.0, 2.0 * PI, false);
            ctx.fill();
        });
    });

    group.finish();
}

// =============================================================================
// STROKE PATH BENCHMARKS
// =============================================================================

fn bench_stroke_line_widths(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke/line_width");

    let path = create_star_path(250.0, 250.0, 200.0, 80.0, 5);

    for line_width in [0.5, 1.0, 2.0, 5.0, 10.0, 20.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("width", format!("{:.1}", line_width)),
            line_width,
            |b, &line_width| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                ctx.set_stroke_style("black".into());
                ctx.set_line_width(line_width);

                b.iter(|| {
                    ctx.stroke_path(black_box(&path));
                });
            },
        );
    }

    group.finish();
}

fn bench_stroke_line_caps(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke/line_cap");

    use skia_safe::paint::Cap;

    for cap in [Cap::Butt, Cap::Round, Cap::Square].iter() {
        let cap_name = match cap {
            Cap::Butt => "butt",
            Cap::Round => "round",
            Cap::Square => "square",
        };

        group.bench_with_input(
            BenchmarkId::new("cap", cap_name),
            cap,
            |b, &cap| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                ctx.set_stroke_style("blue".into());
                ctx.set_line_width(10.0);
                ctx.set_line_cap(cap);

                let mut path = Path2D::new();
                path.move_to(50.0, 250.0);
                path.line_to(450.0, 250.0);

                b.iter(|| {
                    ctx.stroke_path(black_box(&path));
                });
            },
        );
    }

    group.finish();
}

fn bench_stroke_line_joins(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke/line_join");

    use skia_safe::paint::Join;

    let path = create_star_path(250.0, 250.0, 200.0, 80.0, 5);

    for join in [Join::Miter, Join::Round, Join::Bevel].iter() {
        let join_name = match join {
            Join::Miter => "miter",
            Join::Round => "round",
            Join::Bevel => "bevel",
        };

        group.bench_with_input(
            BenchmarkId::new("join", join_name),
            join,
            |b, &join| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                ctx.set_stroke_style("green".into());
                ctx.set_line_width(15.0);
                ctx.set_line_join(join);

                b.iter(|| {
                    ctx.stroke_path(black_box(&path));
                });
            },
        );
    }

    group.finish();
}

fn bench_stroke_dashed(c: &mut Criterion) {
    let mut group = c.benchmark_group("stroke/dashed");

    let path = create_polygon_path(20);

    // Different dash patterns
    let patterns: Vec<(&str, Vec<f32>)> = vec![
        ("short", vec![2.0, 2.0]),
        ("medium", vec![10.0, 5.0]),
        ("long", vec![20.0, 10.0]),
        ("complex", vec![10.0, 5.0, 2.0, 5.0]),
    ];

    for (name, pattern) in patterns.iter() {
        group.bench_with_input(
            BenchmarkId::new("pattern", name),
            pattern,
            |b, pattern| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                ctx.set_stroke_style("purple".into());
                ctx.set_line_width(3.0);
                ctx.set_line_dash(pattern.clone());

                b.iter(|| {
                    ctx.stroke_path(black_box(&path));
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// CLIP BENCHMARKS
// =============================================================================

fn bench_clip_rect(c: &mut Criterion) {
    let mut group = c.benchmark_group("clip/rect");

    // Simple rectangular clip
    group.bench_function("simple", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("red".into());

        b.iter(|| {
            ctx.save();
            ctx.begin_path();
            ctx.rect(100.0, 100.0, 300.0, 300.0);
            ctx.clip();
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    // Nested rectangular clips
    group.bench_function("nested_3", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("blue".into());

        b.iter(|| {
            ctx.save();

            ctx.begin_path();
            ctx.rect(50.0, 50.0, 400.0, 400.0);
            ctx.clip();

            ctx.begin_path();
            ctx.rect(100.0, 100.0, 300.0, 300.0);
            ctx.clip();

            ctx.begin_path();
            ctx.rect(150.0, 150.0, 200.0, 200.0);
            ctx.clip();

            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    group.finish();
}

fn bench_clip_complex(c: &mut Criterion) {
    let mut group = c.benchmark_group("clip/complex");

    // Circular clip
    group.bench_function("circle", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("green".into());

        b.iter(|| {
            ctx.save();
            ctx.begin_path();
            ctx.arc(250.0, 250.0, 150.0, 0.0, 2.0 * PI, false);
            ctx.clip();
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    // Star clip
    group.bench_function("star", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let star = create_star_path(250.0, 250.0, 200.0, 80.0, 5);
        ctx.set_fill_style("yellow".into());

        b.iter(|| {
            ctx.save();
            // Use the underlying skia path for clipping
            ctx.clip_path(Some(black_box(star.path.clone())), PathFillType::Winding);
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    // Complex polygon clip
    group.bench_function("polygon_100", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let polygon = create_polygon_path(100);
        ctx.set_fill_style("orange".into());

        b.iter(|| {
            ctx.save();
            // Use the underlying skia path for clipping
            ctx.clip_path(Some(black_box(polygon.path.clone())), PathFillType::Winding);
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    group.finish();
}

fn bench_clip_fill_rule(c: &mut Criterion) {
    let mut group = c.benchmark_group("clip/fill_rule");

    use skia_safe::PathFillType;

    // Overlapping rectangles to demonstrate fill rule differences
    group.bench_function("nonzero", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("cyan".into());

        b.iter(|| {
            ctx.save();
            ctx.begin_path();
            ctx.rect(100.0, 100.0, 300.0, 200.0);
            ctx.rect(150.0, 150.0, 200.0, 200.0);
            ctx.clip(); // nonzero is default
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    group.bench_function("evenodd", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("magenta".into());

        b.iter(|| {
            ctx.save();
            ctx.begin_path();
            ctx.rect(100.0, 100.0, 300.0, 200.0);
            ctx.rect(150.0, 150.0, 200.0, 200.0);
            ctx.clip_with_rule(PathFillType::EvenOdd);
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    group.finish();
}

// =============================================================================
// GRADIENT BENCHMARKS
// =============================================================================

fn bench_gradient_vs_solid(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/vs_solid");

    // Solid color fill (baseline)
    group.bench_function("solid_color", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("blue".into());

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Linear gradient fill
    group.bench_function("linear_gradient", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut gradient = ctx.create_linear_gradient(0.0, 0.0, 500.0, 500.0);
        gradient.add_color_stop_str(0.0, "red").unwrap();
        gradient.add_color_stop_str(1.0, "blue").unwrap();
        ctx.set_fill_style(Dye::Gradient(gradient));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Radial gradient fill
    group.bench_function("radial_gradient", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut gradient = ctx.create_radial_gradient(250.0, 250.0, 0.0, 250.0, 250.0, 250.0);
        gradient.add_color_stop_str(0.0, "white").unwrap();
        gradient.add_color_stop_str(1.0, "black").unwrap();
        ctx.set_fill_style(Dye::Gradient(gradient));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Conic gradient fill
    group.bench_function("conic_gradient", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut gradient = ctx.create_conic_gradient(0.0, 250.0, 250.0);
        gradient.add_color_stop_str(0.0, "red").unwrap();
        gradient.add_color_stop_str(0.33, "green").unwrap();
        gradient.add_color_stop_str(0.66, "blue").unwrap();
        gradient.add_color_stop_str(1.0, "red").unwrap();
        ctx.set_fill_style(Dye::Gradient(gradient));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    group.finish();
}

fn bench_gradient_color_stops(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/color_stops");

    // Gradient with varying number of color stops
    for stops in [2, 5, 10, 20].iter() {
        group.bench_with_input(
            BenchmarkId::new("stops", stops),
            stops,
            |b, &stops| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);
                let mut gradient = ctx.create_linear_gradient(0.0, 0.0, 500.0, 0.0);

                for i in 0..stops {
                    let t = i as f32 / (stops - 1) as f32;
                    let r = ((t * 255.0) as u8).to_string();
                    let g = (((1.0 - t) * 255.0) as u8).to_string();
                    let color = format!("rgb({}, {}, 128)", r, g);
                    gradient.add_color_stop_str(t, &color).unwrap();
                }

                ctx.set_fill_style(Dye::Gradient(gradient));

                b.iter(|| {
                    ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
                });
            },
        );
    }

    group.finish();
}

fn bench_gradient_with_path(c: &mut Criterion) {
    let mut group = c.benchmark_group("gradient/with_path");

    let star = create_star_path(250.0, 250.0, 200.0, 80.0, 5);
    let complex = create_complex_path(50);

    // Linear gradient on star path
    group.bench_function("linear_star", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut gradient = ctx.create_linear_gradient(50.0, 50.0, 450.0, 450.0);
        gradient.add_color_stop_str(0.0, "gold").unwrap();
        gradient.add_color_stop_str(1.0, "darkorange").unwrap();
        ctx.set_fill_style(Dye::Gradient(gradient));

        b.iter(|| {
            ctx.fill_path(black_box(&star));
        });
    });

    // Radial gradient on complex path
    group.bench_function("radial_complex", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let mut gradient = ctx.create_radial_gradient(250.0, 250.0, 0.0, 250.0, 250.0, 200.0);
        gradient.add_color_stop_str(0.0, "white").unwrap();
        gradient.add_color_stop_str(0.5, "lightblue").unwrap();
        gradient.add_color_stop_str(1.0, "darkblue").unwrap();
        ctx.set_fill_style(Dye::Gradient(gradient));

        b.iter(|| {
            ctx.fill_path(black_box(&complex));
        });
    });

    group.finish();
}

// =============================================================================
// PATTERN BENCHMARKS
// =============================================================================

fn bench_pattern_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/creation");

    // Create pattern from another canvas
    group.bench_function("from_canvas", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        b.iter(|| {
            // Create a small canvas for the pattern
            let mut pattern_canvas = Canvas::new(20.0, 20.0).unwrap();
            let pattern_ctx = pattern_canvas.get_context_2d();
            pattern_ctx.set_fill_style("red".into());
            pattern_ctx.fill_rect(0.0, 0.0, 10.0, 10.0);
            pattern_ctx.set_fill_style("blue".into());
            pattern_ctx.fill_rect(10.0, 10.0, 10.0, 10.0);

            let _pattern = ctx.create_pattern(
                skia_graphics_rs::context::PatternSource::Context(pattern_ctx),
                "repeat"
            );
        });
    });

    // Create pattern from ImageData
    group.bench_function("from_image_data", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        // Create checkerboard pattern data
        let mut data = vec![0u8; 4 * 4 * 4]; // 4x4 RGBA
        for y in 0..4 {
            for x in 0..4 {
                let i = (y * 4 + x) * 4;
                let is_black = (x + y) % 2 == 0;
                data[i] = if is_black { 0 } else { 255 };
                data[i + 1] = if is_black { 0 } else { 255 };
                data[i + 2] = if is_black { 0 } else { 255 };
                data[i + 3] = 255;
            }
        }

        let image_data = skia_graphics_rs::ImageData::from_buffer(
            &data, 4, Some(4),
            skia_safe::ColorType::RGBA8888,
            skia_safe::ColorSpace::new_srgb()
        ).unwrap();

        b.iter(|| {
            let _pattern = ctx.create_pattern(
                skia_graphics_rs::context::PatternSource::ImageData(black_box(&image_data)),
                "repeat"
            );
        });
    });

    group.finish();
}

fn bench_pattern_fill(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/fill");

    // Pattern fill vs solid fill
    group.bench_function("solid_baseline", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("blue".into());

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Small pattern (high repeat count)
    group.bench_function("small_pattern_10x10", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(10.0, 10.0).unwrap();
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("red".into());
        pattern_ctx.fill_rect(0.0, 0.0, 5.0, 5.0);
        pattern_ctx.set_fill_style("white".into());
        pattern_ctx.fill_rect(5.0, 5.0, 5.0, 5.0);

        let pattern = ctx.create_pattern(
            skia_graphics_rs::context::PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Medium pattern
    group.bench_function("medium_pattern_50x50", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(50.0, 50.0).unwrap();
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("green".into());
        pattern_ctx.fill_rect(0.0, 0.0, 25.0, 25.0);
        pattern_ctx.set_fill_style("yellow".into());
        pattern_ctx.fill_rect(25.0, 25.0, 25.0, 25.0);

        let pattern = ctx.create_pattern(
            skia_graphics_rs::context::PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Large pattern (low repeat count)
    group.bench_function("large_pattern_100x100", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(100.0, 100.0).unwrap();
        let pattern_ctx = pattern_canvas.get_context_2d();
        // Draw a more complex pattern
        pattern_ctx.set_fill_style("purple".into());
        pattern_ctx.fill_rect(0.0, 0.0, 100.0, 100.0);
        pattern_ctx.set_fill_style("pink".into());
        pattern_ctx.begin_path();
        pattern_ctx.arc(50.0, 50.0, 30.0, 0.0, 2.0 * PI, false);
        pattern_ctx.fill();

        let pattern = ctx.create_pattern(
            skia_graphics_rs::context::PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    group.finish();
}

fn bench_pattern_repeat_modes(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/repeat_modes");

    let modes = ["repeat", "repeat-x", "repeat-y", "no-repeat"];

    for mode in modes.iter() {
        group.bench_with_input(
            BenchmarkId::new("mode", mode),
            mode,
            |b, mode| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);

                let mut pattern_canvas = Canvas::new(50.0, 50.0).unwrap();
                let pattern_ctx = pattern_canvas.get_context_2d();
                pattern_ctx.set_fill_style("teal".into());
                pattern_ctx.fill_rect(0.0, 0.0, 50.0, 50.0);
                pattern_ctx.set_fill_style("white".into());
                pattern_ctx.fill_rect(10.0, 10.0, 30.0, 30.0);

                let pattern = ctx.create_pattern(
                    skia_graphics_rs::context::PatternSource::Context(pattern_ctx),
                    mode
                ).unwrap();
                ctx.set_fill_style(Dye::Pattern(pattern));

                b.iter(|| {
                    ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// COMBINED OPERATION BENCHMARKS
// =============================================================================

fn bench_combined_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("combined");

    // Typical drawing scenario: multiple shapes with different styles
    group.bench_function("mixed_shapes", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 600.0);

        b.iter(|| {
            // Background
            ctx.set_fill_style("white".into());
            ctx.fill_rect(0.0, 0.0, 800.0, 600.0);

            // Rectangles
            ctx.set_fill_style("blue".into());
            ctx.fill_rect(50.0, 50.0, 100.0, 100.0);
            ctx.fill_rect(200.0, 50.0, 100.0, 100.0);

            // Stroked rectangles
            ctx.set_stroke_style("red".into());
            ctx.set_line_width(3.0);
            ctx.stroke_rect(350.0, 50.0, 100.0, 100.0);

            // Circles
            ctx.set_fill_style("green".into());
            ctx.begin_path();
            ctx.arc(100.0, 300.0, 50.0, 0.0, 2.0 * PI, false);
            ctx.fill();

            // Path
            ctx.set_stroke_style("purple".into());
            ctx.begin_path();
            ctx.move_to(400.0, 200.0);
            ctx.line_to(500.0, 300.0);
            ctx.line_to(400.0, 400.0);
            ctx.stroke();
        });
    });

    // Scene with gradients and clipping
    group.bench_function("scene_with_effects", |b| {
        let (_canvas, ctx) = setup_canvas(800.0, 600.0);

        b.iter(|| {
            // Gradient background
            let mut bg = ctx.create_linear_gradient(0.0, 0.0, 0.0, 600.0);
            bg.add_color_stop_str(0.0, "#87CEEB").unwrap();
            bg.add_color_stop_str(1.0, "#228B22").unwrap();
            ctx.set_fill_style(Dye::Gradient(bg));
            ctx.fill_rect(0.0, 0.0, 800.0, 600.0);

            // Sun with radial gradient
            let mut sun = ctx.create_radial_gradient(650.0, 100.0, 0.0, 650.0, 100.0, 80.0);
            sun.add_color_stop_str(0.0, "yellow").unwrap();
            sun.add_color_stop_str(1.0, "orange").unwrap();
            ctx.set_fill_style(Dye::Gradient(sun));
            ctx.begin_path();
            ctx.arc(650.0, 100.0, 80.0, 0.0, 2.0 * PI, false);
            ctx.fill();

            // Clipped shape
            ctx.save();
            ctx.begin_path();
            ctx.rect(100.0, 200.0, 200.0, 200.0);
            ctx.clip();
            ctx.set_fill_style("rgba(255, 0, 0, 0.5)".into());
            ctx.begin_path();
            ctx.arc(200.0, 300.0, 150.0, 0.0, 2.0 * PI, false);
            ctx.fill();
            ctx.restore();
        });
    });

    group.finish();
}

// =============================================================================
// CRITERION GROUPS AND MAIN
// =============================================================================

criterion_group!(
    name = fill_rect_benches;
    config = Criterion::default();
    targets = bench_fill_rect_single, bench_fill_rect_batch, bench_fill_rect_overlapping
);

criterion_group!(
    name = stroke_rect_benches;
    config = Criterion::default();
    targets = bench_stroke_rect
);

criterion_group!(
    name = clear_rect_benches;
    config = Criterion::default();
    targets = bench_clear_rect
);

criterion_group!(
    name = fill_benches;
    config = Criterion::default();
    targets = bench_fill_simple_path, bench_fill_complex_path, bench_fill_current_path
);

criterion_group!(
    name = stroke_benches;
    config = Criterion::default();
    targets = bench_stroke_line_widths, bench_stroke_line_caps, bench_stroke_line_joins, bench_stroke_dashed
);

criterion_group!(
    name = clip_benches;
    config = Criterion::default();
    targets = bench_clip_rect, bench_clip_complex, bench_clip_fill_rule
);

criterion_group!(
    name = gradient_benches;
    config = Criterion::default();
    targets = bench_gradient_vs_solid, bench_gradient_color_stops, bench_gradient_with_path
);

criterion_group!(
    name = pattern_benches;
    config = Criterion::default();
    targets = bench_pattern_creation, bench_pattern_fill, bench_pattern_repeat_modes
);

criterion_group!(
    name = combined_benches;
    config = Criterion::default();
    targets = bench_combined_operations
);

criterion_main!(
    fill_rect_benches,
    stroke_rect_benches,
    clear_rect_benches,
    fill_benches,
    stroke_benches,
    clip_benches,
    gradient_benches,
    pattern_benches,
    combined_benches
);
