//! Comprehensive benchmarks for Path2D construction operations
//!
//! This benchmark suite tests the performance of all Path2D construction methods
//! to identify bottlenecks and track performance improvements over time.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use skia_graphics_rs::Path2D;
use std::f32::consts::PI;

/// Benchmark Path2D::new() creation
fn bench_path_new(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/new");

    group.bench_function("new", |b| {
        b.iter(|| Path2D::new())
    });

    group.bench_function("default", |b| {
        b.iter(|| Path2D::default())
    });

    group.finish();
}

/// Benchmark move_to() and line_to() sequences with varying point counts
fn bench_move_line_sequences(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/move_line");

    for point_count in [10, 100, 1000].iter() {
        group.bench_with_input(
            BenchmarkId::new("line_sequence", point_count),
            point_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    path.move_to(black_box(0.0), black_box(0.0));
                    for i in 1..count {
                        let x = (i as f32) * 1.0;
                        let y = (i as f32) * 0.5;
                        path.line_to(black_box(x), black_box(y));
                    }
                    path
                });
            },
        );

        // Benchmark with zigzag pattern (more realistic)
        group.bench_with_input(
            BenchmarkId::new("zigzag_pattern", point_count),
            point_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    path.move_to(black_box(0.0), black_box(0.0));
                    for i in 1..count {
                        let x = (i as f32) * 10.0;
                        let y = if i % 2 == 0 { 0.0 } else { 100.0 };
                        path.line_to(black_box(x), black_box(y));
                    }
                    path
                });
            },
        );
    }

    // Benchmark multiple subpaths
    for subpath_count in [5, 20, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("multiple_subpaths", subpath_count),
            subpath_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for s in 0..count {
                        let offset = (s as f32) * 100.0;
                        path.move_to(black_box(offset), black_box(0.0));
                        path.line_to(black_box(offset + 50.0), black_box(50.0));
                        path.line_to(black_box(offset), black_box(100.0));
                    }
                    path
                });
            },
        );
    }

    group.finish();
}

/// Benchmark arc() with various angles
fn bench_arc_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/arc");

    // Quarter circle
    group.bench_function("quarter_circle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.arc(
                black_box(100.0), black_box(100.0), black_box(50.0),
                black_box(0.0), black_box(PI / 2.0), black_box(false)
            );
            path
        });
    });

    // Half circle
    group.bench_function("half_circle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.arc(
                black_box(100.0), black_box(100.0), black_box(50.0),
                black_box(0.0), black_box(PI), black_box(false)
            );
            path
        });
    });

    // Three-quarter circle
    group.bench_function("three_quarter_circle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.arc(
                black_box(100.0), black_box(100.0), black_box(50.0),
                black_box(0.0), black_box(PI * 1.5), black_box(false)
            );
            path
        });
    });

    // Full circle
    group.bench_function("full_circle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.arc(
                black_box(100.0), black_box(100.0), black_box(50.0),
                black_box(0.0), black_box(PI * 2.0), black_box(false)
            );
            path
        });
    });

    // Counterclockwise arc
    group.bench_function("full_circle_ccw", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.arc(
                black_box(100.0), black_box(100.0), black_box(50.0),
                black_box(0.0), black_box(PI * 2.0), black_box(true)
            );
            path
        });
    });

    // Multiple arcs
    for arc_count in [5, 20, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("multiple_arcs", arc_count),
            arc_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for i in 0..count {
                        let cx = (i as f32) * 120.0;
                        path.arc(
                            black_box(cx + 50.0), black_box(50.0), black_box(40.0),
                            black_box(0.0), black_box(PI * 2.0), black_box(false)
                        );
                    }
                    path
                });
            },
        );
    }

    // arc_to with tangent points
    group.bench_function("arc_to", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.arc_to(
                black_box(100.0), black_box(0.0),
                black_box(100.0), black_box(100.0),
                black_box(50.0)
            );
            path
        });
    });

    group.finish();
}

