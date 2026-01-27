//! Comprehensive benchmarks for Path2D boolean operations.
//!
//! This benchmark suite tests the performance of all Path2D boolean operations
//! including union, intersect, difference, xor, complement, simplify, and unwind.
//! It covers simple shapes, complex paths, and chained operations to identify
//! performance bottlenecks and track improvements over time.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use skia_graphics_rs::{Path2D, PathFillType};
use std::f32::consts::PI;

// ============================================================================
// Helper functions for creating test paths
// ============================================================================

/// Create a simple rectangle path
fn create_rect(x: f32, y: f32, width: f32, height: f32) -> Path2D {
    Path2D::rectangle(x, y, width, height)
}

/// Create a circle path with specified number of segments (approximation quality)
fn create_circle(cx: f32, cy: f32, radius: f32) -> Path2D {
    Path2D::circle(cx, cy, radius)
}

/// Create an n-pointed star path
fn create_star(cx: f32, cy: f32, outer_radius: f32, inner_radius: f32, points: usize) -> Path2D {
    let mut path = Path2D::new();
    let total_points = points * 2;

    for i in 0..total_points {
        let angle = (i as f32) * PI / (points as f32) - PI / 2.0;
        let radius = if i % 2 == 0 { outer_radius } else { inner_radius };
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;

        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close_path();
    path
}

/// Create an Archimedean spiral path with specified number of turns and points per turn
fn create_spiral(cx: f32, cy: f32, max_radius: f32, turns: usize, points_per_turn: usize) -> Path2D {
    let mut path = Path2D::new();
    let total_points = turns * points_per_turn;
    let growth_rate = max_radius / (total_points as f32);

    path.move_to(cx, cy);
    for i in 1..=total_points {
        let angle = (i as f32) * PI * 2.0 / (points_per_turn as f32);
        let radius = (i as f32) * growth_rate;
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;
        path.line_to(x, y);
    }
    path
}

/// Create a complex path with many bezier curves (organic shape)
fn create_complex_bezier_path(cx: f32, cy: f32, radius: f32, segments: usize) -> Path2D {
    let mut path = Path2D::new();
    let angle_step = PI * 2.0 / (segments as f32);

    // Starting point
    let start_x = cx + radius;
    let start_y = cy;
    path.move_to(start_x, start_y);

    for i in 0..segments {
        let angle1 = (i as f32) * angle_step;
        let angle2 = ((i + 1) as f32) * angle_step;
        let mid_angle = (angle1 + angle2) / 2.0;

        // Vary the radius for organic feel
        let r1 = radius * (1.0 + 0.2 * ((i as f32) * 0.7).sin());
        let r2 = radius * (1.0 + 0.15 * ((i as f32) * 1.1).cos());

        let cp1x = cx + mid_angle.cos() * r1 * 1.3;
        let cp1y = cy + mid_angle.sin() * r1 * 1.3;
        let cp2x = cx + angle2.cos() * r2 * 0.8;
        let cp2y = cy + angle2.sin() * r2 * 0.8;
        let end_x = cx + angle2.cos() * radius;
        let end_y = cy + angle2.sin() * radius;

        path.bezier_curve_to(cp1x, cp1y, cp2x, cp2y, end_x, end_y);
    }
    path.close_path();
    path
}

/// Create a self-intersecting path (figure-8 or infinity shape)
fn create_self_intersecting(cx: f32, cy: f32, size: f32) -> Path2D {
    let mut path = Path2D::new();
    let half = size / 2.0;

    // Figure-8 using bezier curves
    path.move_to(cx, cy);
    path.bezier_curve_to(
        cx + half, cy - half,
        cx + half, cy + half,
        cx, cy
    );
    path.bezier_curve_to(
        cx - half, cy - half,
        cx - half, cy + half,
        cx, cy
    );
    path.close_path();
    path
}

/// Create a gear-shaped path
fn create_gear(cx: f32, cy: f32, outer_radius: f32, inner_radius: f32, teeth: usize) -> Path2D {
    let mut path = Path2D::new();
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
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close_path();
    path
}

/// Create a regular polygon path
fn create_polygon(cx: f32, cy: f32, radius: f32, sides: usize) -> Path2D {
    let mut path = Path2D::new();

    for i in 0..sides {
        let angle = (i as f32) * PI * 2.0 / (sides as f32) - PI / 2.0;
        let x = cx + angle.cos() * radius;
        let y = cy + angle.sin() * radius;

        if i == 0 {
            path.move_to(x, y);
        } else {
            path.line_to(x, y);
        }
    }
    path.close_path();
    path
}

// ============================================================================
// Union benchmarks
// ============================================================================

fn bench_union_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/union");

    // Two simple overlapping rectangles
    group.bench_function("two_simple_rects_overlapping", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    // Two non-overlapping rectangles
    group.bench_function("two_simple_rects_disjoint", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(200.0, 200.0, 100.0, 100.0);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    // Two circles overlapping
    group.bench_function("two_circles_overlapping", |b| {
        let circle1 = create_circle(50.0, 50.0, 50.0);
        let circle2 = create_circle(80.0, 50.0, 50.0);
        b.iter(|| circle1.union(black_box(&circle2)))
    });

    // Two circles non-overlapping
    group.bench_function("two_circles_disjoint", |b| {
        let circle1 = create_circle(50.0, 50.0, 40.0);
        let circle2 = create_circle(200.0, 50.0, 40.0);
        b.iter(|| circle1.union(black_box(&circle2)))
    });

    // Rect and circle overlapping
    group.bench_function("rect_and_circle_overlapping", |b| {
        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        let circle = create_circle(80.0, 50.0, 40.0);
        b.iter(|| rect.union(black_box(&circle)))
    });

    // Two stars (complex paths)
    group.bench_function("two_stars_5_point", |b| {
        let star1 = create_star(50.0, 50.0, 50.0, 20.0, 5);
        let star2 = create_star(80.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| star1.union(black_box(&star2)))
    });

    // Two 8-pointed stars
    group.bench_function("two_stars_8_point", |b| {
        let star1 = create_star(50.0, 50.0, 50.0, 25.0, 8);
        let star2 = create_star(80.0, 50.0, 50.0, 25.0, 8);
        b.iter(|| star1.union(black_box(&star2)))
    });

    // Two gears (complex polygon)
    group.bench_function("two_gears_12_teeth", |b| {
        let gear1 = create_gear(60.0, 60.0, 50.0, 35.0, 12);
        let gear2 = create_gear(100.0, 60.0, 50.0, 35.0, 12);
        b.iter(|| gear1.union(black_box(&gear2)))
    });

    // Complex bezier paths (100+ points each)
    for segments in [10, 25, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("two_complex_bezier_paths", segments),
            segments,
            |b, &seg| {
                let path1 = create_complex_bezier_path(50.0, 50.0, 40.0, seg);
                let path2 = create_complex_bezier_path(80.0, 50.0, 40.0, seg);
                b.iter(|| path1.union(black_box(&path2)))
            },
        );
    }

    // Spiral paths (very complex)
    for turns in [2, 5].iter() {
        group.bench_with_input(
            BenchmarkId::new("two_spirals", turns),
            turns,
            |b, &t| {
                let spiral1 = create_spiral(50.0, 50.0, 40.0, t, 36);
                let spiral2 = create_spiral(80.0, 50.0, 40.0, t, 36);
                b.iter(|| spiral1.union(black_box(&spiral2)))
            },
        );
    }

    // Many small rects union (stress test)
    for count in [5, 10, 20].iter() {
        group.bench_with_input(
            BenchmarkId::new("many_small_rects", count),
            count,
            |b, &cnt| {
                let rects: Vec<_> = (0..cnt)
                    .map(|i| create_rect((i as f32) * 20.0, 0.0, 30.0, 30.0))
                    .collect();
                b.iter(|| {
                    let mut result = rects[0].clone();
                    for rect in rects.iter().skip(1) {
                        if let Ok(r) = result.union(black_box(rect)) {
                            result = r;
                        }
                    }
                    result
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Intersect benchmarks
// ============================================================================

fn bench_intersect_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/intersect");

    // Simple overlapping rects
    group.bench_function("two_rects_overlapping", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| rect1.intersect(black_box(&rect2)))
    });

    // Rects with small overlap
    group.bench_function("two_rects_small_overlap", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(90.0, 90.0, 100.0, 100.0);
        b.iter(|| rect1.intersect(black_box(&rect2)))
    });

    // Rects with large overlap (one inside other)
    group.bench_function("rect_contains_rect", |b| {
        let outer = create_rect(0.0, 0.0, 200.0, 200.0);
        let inner = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| outer.intersect(black_box(&inner)))
    });

    // Circles overlapping
    group.bench_function("two_circles_overlapping", |b| {
        let circle1 = create_circle(50.0, 50.0, 50.0);
        let circle2 = create_circle(80.0, 50.0, 50.0);
        b.iter(|| circle1.intersect(black_box(&circle2)))
    });

    // Circle inside circle
    group.bench_function("circle_contains_circle", |b| {
        let outer = create_circle(100.0, 100.0, 80.0);
        let inner = create_circle(100.0, 100.0, 40.0);
        b.iter(|| outer.intersect(black_box(&inner)))
    });

    // Rect and circle
    group.bench_function("rect_and_circle", |b| {
        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        let circle = create_circle(50.0, 50.0, 60.0);
        b.iter(|| rect.intersect(black_box(&circle)))
    });

    // Stars intersecting
    group.bench_function("two_stars_intersecting", |b| {
        let star1 = create_star(50.0, 50.0, 50.0, 20.0, 5);
        let star2 = create_star(70.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| star1.intersect(black_box(&star2)))
    });

    // Polygons intersecting
    for sides in [6, 8, 12].iter() {
        group.bench_with_input(
            BenchmarkId::new("two_polygons", sides),
            sides,
            |b, &s| {
                let poly1 = create_polygon(50.0, 50.0, 40.0, s);
                let poly2 = create_polygon(70.0, 50.0, 40.0, s);
                b.iter(|| poly1.intersect(black_box(&poly2)))
            },
        );
    }

    // Complex bezier paths
    group.bench_function("complex_bezier_paths", |b| {
        let path1 = create_complex_bezier_path(50.0, 50.0, 40.0, 20);
        let path2 = create_complex_bezier_path(70.0, 50.0, 40.0, 20);
        b.iter(|| path1.intersect(black_box(&path2)))
    });

    // Gears intersecting (many edges)
    group.bench_function("two_gears_16_teeth", |b| {
        let gear1 = create_gear(50.0, 50.0, 50.0, 35.0, 16);
        let gear2 = create_gear(80.0, 50.0, 50.0, 35.0, 16);
        b.iter(|| gear1.intersect(black_box(&gear2)))
    });

    group.finish();
}

// ============================================================================
// Difference benchmarks
// ============================================================================

fn bench_difference_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/difference");

    // Simple rect subtraction
    group.bench_function("rect_minus_rect_overlapping", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| rect1.difference(black_box(&rect2)))
    });

    // Rect with hole in middle
    group.bench_function("rect_with_center_hole", |b| {
        let outer = create_rect(0.0, 0.0, 100.0, 100.0);
        let inner = create_rect(25.0, 25.0, 50.0, 50.0);
        b.iter(|| outer.difference(black_box(&inner)))
    });

    // Circle with center hole
    group.bench_function("circle_with_center_hole", |b| {
        let outer = create_circle(50.0, 50.0, 50.0);
        let inner = create_circle(50.0, 50.0, 25.0);
        b.iter(|| outer.difference(black_box(&inner)))
    });

    // Circle minus rect (corner notch)
    group.bench_function("circle_minus_rect", |b| {
        let circle = create_circle(50.0, 50.0, 50.0);
        let rect = create_rect(0.0, 0.0, 40.0, 40.0);
        b.iter(|| circle.difference(black_box(&rect)))
    });

    // Multiple holes
    group.bench_function("rect_with_multiple_holes", |b| {
        let outer = create_rect(0.0, 0.0, 200.0, 200.0);
        let hole1 = create_circle(50.0, 50.0, 20.0);
        let hole2 = create_circle(150.0, 50.0, 20.0);
        let hole3 = create_circle(50.0, 150.0, 20.0);
        let hole4 = create_circle(150.0, 150.0, 20.0);

        b.iter(|| {
            let mut result = outer.difference(black_box(&hole1)).unwrap();
            result = result.difference(black_box(&hole2)).unwrap();
            result = result.difference(black_box(&hole3)).unwrap();
            result.difference(black_box(&hole4))
        })
    });

    // Star minus circle
    group.bench_function("star_minus_circle", |b| {
        let star = create_star(50.0, 50.0, 50.0, 20.0, 5);
        let circle = create_circle(50.0, 50.0, 15.0);
        b.iter(|| star.difference(black_box(&circle)))
    });

    // Gear minus center circle
    group.bench_function("gear_minus_center_circle", |b| {
        let gear = create_gear(50.0, 50.0, 50.0, 35.0, 12);
        let center = create_circle(50.0, 50.0, 15.0);
        b.iter(|| gear.difference(black_box(&center)))
    });

    // Complex path difference
    group.bench_function("complex_bezier_difference", |b| {
        let path1 = create_complex_bezier_path(50.0, 50.0, 50.0, 20);
        let path2 = create_complex_bezier_path(60.0, 50.0, 30.0, 15);
        b.iter(|| path1.difference(black_box(&path2)))
    });

    // Edge case: no overlap (should return original)
    group.bench_function("disjoint_shapes_difference", |b| {
        let rect1 = create_rect(0.0, 0.0, 50.0, 50.0);
        let rect2 = create_rect(100.0, 100.0, 50.0, 50.0);
        b.iter(|| rect1.difference(black_box(&rect2)))
    });

    // Edge case: complete subtraction (result is empty)
    group.bench_function("complete_subtraction", |b| {
        let inner = create_rect(25.0, 25.0, 50.0, 50.0);
        let outer = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| inner.difference(black_box(&outer)))
    });

    group.finish();
}

