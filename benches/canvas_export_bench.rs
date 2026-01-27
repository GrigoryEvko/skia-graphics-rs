//! Comprehensive benchmarks for Canvas export operations
//!
//! This benchmark suite tests the performance of canvas export operations
//! including PNG, JPEG, WebP encoding at various canvas sizes and quality settings.
//!
//! Run with: cargo bench --bench canvas_export_bench
//!
//! Benchmark groups:
//! - png_export: PNG export at various canvas sizes
//! - jpeg_export: JPEG export with different quality settings
//! - webp_export: WebP export (lossy and lossless)
//! - format_comparison: Compare PNG vs JPEG vs WebP performance
//! - content_complexity: Empty canvas vs canvas with content
//! - multi_page: Multi-page PDF export
//! - density: Export with different pixel densities

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Context2D};
use std::borrow::Cow;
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

/// Draw simple content on the context (single rectangle)
fn draw_simple_content(ctx: &mut Context2D, width: f32, height: f32) {
    ctx.set_fill_style("blue".into());
    ctx.fill_rect(10.0, 10.0, width - 20.0, height - 20.0);
}

/// Draw complex content on the context (multiple shapes, gradients, paths)
fn draw_complex_content(ctx: &mut Context2D, width: f32, height: f32) {
    // Background gradient
    let mut bg = ctx.create_linear_gradient(0.0, 0.0, width, height);
    bg.add_color_stop_str(0.0, "#1a1a2e").unwrap();
    bg.add_color_stop_str(0.5, "#16213e").unwrap();
    bg.add_color_stop_str(1.0, "#0f3460").unwrap();
    ctx.set_fill_style(skia_graphics_rs::context::Dye::Gradient(bg));
    ctx.fill_rect(0.0, 0.0, width, height);

    // Multiple circles with radial gradients
    let circle_count = 10;
    for i in 0..circle_count {
        let cx = (i as f32 + 0.5) * (width / circle_count as f32);
        let cy = height / 2.0;
        let radius = (height / 4.0).min(width / (circle_count as f32 * 2.0));

        let mut gradient = ctx.create_radial_gradient(cx, cy, 0.0, cx, cy, radius);
        gradient.add_color_stop_str(0.0, "rgba(255, 255, 255, 0.8)").unwrap();
        gradient.add_color_stop_str(0.5, "rgba(230, 57, 70, 0.6)").unwrap();
        gradient.add_color_stop_str(1.0, "rgba(230, 57, 70, 0.0)").unwrap();
        ctx.set_fill_style(skia_graphics_rs::context::Dye::Gradient(gradient));

        ctx.begin_path();
        ctx.arc(cx, cy, radius, 0.0, 2.0 * PI, false);
        ctx.fill();
    }

    // Star shapes
    for i in 0..5 {
        let cx = (i as f32 + 0.5) * (width / 5.0);
        let cy = height / 4.0;
        let outer = height / 10.0;
        let inner = height / 25.0;

        ctx.set_fill_style("rgba(255, 214, 10, 0.7)".into());
        ctx.begin_path();
        for j in 0..10 {
            let radius = if j % 2 == 0 { outer } else { inner };
            let angle = (j as f32) * (PI / 5.0) - PI / 2.0;
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius;
            if j == 0 {
                ctx.move_to(x, y);
            } else {
                ctx.line_to(x, y);
            }
        }
        ctx.close_path();
        ctx.fill();
    }

    // Stroked paths
    ctx.set_stroke_style("rgba(255, 255, 255, 0.5)".into());
    ctx.set_line_width(2.0);
    for i in 0..20 {
        ctx.begin_path();
        let y = (i as f32 + 0.5) * (height / 20.0);
        ctx.move_to(0.0, y);
        for x in (0..width as i32).step_by(20) {
            let wave = (x as f32 * 0.05 + i as f32 * 0.5).sin() * 10.0;
            ctx.line_to(x as f32, y + wave);
        }
        ctx.stroke();
    }

    // Text-like rectangles (simulating text blocks)
    ctx.set_fill_style("rgba(255, 255, 255, 0.9)".into());
    for i in 0..5 {
        let y = height * 0.7 + (i as f32 * 15.0);
        let text_width = width * (0.3 + (i as f32 * 0.1));
        ctx.fill_rect(20.0, y, text_width, 10.0);
    }
}