/// Benchmark bezier_curve_to() (cubic bezier) sequences
fn bench_bezier_curve_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/bezier_curve");

    // Single cubic bezier
    group.bench_function("single_cubic", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.bezier_curve_to(
                black_box(25.0), black_box(100.0),
                black_box(75.0), black_box(100.0),
                black_box(100.0), black_box(0.0)
            );
            path
        });
    });

    // Sequence of cubic beziers
    for curve_count in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("cubic_sequence", curve_count),
            curve_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    path.move_to(black_box(0.0), black_box(0.0));
                    for i in 0..count {
                        let base_x = (i as f32) * 100.0;
                        path.bezier_curve_to(
                            black_box(base_x + 25.0), black_box(50.0),
                            black_box(base_x + 75.0), black_box(50.0),
                            black_box(base_x + 100.0), black_box(0.0)
                        );
                    }
                    path
                });
            },
        );
    }

    // S-curve pattern (smooth continuation)
    group.bench_function("s_curve_pattern", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(50.0));
            for i in 0..10 {
                let base_x = (i as f32) * 100.0;
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                path.bezier_curve_to(
                    black_box(base_x + 33.0), black_box(50.0 + 40.0 * dir),
                    black_box(base_x + 66.0), black_box(50.0 + 40.0 * dir),
                    black_box(base_x + 100.0), black_box(50.0)
                );
            }
            path
        });
    });

    group.finish();
}

/// Benchmark quadratic_curve_to() sequences
fn bench_quadratic_curve_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/quadratic_curve");

    // Single quadratic curve
    group.bench_function("single_quadratic", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.quadratic_curve_to(
                black_box(50.0), black_box(100.0),
                black_box(100.0), black_box(0.0)
            );
            path
        });
    });

    // Sequence of quadratic curves
    for curve_count in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("quadratic_sequence", curve_count),
            curve_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    path.move_to(black_box(0.0), black_box(0.0));
                    for i in 0..count {
                        let base_x = (i as f32) * 50.0;
                        path.quadratic_curve_to(
                            black_box(base_x + 25.0), black_box(50.0),
                            black_box(base_x + 50.0), black_box(0.0)
                        );
                    }
                    path
                });
            },
        );
    }

    // Wave pattern
    group.bench_function("wave_pattern", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(50.0));
            for i in 0..20 {
                let base_x = (i as f32) * 25.0;
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                path.quadratic_curve_to(
                    black_box(base_x + 12.5), black_box(50.0 + 30.0 * dir),
                    black_box(base_x + 25.0), black_box(50.0)
                );
            }
            path
        });
    });

    group.finish();
}

/// Benchmark rect() and round_rect() operations
fn bench_rect_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/rect");

    // Single rectangle
    group.bench_function("single_rect", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.rect(black_box(0.0), black_box(0.0), black_box(100.0), black_box(100.0));
            path
        });
    });

    // Multiple rectangles
    for rect_count in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::new("multiple_rects", rect_count),
            rect_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for i in 0..count {
                        let offset = (i as f32) * 5.0;
                        path.rect(
                            black_box(offset), black_box(offset),
                            black_box(100.0), black_box(100.0)
                        );
                    }
                    path
                });
            },
        );
    }

    // Negative dimensions (edge case)
    group.bench_function("rect_negative_dims", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.rect(black_box(100.0), black_box(100.0), black_box(-100.0), black_box(-100.0));
            path
        });
    });

    // Single rounded rectangle with uniform radii
    group.bench_function("single_round_rect_uniform", |b| {
        let radii = [(10.0, 10.0); 4];
        b.iter(|| {
            let mut path = Path2D::new();
            path.round_rect(
                black_box(0.0), black_box(0.0),
                black_box(100.0), black_box(100.0),
                black_box(&radii)
            );
            path
        });
    });

    // Single rounded rectangle with varying radii
    group.bench_function("single_round_rect_varying", |b| {
        let radii = [(5.0, 5.0), (10.0, 10.0), (15.0, 15.0), (20.0, 20.0)];
        b.iter(|| {
            let mut path = Path2D::new();
            path.round_rect(
                black_box(0.0), black_box(0.0),
                black_box(100.0), black_box(100.0),
                black_box(&radii)
            );
            path
        });
    });

    // Multiple rounded rectangles
    for rect_count in [10, 50, 100].iter() {
        let radii = [(10.0, 10.0); 4];
        group.bench_with_input(
            BenchmarkId::new("multiple_round_rects", rect_count),
            rect_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for i in 0..count {
                        let offset = (i as f32) * 5.0;
                        path.round_rect(
                            black_box(offset), black_box(offset),
                            black_box(100.0), black_box(100.0),
                            black_box(&radii)
                        );
                    }
                    path
                });
            },
        );
    }

    // Rounded rectangle with negative dimensions (edge case)
    group.bench_function("round_rect_negative_dims", |b| {
        let radii = [(10.0, 10.0); 4];
        b.iter(|| {
            let mut path = Path2D::new();
            path.round_rect(
                black_box(100.0), black_box(100.0),
                black_box(-100.0), black_box(-100.0),
                black_box(&radii)
            );
            path
        });
    });

    group.finish();
}