// ============================================================================
// XOR benchmarks
// ============================================================================

fn bench_xor_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/xor");

    // Simple overlapping rects
    group.bench_function("two_rects_overlapping", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| rect1.xor(black_box(&rect2)))
    });

    // Non-overlapping rects (same as union)
    group.bench_function("two_rects_disjoint", |b| {
        let rect1 = create_rect(0.0, 0.0, 50.0, 50.0);
        let rect2 = create_rect(100.0, 100.0, 50.0, 50.0);
        b.iter(|| rect1.xor(black_box(&rect2)))
    });

    // Circles overlapping
    group.bench_function("two_circles_overlapping", |b| {
        let circle1 = create_circle(50.0, 50.0, 50.0);
        let circle2 = create_circle(80.0, 50.0, 50.0);
        b.iter(|| circle1.xor(black_box(&circle2)))
    });

    // Concentric circles (creates ring)
    group.bench_function("concentric_circles", |b| {
        let outer = create_circle(50.0, 50.0, 50.0);
        let inner = create_circle(50.0, 50.0, 30.0);
        b.iter(|| outer.xor(black_box(&inner)))
    });

    // Stars XOR
    group.bench_function("two_stars_xor", |b| {
        let star1 = create_star(50.0, 50.0, 50.0, 20.0, 5);
        let star2 = create_star(70.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| star1.xor(black_box(&star2)))
    });

    // Polygon XOR
    group.bench_function("two_hexagons_xor", |b| {
        let hex1 = create_polygon(50.0, 50.0, 40.0, 6);
        let hex2 = create_polygon(70.0, 50.0, 40.0, 6);
        b.iter(|| hex1.xor(black_box(&hex2)))
    });

    // Complex paths XOR
    group.bench_function("complex_paths_xor", |b| {
        let path1 = create_complex_bezier_path(50.0, 50.0, 40.0, 15);
        let path2 = create_complex_bezier_path(70.0, 50.0, 40.0, 15);
        b.iter(|| path1.xor(black_box(&path2)))
    });

    // Gears XOR
    group.bench_function("two_gears_xor", |b| {
        let gear1 = create_gear(50.0, 50.0, 50.0, 35.0, 12);
        let gear2 = create_gear(80.0, 50.0, 50.0, 35.0, 12);
        b.iter(|| gear1.xor(black_box(&gear2)))
    });

    group.finish();
}