/// Draw very complex content (stress test)
fn draw_very_complex_content(ctx: &mut Context2D, width: f32, height: f32) {
    // Fill with solid color first
    ctx.set_fill_style("white".into());
    ctx.fill_rect(0.0, 0.0, width, height);

    // Many overlapping semi-transparent circles
    for i in 0..100 {
        let cx = ((i * 73) % (width as i32)) as f32;
        let cy = ((i * 137) % (height as i32)) as f32;
        let radius = 20.0 + (i % 30) as f32;

        let r = (i * 7) % 256;
        let g = (i * 11) % 256;
        let b = (i * 13) % 256;
        ctx.set_fill_style(format!("rgba({}, {}, {}, 0.3)", r, g, b).into());

        ctx.begin_path();
        ctx.arc(cx, cy, radius, 0.0, 2.0 * PI, false);
        ctx.fill();
    }

    // Grid of rectangles
    let cell_size = 20.0;
    for x in (0..width as i32).step_by(cell_size as usize) {
        for y in (0..height as i32).step_by(cell_size as usize) {
            if (x / cell_size as i32 + y / cell_size as i32) % 2 == 0 {
                ctx.set_fill_style("rgba(0, 0, 0, 0.1)".into());
                ctx.fill_rect(x as f32, y as f32, cell_size - 2.0, cell_size - 2.0);
            }
        }
    }
}

// =============================================================================
// PNG EXPORT BENCHMARKS
// =============================================================================