/// Benchmark ellipse() operations
fn bench_ellipse_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/ellipse");

    // Circle (equal radii)
    group.bench_function("circle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let _ = path.ellipse(
                black_box(100.0), black_box(100.0),
                black_box(50.0), black_box(50.0),
                black_box(0.0),
                black_box(0.0), black_box(PI * 2.0),
                black_box(false)
            );
            path
        });
    });

    // Ellipse (different radii)
    group.bench_function("ellipse_2to1", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let _ = path.ellipse(
                black_box(100.0), black_box(100.0),
                black_box(100.0), black_box(50.0),
                black_box(0.0),
                black_box(0.0), black_box(PI * 2.0),
                black_box(false)
            );
            path
        });
    });

    // Rotated ellipse
    group.bench_function("ellipse_rotated", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let _ = path.ellipse(
                black_box(100.0), black_box(100.0),
                black_box(100.0), black_box(50.0),
                black_box(PI / 4.0),
                black_box(0.0), black_box(PI * 2.0),
                black_box(false)
            );
            path
        });
    });

    // Partial ellipse (arc)
    group.bench_function("ellipse_partial", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let _ = path.ellipse(
                black_box(100.0), black_box(100.0),
                black_box(80.0), black_box(40.0),
                black_box(0.0),
                black_box(0.0), black_box(PI),
                black_box(false)
            );
            path
        });
    });

    // Multiple ellipses
    for ellipse_count in [10, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("multiple_ellipses", ellipse_count),
            ellipse_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for i in 0..count {
                        let cx = (i as f32) * 120.0;
                        let _ = path.ellipse(
                            black_box(cx + 50.0), black_box(50.0),
                            black_box(40.0), black_box(25.0),
                            black_box(0.0),
                            black_box(0.0), black_box(PI * 2.0),
                            black_box(false)
                        );
                    }
                    path
                });
            },
        );
    }

    group.finish();
}

/// Benchmark close_path() operations
fn bench_close_path_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/close_path");

    // Close simple triangle
    group.bench_function("close_triangle", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.line_to(black_box(100.0), black_box(0.0));
            path.line_to(black_box(50.0), black_box(86.6));
            path.close_path();
            path
        });
    });

    // Close complex polygon
    group.bench_function("close_polygon_10", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(100.0), black_box(0.0));
            for i in 1..10 {
                let angle = (i as f32) * PI * 2.0 / 10.0;
                let x = 100.0 + angle.cos() * 100.0;
                let y = 100.0 + angle.sin() * 100.0;
                path.line_to(black_box(x), black_box(y));
            }
            path.close_path();
            path
        });
    });

    // Multiple closed subpaths
    for subpath_count in [5, 20].iter() {
        group.bench_with_input(
            BenchmarkId::new("multiple_closed_subpaths", subpath_count),
            subpath_count,
            |b, &count| {
                b.iter(|| {
                    let mut path = Path2D::new();
                    for s in 0..count {
                        let offset = (s as f32) * 120.0;
                        path.move_to(black_box(offset), black_box(0.0));
                        path.line_to(black_box(offset + 100.0), black_box(0.0));
                        path.line_to(black_box(offset + 50.0), black_box(86.6));
                        path.close_path();
                    }
                    path
                });
            },
        );
    }

    group.finish();
}