// ============================================================================
// Complement benchmarks
// ============================================================================

fn bench_complement_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/complement");

    // Simple complement (reverse difference)
    group.bench_function("rect_complement_rect", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        b.iter(|| rect1.complement(black_box(&rect2)))
    });

    // Circle complement
    group.bench_function("circle_complement_circle", |b| {
        let circle1 = create_circle(50.0, 50.0, 40.0);
        let circle2 = create_circle(80.0, 50.0, 50.0);
        b.iter(|| circle1.complement(black_box(&circle2)))
    });

    // Small shape complement of large shape
    group.bench_function("small_in_large_complement", |b| {
        let small = create_rect(40.0, 40.0, 20.0, 20.0);
        let large = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| small.complement(black_box(&large)))
    });

    // Star complement
    group.bench_function("star_complement", |b| {
        let star = create_star(50.0, 50.0, 30.0, 12.0, 5);
        let circle = create_circle(50.0, 50.0, 50.0);
        b.iter(|| star.complement(black_box(&circle)))
    });

    // Complex path complement
    group.bench_function("complex_complement", |b| {
        let path1 = create_complex_bezier_path(50.0, 50.0, 30.0, 15);
        let path2 = create_complex_bezier_path(50.0, 50.0, 50.0, 20);
        b.iter(|| path1.complement(black_box(&path2)))
    });

    group.finish();
}