fn bench_png_export_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("png_export/size");

    // Small canvas (100x100) - 10,000 pixels
    group.throughput(Throughput::Elements(100 * 100));
    group.bench_function("100x100", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_simple_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Medium canvas (500x500) - 250,000 pixels
    group.throughput(Throughput::Elements(500 * 500));
    group.bench_function("500x500", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_simple_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Large canvas (1920x1080) - 2,073,600 pixels
    group.throughput(Throughput::Elements(1920 * 1080));
    group.bench_function("1920x1080", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_simple_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Very large canvas (4K: 3840x2160) - 8,294,400 pixels
    group.throughput(Throughput::Elements(3840 * 2160));
    group.bench_function("3840x2160_4K", |b| {
        let (mut canvas, ctx) = setup_canvas(3840.0, 2160.0);
        draw_simple_content(ctx, 3840.0, 2160.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// JPEG EXPORT BENCHMARKS
// =============================================================================

fn bench_jpeg_export_quality(c: &mut Criterion) {
    let mut group = c.benchmark_group("jpeg_export/quality");

    // Test different JPEG quality settings
    for quality in [0.1, 0.5, 0.75, 0.92, 1.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("quality", format!("{:.0}%", quality * 100.0)),
            quality,
            |b, &quality| {
                let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
                draw_complex_content(ctx, 1920.0, 1080.0);
                let pages = vec![ctx.clone()];

                let mut options = canvas.export_options();
                options.format = Cow::Borrowed("jpeg");
                options.quality = quality;

                b.iter(|| {
                    black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
                });
            },
        );
    }

    group.finish();
}

fn bench_jpeg_export_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("jpeg_export/size");

    // Small canvas
    group.throughput(Throughput::Elements(100 * 100));
    group.bench_function("100x100", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_simple_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // Medium canvas
    group.throughput(Throughput::Elements(500 * 500));
    group.bench_function("500x500", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_simple_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // Large canvas
    group.throughput(Throughput::Elements(1920 * 1080));
    group.bench_function("1920x1080", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_simple_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    group.finish();
}

fn bench_jpeg_downsample(c: &mut Criterion) {
    let mut group = c.benchmark_group("jpeg_export/downsample");

    // Test JPEG chroma downsampling (4:2:0 vs 4:4:4)
    for downsample in [false, true].iter() {
        let name = if *downsample { "4:2:0" } else { "4:4:4" };
        group.bench_with_input(
            BenchmarkId::new("chroma", name),
            downsample,
            |b, &downsample| {
                let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
                draw_complex_content(ctx, 1920.0, 1080.0);
                let pages = vec![ctx.clone()];

                let mut options = canvas.export_options();
                options.format = Cow::Borrowed("jpeg");
                options.quality = 0.92;
                options.jpeg_downsample = downsample;

                b.iter(|| {
                    black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// WEBP EXPORT BENCHMARKS
// =============================================================================

fn bench_webp_export_quality(c: &mut Criterion) {
    let mut group = c.benchmark_group("webp_export/quality");

    // Test different WebP quality settings (100% triggers lossless mode)
    for quality in [0.5, 0.75, 0.92, 1.0].iter() {
        let mode = if *quality >= 1.0 { "lossless" } else { "lossy" };
        group.bench_with_input(
            BenchmarkId::new(mode, format!("{:.0}%", quality * 100.0)),
            quality,
            |b, &quality| {
                let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
                draw_complex_content(ctx, 1920.0, 1080.0);
                let pages = vec![ctx.clone()];

                let mut options = canvas.export_options();
                options.format = Cow::Borrowed("webp");
                options.quality = quality;

                b.iter(|| {
                    black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
                });
            },
        );
    }

    group.finish();
}

fn bench_webp_export_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("webp_export/size");

    // Small canvas
    group.throughput(Throughput::Elements(100 * 100));
    group.bench_function("100x100", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_simple_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    // Medium canvas
    group.throughput(Throughput::Elements(500 * 500));
    group.bench_function("500x500", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_simple_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    // Large canvas
    group.throughput(Throughput::Elements(1920 * 1080));
    group.bench_function("1920x1080", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_simple_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// FORMAT COMPARISON BENCHMARKS
// =============================================================================

fn bench_format_comparison_small(c: &mut Criterion) {
    let mut group = c.benchmark_group("format_comparison/100x100");
    group.throughput(Throughput::Elements(100 * 100));

    // PNG
    group.bench_function("png", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_complex_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // JPEG
    group.bench_function("jpeg", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_complex_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // WebP
    group.bench_function("webp", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_complex_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    group.finish();
}

fn bench_format_comparison_medium(c: &mut Criterion) {
    let mut group = c.benchmark_group("format_comparison/500x500");
    group.throughput(Throughput::Elements(500 * 500));

    // PNG
    group.bench_function("png", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_complex_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // JPEG
    group.bench_function("jpeg", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_complex_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // WebP
    group.bench_function("webp", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_complex_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    group.finish();
}

fn bench_format_comparison_large(c: &mut Criterion) {
    let mut group = c.benchmark_group("format_comparison/1920x1080");
    group.throughput(Throughput::Elements(1920 * 1080));

    // PNG
    group.bench_function("png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // JPEG
    group.bench_function("jpeg", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // WebP
    group.bench_function("webp", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_webp(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// CONTENT COMPLEXITY BENCHMARKS
// =============================================================================

fn bench_content_empty_vs_filled(c: &mut Criterion) {
    let mut group = c.benchmark_group("content_complexity/1920x1080");

    // Empty canvas (just transparent pixels)
    group.bench_function("empty_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        // Don't draw anything - canvas is empty/transparent
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Simple content (single rectangle)
    group.bench_function("simple_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_simple_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Complex content (gradients, paths, many shapes)
    group.bench_function("complex_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // Very complex content (stress test)
    group.bench_function("very_complex_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_very_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    group.finish();
}

fn bench_content_jpeg_complexity(c: &mut Criterion) {
    let mut group = c.benchmark_group("content_complexity_jpeg/1920x1080");

    // Empty canvas (solid color for JPEG - no transparency)
    group.bench_function("solid_white", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        ctx.set_fill_style("white".into());
        ctx.fill_rect(0.0, 0.0, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // Complex content
    group.bench_function("complex", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    // Very complex content (stress test)
    group.bench_function("very_complex", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_very_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_jpeg(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// MULTI-PAGE EXPORT BENCHMARKS
// =============================================================================

fn bench_multi_page_pdf(c: &mut Criterion) {
    let mut group = c.benchmark_group("multi_page_pdf");

    // Single page PDF
    group.bench_function("1_page", |b| {
        let (mut canvas, ctx) = setup_canvas(800.0, 600.0);
        draw_complex_content(ctx, 800.0, 600.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_pdf(pages.clone()).unwrap())
        });
    });

    // 5 page PDF
    group.bench_function("5_pages", |b| {
        let (mut canvas, ctx) = setup_canvas(800.0, 600.0);
        draw_complex_content(ctx, 800.0, 600.0);

        // Create multiple pages by cloning the context
        let mut pages = Vec::new();
        for _ in 0..5 {
            pages.push(ctx.clone());
        }

        b.iter(|| {
            black_box(canvas.to_pdf(pages.clone()).unwrap())
        });
    });

    // 10 page PDF
    group.bench_function("10_pages", |b| {
        let (mut canvas, ctx) = setup_canvas(800.0, 600.0);
        draw_complex_content(ctx, 800.0, 600.0);

        let mut pages = Vec::new();
        for _ in 0..10 {
            pages.push(ctx.clone());
        }

        b.iter(|| {
            black_box(canvas.to_pdf(pages.clone()).unwrap())
        });
    });

    // 20 page PDF
    group.bench_function("20_pages", |b| {
        let (mut canvas, ctx) = setup_canvas(800.0, 600.0);
        draw_complex_content(ctx, 800.0, 600.0);

        let mut pages = Vec::new();
        for _ in 0..20 {
            pages.push(ctx.clone());
        }

        b.iter(|| {
            black_box(canvas.to_pdf(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// DENSITY (DPI) BENCHMARKS
// =============================================================================

fn bench_density_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("density/png");

    // Test different pixel densities (affects output resolution)
    for density in [1.0, 1.5, 2.0, 3.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("density", format!("{}x", density)),
            density,
            |b, &density| {
                let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
                draw_complex_content(ctx, 500.0, 500.0);
                let pages = vec![ctx.clone()];

                let mut options = canvas.export_options();
                options.format = Cow::Borrowed("png");
                options.density = density;

                b.iter(|| {
                    black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// SVG EXPORT BENCHMARKS
// =============================================================================

fn bench_svg_export(c: &mut Criterion) {
    let mut group = c.benchmark_group("svg_export");

    // Small canvas
    group.bench_function("100x100", |b| {
        let (mut canvas, ctx) = setup_canvas(100.0, 100.0);
        draw_simple_content(ctx, 100.0, 100.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_svg(pages.clone()).unwrap())
        });
    });

    // Medium canvas with complex content
    group.bench_function("500x500_complex", |b| {
        let (mut canvas, ctx) = setup_canvas(500.0, 500.0);
        draw_complex_content(ctx, 500.0, 500.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_svg(pages.clone()).unwrap())
        });
    });

    // Large canvas
    group.bench_function("1920x1080", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_simple_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_svg(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// MATTE (BACKGROUND COLOR) BENCHMARKS
// =============================================================================

fn bench_matte_background(c: &mut Criterion) {
    let mut group = c.benchmark_group("matte_background/png");

    // Without matte (transparent background)
    group.bench_function("transparent", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        let mut options = canvas.export_options();
        options.format = Cow::Borrowed("png");
        options.matte = None;

        b.iter(|| {
            black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
        });
    });

    // With white matte
    group.bench_function("white_matte", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        let mut options = canvas.export_options();
        options.format = Cow::Borrowed("png");
        options.matte = Some(skia_safe::Color::WHITE);

        b.iter(|| {
            black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
        });
    });

    // With black matte
    group.bench_function("black_matte", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        let mut options = canvas.export_options();
        options.format = Cow::Borrowed("png");
        options.matte = Some(skia_safe::Color::BLACK);

        b.iter(|| {
            black_box(canvas.to_buffer_sync(pages.clone(), options.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// OUTPUT SIZE BENCHMARKS (measure compression ratios indirectly)
// =============================================================================

fn bench_output_size_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("output_analysis/1920x1080");

    // This benchmark measures both time and allows observing output sizes
    // for different content types and formats

    // PNG with gradients (should compress well)
    group.bench_function("gradient_heavy_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);

        // Fill with smooth gradient (compresses well in PNG)
        let mut gradient = ctx.create_linear_gradient(0.0, 0.0, 1920.0, 1080.0);
        gradient.add_color_stop_str(0.0, "blue").unwrap();
        gradient.add_color_stop_str(1.0, "red").unwrap();
        ctx.set_fill_style(skia_graphics_rs::context::Dye::Gradient(gradient));
        ctx.fill_rect(0.0, 0.0, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    // PNG with noise-like pattern (compresses poorly)
    group.bench_function("noisy_png", |b| {
        let (mut canvas, ctx) = setup_canvas(1920.0, 1080.0);
        draw_very_complex_content(ctx, 1920.0, 1080.0);
        let pages = vec![ctx.clone()];

        b.iter(|| {
            black_box(canvas.to_png(pages.clone()).unwrap())
        });
    });

    group.finish();
}

// =============================================================================
// CRITERION GROUPS AND MAIN
// =============================================================================

criterion_group!(
    name = png_benches;
    config = Criterion::default();
    targets = bench_png_export_sizes
);

criterion_group!(
    name = jpeg_benches;
    config = Criterion::default();
    targets = bench_jpeg_export_quality, bench_jpeg_export_sizes, bench_jpeg_downsample
);

criterion_group!(
    name = webp_benches;
    config = Criterion::default();
    targets = bench_webp_export_quality, bench_webp_export_sizes
);

criterion_group!(
    name = format_comparison_benches;
    config = Criterion::default();
    targets = bench_format_comparison_small, bench_format_comparison_medium, bench_format_comparison_large
);

criterion_group!(
    name = content_benches;
    config = Criterion::default();
    targets = bench_content_empty_vs_filled, bench_content_jpeg_complexity
);

criterion_group!(
    name = multi_page_benches;
    config = Criterion::default();
    targets = bench_multi_page_pdf
);

criterion_group!(
    name = density_benches;
    config = Criterion::default();
    targets = bench_density_scaling
);

criterion_group!(
    name = svg_benches;
    config = Criterion::default();
    targets = bench_svg_export
);

criterion_group!(
    name = matte_benches;
    config = Criterion::default();
    targets = bench_matte_background
);

criterion_group!(
    name = output_analysis_benches;
    config = Criterion::default();
    targets = bench_output_size_analysis
);

criterion_main!(
    png_benches,
    jpeg_benches,
    webp_benches,
    format_comparison_benches,
    content_benches,
    multi_page_benches,
    density_benches,
    svg_benches,
    matte_benches,
    output_analysis_benches
);