/// Benchmark complex path construction patterns
fn bench_complex_paths(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/complex");

    // Star shape (5-pointed)
    group.bench_function("star_5_pointed", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let cx = 100.0;
            let cy = 100.0;
            let outer_radius = 80.0;
            let inner_radius = 30.0;
            let points = 5;

            for i in 0..(points * 2) {
                let angle = (i as f32) * PI / (points as f32) - PI / 2.0;
                let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
                let x = cx + angle.cos() * radius;
                let y = cy + angle.sin() * radius;
                if i == 0 {
                    path.move_to(black_box(x), black_box(y));
                } else {
                    path.line_to(black_box(x), black_box(y));
                }
            }
            path.close_path();
            path
        });
    });

    // Star shape (8-pointed)
    group.bench_function("star_8_pointed", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let cx = 100.0;
            let cy = 100.0;
            let outer_radius = 80.0;
            let inner_radius = 40.0;
            let points = 8;

            for i in 0..(points * 2) {
                let angle = (i as f32) * PI / (points as f32) - PI / 2.0;
                let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
                let x = cx + angle.cos() * radius;
                let y = cy + angle.sin() * radius;
                if i == 0 {
                    path.move_to(black_box(x), black_box(y));
                } else {
                    path.line_to(black_box(x), black_box(y));
                }
            }
            path.close_path();
            path
        });
    });

    // Spiral (Archimedean)
    for turns in [2, 5, 10].iter() {
        group.bench_with_input(
            BenchmarkId::new("spiral_turns", turns),
            turns,
            |b, &turn_count| {
                let points_per_turn = 36;
                let total_points = turn_count * points_per_turn;
                b.iter(|| {
                    let mut path = Path2D::new();
                    let cx = 200.0;
                    let cy = 200.0;
                    let growth_rate = 5.0;

                    path.move_to(black_box(cx), black_box(cy));
                    for i in 1..total_points {
                        let angle = (i as f32) * PI * 2.0 / (points_per_turn as f32);
                        let radius = (i as f32) * growth_rate / (points_per_turn as f32);
                        let x = cx + angle.cos() * radius;
                        let y = cy + angle.sin() * radius;
                        path.line_to(black_box(x), black_box(y));
                    }
                    path
                });
            },
        );
    }

    // Heart shape using bezier curves
    group.bench_function("heart_shape", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let cx = 100.0;
            let cy = 100.0;
            let scale = 50.0;

            path.move_to(black_box(cx), black_box(cy + scale * 0.3));

            // Left side
            path.bezier_curve_to(
                black_box(cx - scale * 0.5), black_box(cy - scale * 0.3),
                black_box(cx - scale), black_box(cy + scale * 0.3),
                black_box(cx), black_box(cy + scale)
            );

            // Right side
            path.bezier_curve_to(
                black_box(cx + scale), black_box(cy + scale * 0.3),
                black_box(cx + scale * 0.5), black_box(cy - scale * 0.3),
                black_box(cx), black_box(cy + scale * 0.3)
            );

            path.close_path();
            path
        });
    });

    // Gear shape
    group.bench_function("gear_12_teeth", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let cx = 100.0;
            let cy = 100.0;
            let outer_radius = 80.0;
            let inner_radius = 60.0;
            let teeth = 12;
            let points = teeth * 4;

            for i in 0..points {
                let angle = (i as f32) * PI * 2.0 / (points as f32);
                let radius = match i % 4 {
                    0 | 1 => outer_radius,
                    _ => inner_radius,
                };
                let x = cx + angle.cos() * radius;
                let y = cy + angle.sin() * radius;
                if i == 0 {
                    path.move_to(black_box(x), black_box(y));
                } else {
                    path.line_to(black_box(x), black_box(y));
                }
            }
            path.close_path();
            path
        });
    });

    // Rounded polygon
    group.bench_function("rounded_hexagon", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            let cx = 100.0;
            let cy = 100.0;
            let radius = 80.0;
            let corner_radius = 10.0;
            let sides = 6;

            for i in 0..sides {
                let angle1 = (i as f32) * PI * 2.0 / (sides as f32) - PI / 2.0;
                let angle2 = ((i + 1) as f32) * PI * 2.0 / (sides as f32) - PI / 2.0;

                let x1 = cx + angle1.cos() * radius;
                let y1 = cy + angle1.sin() * radius;
                let x2 = cx + angle2.cos() * radius;
                let y2 = cy + angle2.sin() * radius;

                if i == 0 {
                    path.move_to(black_box(x1), black_box(y1));
                }
                path.arc_to(
                    black_box(x2), black_box(y2),
                    black_box(cx + angle2.cos() * radius),
                    black_box(cy + angle2.sin() * radius),
                    black_box(corner_radius)
                );
            }
            path.close_path();
            path
        });
    });

    group.finish();
}