// ============================================================================
// Chained boolean operations benchmarks
// ============================================================================

fn bench_chained_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/chained");

    // A union B union C (3 shapes)
    group.bench_function("union_chain_3_rects", |b| {
        let a = create_rect(0.0, 0.0, 60.0, 60.0);
        let b_path = create_rect(40.0, 0.0, 60.0, 60.0);
        let c = create_rect(80.0, 0.0, 60.0, 60.0);

        b.iter(|| {
            let ab = a.union(black_box(&b_path)).unwrap();
            ab.union(black_box(&c))
        })
    });

    // A union B union C union D union E (5 shapes)
    group.bench_function("union_chain_5_circles", |b| {
        let circles: Vec<_> = (0..5)
            .map(|i| create_circle((i as f32) * 30.0 + 30.0, 30.0, 25.0))
            .collect();

        b.iter(|| {
            let mut result = circles[0].clone();
            for circle in circles.iter().skip(1) {
                result = result.union(black_box(circle)).unwrap();
            }
            result
        })
    });

    // Mixed operations: (A union B) intersect C
    group.bench_function("union_then_intersect", |b| {
        let a = create_rect(0.0, 0.0, 100.0, 100.0);
        let b_path = create_rect(50.0, 0.0, 100.0, 100.0);
        let c = create_circle(75.0, 50.0, 60.0);

        b.iter(|| {
            let ab = a.union(black_box(&b_path)).unwrap();
            ab.intersect(black_box(&c))
        })
    });

    // (A difference B) union C
    group.bench_function("difference_then_union", |b| {
        let a = create_rect(0.0, 0.0, 100.0, 100.0);
        let b_path = create_circle(50.0, 50.0, 30.0);
        let c = create_rect(80.0, 80.0, 50.0, 50.0);

        b.iter(|| {
            let ab = a.difference(black_box(&b_path)).unwrap();
            ab.union(black_box(&c))
        })
    });

    // Complex chain: ((A union B) difference C) xor D
    group.bench_function("complex_chain_4_ops", |b| {
        let a = create_rect(0.0, 0.0, 100.0, 100.0);
        let b_path = create_rect(80.0, 0.0, 100.0, 100.0);
        let c = create_circle(90.0, 50.0, 30.0);
        let d = create_rect(40.0, 40.0, 100.0, 20.0);

        b.iter(|| {
            let ab = a.union(black_box(&b_path)).unwrap();
            let abc = ab.difference(black_box(&c)).unwrap();
            abc.xor(black_box(&d))
        })
    });

    // Chained with complex shapes
    group.bench_function("union_chain_3_stars", |b| {
        let stars: Vec<_> = (0..3)
            .map(|i| create_star((i as f32) * 60.0 + 40.0, 50.0, 35.0, 15.0, 5))
            .collect();

        b.iter(|| {
            let mut result = stars[0].clone();
            for star in stars.iter().skip(1) {
                result = result.union(black_box(star)).unwrap();
            }
            result
        })
    });

    // Progressive subtraction (swiss cheese effect)
    group.bench_function("progressive_subtraction_5_holes", |b| {
        let base = create_rect(0.0, 0.0, 200.0, 100.0);
        let holes: Vec<_> = (0..5)
            .map(|i| create_circle((i as f32) * 40.0 + 20.0, 50.0, 15.0))
            .collect();

        b.iter(|| {
            let mut result = base.clone();
            for hole in &holes {
                result = result.difference(black_box(hole)).unwrap();
            }
            result
        })
    });

    // Nested operations with varying complexity
    for count in [3, 5, 10].iter() {
        group.bench_with_input(
            BenchmarkId::new("union_chain_rects", count),
            count,
            |b, &cnt| {
                let rects: Vec<_> = (0..cnt)
                    .map(|i| create_rect((i as f32) * 30.0, 0.0, 50.0, 50.0))
                    .collect();

                b.iter(|| {
                    let mut result = rects[0].clone();
                    for rect in rects.iter().skip(1) {
                        result = result.union(black_box(rect)).unwrap();
                    }
                    result
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Simplify benchmarks
// ============================================================================

fn bench_simplify_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/simplify");

    // Simple path (should be fast, minimal work)
    group.bench_function("simple_rect", |b| {
        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| rect.simplify(black_box(PathFillType::Winding)))
    });

    // Self-intersecting path
    group.bench_function("self_intersecting_figure8", |b| {
        let figure8 = create_self_intersecting(50.0, 50.0, 80.0);
        b.iter(|| figure8.simplify(black_box(PathFillType::Winding)))
    });

    // Self-intersecting with even-odd fill
    group.bench_function("self_intersecting_evenodd", |b| {
        let figure8 = create_self_intersecting(50.0, 50.0, 80.0);
        b.iter(|| figure8.simplify(black_box(PathFillType::EvenOdd)))
    });

    // Star (naturally has overlapping regions)
    group.bench_function("star_5_point_winding", |b| {
        let star = create_star(50.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| star.simplify(black_box(PathFillType::Winding)))
    });

    group.bench_function("star_5_point_evenodd", |b| {
        let star = create_star(50.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| star.simplify(black_box(PathFillType::EvenOdd)))
    });

    // Complex star
    group.bench_function("star_12_point_winding", |b| {
        let star = create_star(50.0, 50.0, 50.0, 20.0, 12);
        b.iter(|| star.simplify(black_box(PathFillType::Winding)))
    });

    // Result of boolean operation (often needs simplification)
    group.bench_function("boolean_result_simplify", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        let union_result = rect1.union(&rect2).unwrap();

        b.iter(|| union_result.simplify(black_box(PathFillType::Winding)))
    });

    // Complex path with potential self-intersections
    group.bench_function("complex_bezier_simplify", |b| {
        let path = create_complex_bezier_path(50.0, 50.0, 50.0, 30);
        b.iter(|| path.simplify(black_box(PathFillType::Winding)))
    });

    // Spiral (many potential overlaps when closed)
    group.bench_function("spiral_simplify", |b| {
        let mut spiral = create_spiral(100.0, 100.0, 80.0, 3, 36);
        spiral.close_path();
        b.iter(|| spiral.simplify(black_box(PathFillType::Winding)))
    });

    // Multiple overlapping shapes combined (worst case)
    group.bench_function("many_overlapping_circles_simplify", |b| {
        let mut combined = create_circle(50.0, 50.0, 40.0);
        for i in 1..5 {
            let circle = create_circle(50.0 + (i as f32) * 15.0, 50.0, 40.0);
            combined = combined.union(&circle).unwrap();
        }
        b.iter(|| combined.simplify(black_box(PathFillType::Winding)))
    });

    group.finish();
}

// ============================================================================
// Unwind benchmarks
// ============================================================================

fn bench_unwind_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/unwind");

    // Simple rectangle
    group.bench_function("simple_rect", |b| {
        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| black_box(&rect).unwind())
    });

    // Circle
    group.bench_function("circle", |b| {
        let circle = create_circle(50.0, 50.0, 40.0);
        b.iter(|| black_box(&circle).unwind())
    });

    // Self-intersecting (figure-8)
    group.bench_function("self_intersecting", |b| {
        let figure8 = create_self_intersecting(50.0, 50.0, 80.0);
        b.iter(|| black_box(&figure8).unwind())
    });

    // Star (has overlapping regions with even-odd)
    group.bench_function("star_5_point", |b| {
        let star = create_star(50.0, 50.0, 50.0, 20.0, 5);
        b.iter(|| black_box(&star).unwind())
    });

    group.bench_function("star_8_point", |b| {
        let star = create_star(50.0, 50.0, 50.0, 25.0, 8);
        b.iter(|| black_box(&star).unwind())
    });

    // Gear shape
    group.bench_function("gear_12_teeth", |b| {
        let gear = create_gear(50.0, 50.0, 50.0, 35.0, 12);
        b.iter(|| black_box(&gear).unwind())
    });

    // Complex bezier path
    group.bench_function("complex_bezier", |b| {
        let path = create_complex_bezier_path(50.0, 50.0, 50.0, 25);
        b.iter(|| black_box(&path).unwind())
    });

    // Boolean operation result
    group.bench_function("union_result_unwind", |b| {
        let circle1 = create_circle(50.0, 50.0, 40.0);
        let circle2 = create_circle(80.0, 50.0, 40.0);
        let union_result = circle1.union(&circle2).unwrap();

        b.iter(|| black_box(&union_result).unwind())
    });

    // XOR result (often has complex winding)
    group.bench_function("xor_result_unwind", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(50.0, 50.0, 100.0, 100.0);
        let xor_result = rect1.xor(&rect2).unwrap();

        b.iter(|| black_box(&xor_result).unwind())
    });

    // Varying path complexity
    for segments in [10, 25, 50].iter() {
        group.bench_with_input(
            BenchmarkId::new("bezier_path_segments", segments),
            segments,
            |b, &seg| {
                let path = create_complex_bezier_path(50.0, 50.0, 50.0, seg);
                b.iter(|| black_box(&path).unwind())
            },
        );
    }

    group.finish();
}