/// Benchmark add_path() for combining paths
fn bench_add_path_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/add_path");

    // Create some template paths for combining
    let simple_rect = {
        let mut p = Path2D::new();
        p.rect(0.0, 0.0, 100.0, 100.0);
        p
    };

    let simple_circle = {
        let mut p = Path2D::new();
        p.arc(50.0, 50.0, 40.0, 0.0, PI * 2.0, false);
        p
    };

    let complex_path = {
        let mut p = Path2D::new();
        p.move_to(0.0, 0.0);
        for i in 0..50 {
            let x = (i as f32) * 10.0;
            let y = ((i as f32) * 0.2).sin() * 50.0 + 50.0;
            p.line_to(x, y);
        }
        p
    };

    // Add simple rect to empty path
    group.bench_function("add_rect_to_empty", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.add_path(black_box(&simple_rect), None);
            path
        });
    });

    // Add circle to existing path
    group.bench_function("add_circle_to_rect", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.rect(0.0, 0.0, 100.0, 100.0);
            path.add_path(black_box(&simple_circle), None);
            path
        });
    });

    // Add complex path
    group.bench_function("add_complex_path", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.add_path(black_box(&complex_path), None);
            path
        });
    });

    // Add multiple paths
    for add_count in [5, 20, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("add_multiple_rects", add_count),
            add_count,
            |b, &count| {
                let rects: Vec<_> = (0..count).map(|i| {
                    let mut p = Path2D::new();
                    let offset = (i as f32) * 10.0;
                    p.rect(offset, offset, 50.0, 50.0);
                    p
                }).collect();

                b.iter(|| {
                    let mut path = Path2D::new();
                    for rect in &rects {
                        path.add_path(black_box(rect), None);
                    }
                    path
                });
            },
        );
    }

    // Add path with transform
    group.bench_function("add_path_with_transform", |b| {
        use skia_graphics_rs::Matrix;
        let transform = Matrix::translate((100.0, 100.0));

        b.iter(|| {
            let mut path = Path2D::new();
            path.add_path(black_box(&simple_rect), Some(transform));
            path
        });
    });

    // Add path with rotation transform
    group.bench_function("add_path_with_rotation", |b| {
        use skia_graphics_rs::Matrix;
        let mut transform = Matrix::new_identity();
        transform.set_rotate(45.0, Some(skia_graphics_rs::Point::new(50.0, 50.0)));

        b.iter(|| {
            let mut path = Path2D::new();
            path.add_path(black_box(&simple_rect), Some(transform));
            path
        });
    });

    group.finish();
}

/// Benchmark Path2D convenience constructors
fn bench_convenience_constructors(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/convenience");

    // Circle constructor
    group.bench_function("circle_constructor", |b| {
        b.iter(|| Path2D::circle(black_box(100.0), black_box(100.0), black_box(50.0)))
    });

    // Rectangle constructor
    group.bench_function("rectangle_constructor", |b| {
        b.iter(|| Path2D::rectangle(black_box(0.0), black_box(0.0), black_box(100.0), black_box(100.0)))
    });

    // Rounded rectangle constructor
    group.bench_function("rounded_rectangle_constructor", |b| {
        b.iter(|| Path2D::rounded_rectangle(
            black_box(0.0), black_box(0.0),
            black_box(100.0), black_box(100.0),
            black_box(10.0)
        ))
    });

    // Ellipse shape constructor
    group.bench_function("ellipse_shape_constructor", |b| {
        b.iter(|| Path2D::ellipse_shape(
            black_box(100.0), black_box(100.0),
            black_box(80.0), black_box(50.0)
        ))
    });

    // Polygon constructor
    group.bench_function("polygon_constructor_triangle", |b| {
        let points = vec![
            skia_graphics_rs::Point::new(0.0, 0.0),
            skia_graphics_rs::Point::new(100.0, 0.0),
            skia_graphics_rs::Point::new(50.0, 86.6),
        ];
        b.iter(|| Path2D::polygon(black_box(&points)))
    });

    group.bench_function("polygon_constructor_hexagon", |b| {
        let points: Vec<_> = (0..6).map(|i| {
            let angle = (i as f32) * PI / 3.0;
            skia_graphics_rs::Point::new(
                50.0 + angle.cos() * 50.0,
                50.0 + angle.sin() * 50.0
            )
        }).collect();
        b.iter(|| Path2D::polygon(black_box(&points)))
    });

    // from_path (clone)
    group.bench_function("from_path_simple", |b| {
        let source = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
        b.iter(|| Path2D::from_path(black_box(&source)))
    });

    group.bench_function("from_path_complex", |b| {
        let mut source = Path2D::new();
        for i in 0..100 {
            let x = (i as f32) * 10.0;
            let y = ((i as f32) * 0.1).sin() * 50.0 + 50.0;
            if i == 0 {
                source.move_to(x, y);
            } else {
                source.line_to(x, y);
            }
        }
        b.iter(|| Path2D::from_path(black_box(&source)))
    });

    group.finish();
}

/// Benchmark SVG path parsing
fn bench_svg_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/svg");

    // Simple SVG path
    group.bench_function("svg_simple_rect", |b| {
        let svg = "M 0 0 L 100 0 L 100 100 L 0 100 Z";
        b.iter(|| Path2D::from_svg(black_box(svg)))
    });

    // Complex SVG path
    group.bench_function("svg_complex", |b| {
        let svg = "M 10 80 C 40 10 65 10 95 80 S 150 150 180 80 Q 200 30 240 80 T 320 80 A 30 30 0 0 1 350 110";
        b.iter(|| Path2D::from_svg(black_box(svg)))
    });

    // Very complex SVG path (icon-like)
    group.bench_function("svg_icon", |b| {
        let svg = "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm0 18c-4.42 0-8-3.58-8-8s3.58-8 8-8 8 3.58 8 8-3.58 8-8 8zm4.59-12.42L10 14.17l-2.59-2.58L6 13l4 4 8-8z";
        b.iter(|| Path2D::from_svg(black_box(svg)))
    });

    group.finish();
}

/// Benchmark path utility methods
fn bench_path_utilities(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/utilities");

    // Create test paths
    let simple_path = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    let complex_path = {
        let mut p = Path2D::new();
        for i in 0..200 {
            let x = (i as f32) * 5.0;
            let y = ((i as f32) * 0.1).sin() * 100.0 + 100.0;
            if i == 0 { p.move_to(x, y); } else { p.line_to(x, y); }
        }
        p
    };

    // Bounds calculation
    group.bench_function("bounds_simple", |b| {
        b.iter(|| simple_path.bounds())
    });

    group.bench_function("bounds_complex", |b| {
        // Create new path each time to avoid caching
        b.iter(|| {
            let mut p = Path2D::new();
            for i in 0..200 {
                let x = (i as f32) * 5.0;
                let y = ((i as f32) * 0.1).sin() * 100.0 + 100.0;
                if i == 0 { p.move_to(x, y); } else { p.line_to(x, y); }
            }
            p.bounds()
        })
    });

    // Bounds with caching
    group.bench_function("bounds_cached", |b| {
        let path = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
        // First call populates cache
        let _ = path.bounds();
        b.iter(|| path.bounds())
    });

    // Contains point
    group.bench_function("contains_simple", |b| {
        b.iter(|| simple_path.contains(black_box(50.0), black_box(50.0)))
    });

    group.bench_function("contains_complex", |b| {
        b.iter(|| complex_path.contains(black_box(500.0), black_box(100.0)))
    });

    // is_empty check
    group.bench_function("is_empty", |b| {
        b.iter(|| simple_path.is_empty())
    });

    // count_points
    group.bench_function("count_points_simple", |b| {
        b.iter(|| simple_path.count_points())
    });

    group.bench_function("count_points_complex", |b| {
        b.iter(|| complex_path.count_points())
    });

    // to_svg serialization
    group.bench_function("to_svg_simple", |b| {
        b.iter(|| simple_path.to_svg())
    });

    group.bench_function("to_svg_complex", |b| {
        b.iter(|| complex_path.to_svg())
    });

    group.finish();
}