// ============================================================================
// Edge case benchmarks
// ============================================================================

fn bench_edge_cases(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/edge_cases");

    // Empty path operations
    group.bench_function("empty_union_empty", |b| {
        let empty1 = Path2D::new();
        let empty2 = Path2D::new();
        b.iter(|| empty1.union(black_box(&empty2)))
    });

    group.bench_function("rect_union_empty", |b| {
        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        let empty = Path2D::new();
        b.iter(|| rect.union(black_box(&empty)))
    });

    // Identical shapes
    group.bench_function("identical_rects_union", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    group.bench_function("identical_rects_intersect", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| rect1.intersect(black_box(&rect2)))
    });

    group.bench_function("identical_rects_xor", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| rect1.xor(black_box(&rect2)))
    });

    // Touching but not overlapping
    group.bench_function("adjacent_rects_union", |b| {
        let rect1 = create_rect(0.0, 0.0, 100.0, 100.0);
        let rect2 = create_rect(100.0, 0.0, 100.0, 100.0);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    // Very small paths
    group.bench_function("tiny_rects_union", |b| {
        let rect1 = create_rect(0.0, 0.0, 0.1, 0.1);
        let rect2 = create_rect(0.05, 0.05, 0.1, 0.1);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    // Very large coordinates
    group.bench_function("large_coords_union", |b| {
        let rect1 = create_rect(10000.0, 10000.0, 100.0, 100.0);
        let rect2 = create_rect(10050.0, 10050.0, 100.0, 100.0);
        b.iter(|| rect1.union(black_box(&rect2)))
    });

    // One path completely inside another
    group.bench_function("contained_rect_difference", |b| {
        let outer = create_rect(0.0, 0.0, 100.0, 100.0);
        let inner = create_rect(25.0, 25.0, 50.0, 50.0);
        b.iter(|| outer.difference(black_box(&inner)))
    });

    // Point-like path (degenerate)
    group.bench_function("degenerate_zero_area", |b| {
        let mut point_path = Path2D::new();
        point_path.move_to(50.0, 50.0);
        point_path.line_to(50.0, 50.0);
        point_path.close_path();

        let rect = create_rect(0.0, 0.0, 100.0, 100.0);
        b.iter(|| rect.union(black_box(&point_path)))
    });

    group.finish();
}

// ============================================================================
// Stress test benchmarks
// ============================================================================

fn bench_stress_tests(c: &mut Criterion) {
    let mut group = c.benchmark_group("path_boolean/stress");
    group.sample_size(50); // Reduce sample size for expensive operations

    // Very complex paths
    group.bench_function("very_complex_union", |b| {
        let path1 = create_complex_bezier_path(100.0, 100.0, 80.0, 50);
        let path2 = create_complex_bezier_path(130.0, 100.0, 80.0, 50);
        b.iter(|| path1.union(black_box(&path2)))
    });

    // Many point star
    group.bench_function("star_24_point_simplify", |b| {
        let star = create_star(100.0, 100.0, 80.0, 30.0, 24);
        b.iter(|| star.simplify(black_box(PathFillType::Winding)))
    });

    // Deep spiral
    group.bench_function("spiral_10_turns_simplify", |b| {
        let mut spiral = create_spiral(100.0, 100.0, 90.0, 10, 36);
        spiral.close_path();
        b.iter(|| spiral.simplify(black_box(PathFillType::EvenOdd)))
    });

    // Cascaded unions
    group.bench_function("cascaded_union_20_shapes", |b| {
        let shapes: Vec<_> = (0..20)
            .map(|i| {
                let angle = (i as f32) * PI / 10.0;
                let x = 100.0 + angle.cos() * 50.0;
                let y = 100.0 + angle.sin() * 50.0;
                create_circle(x, y, 30.0)
            })
            .collect();

        b.iter(|| {
            let mut result = shapes[0].clone();
            for shape in shapes.iter().skip(1) {
                result = result.union(black_box(shape)).unwrap();
            }
            result
        })
    });

    group.finish();
}

// ============================================================================
// Criterion configuration
// ============================================================================

criterion_group!(
    benches,
    bench_union_operations,
    bench_intersect_operations,
    bench_difference_operations,
    bench_xor_operations,
    bench_complement_operations,
    bench_chained_operations,
    bench_simplify_operations,
    bench_unwind_operations,
    bench_edge_cases,
    bench_stress_tests,
);

criterion_main!(benches);