/// Benchmark path transform operations
fn bench_path_transforms(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/transform");

    let simple_path = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
    let complex_path = {
        let mut p = Path2D::new();
        for i in 0..100 {
            let x = (i as f32) * 10.0;
            let y = ((i as f32) * 0.1).sin() * 50.0 + 50.0;
            if i == 0 { p.move_to(x, y); } else { p.line_to(x, y); }
        }
        p
    };

    // Offset (translation)
    group.bench_function("offset_simple", |b| {
        b.iter(|| simple_path.offset(black_box(100.0), black_box(100.0)))
    });

    group.bench_function("offset_complex", |b| {
        b.iter(|| complex_path.offset(black_box(100.0), black_box(100.0)))
    });

    // Transform with matrix
    group.bench_function("transform_translate", |b| {
        use skia_graphics_rs::Matrix;
        let matrix = Matrix::translate((100.0, 100.0));
        b.iter(|| simple_path.transform(black_box(&matrix)))
    });

    group.bench_function("transform_scale", |b| {
        use skia_graphics_rs::Matrix;
        let matrix = Matrix::scale((2.0, 2.0));
        b.iter(|| simple_path.transform(black_box(&matrix)))
    });

    group.bench_function("transform_rotate", |b| {
        use skia_graphics_rs::Matrix;
        let mut matrix = Matrix::new_identity();
        matrix.set_rotate(45.0, Some(skia_graphics_rs::Point::new(50.0, 50.0)));
        b.iter(|| simple_path.transform(black_box(&matrix)))
    });

    group.bench_function("transform_complex_matrix", |b| {
        use skia_graphics_rs::Matrix;
        let mut matrix = Matrix::new_identity();
        matrix.set_rotate(30.0, None);
        matrix.pre_scale((1.5, 1.5), None);
        matrix.pre_translate((100.0, 50.0));
        b.iter(|| complex_path.transform(black_box(&matrix)))
    });

    group.finish();
}

/// Benchmark conic curve operations
fn bench_conic_curve_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_construction/conic_curve");

    // Single conic curve (weight = 1.0 is same as quadratic)
    group.bench_function("conic_weight_1", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.conic_curve_to(
                black_box(50.0), black_box(100.0),
                black_box(100.0), black_box(0.0),
                black_box(1.0)
            );
            path
        });
    });

    // Conic curve with weight < 1 (elliptical)
    group.bench_function("conic_weight_0_5", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.conic_curve_to(
                black_box(50.0), black_box(100.0),
                black_box(100.0), black_box(0.0),
                black_box(0.5)
            );
            path
        });
    });

    // Conic curve with weight > 1 (hyperbolic)
    group.bench_function("conic_weight_2", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.conic_curve_to(
                black_box(50.0), black_box(100.0),
                black_box(100.0), black_box(0.0),
                black_box(2.0)
            );
            path
        });
    });

    group.finish();
}

// Criterion benchmark groups
criterion_group!(
    benches,
    bench_path_new,
    bench_move_line_sequences,
    bench_arc_operations,
    bench_bezier_curve_operations,
    bench_quadratic_curve_operations,
    bench_rect_operations,
    bench_ellipse_operations,
    bench_close_path_operations,
    bench_complex_paths,
    bench_add_path_operations,
    bench_convenience_constructors,
    bench_svg_parsing,
    bench_path_utilities,
    bench_path_transforms,
    bench_conic_curve_operations
);

criterion_main!(benches);
