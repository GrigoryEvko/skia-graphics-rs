//! Comprehensive benchmarks for CanvasPattern operations.
//!
//! This benchmark suite measures the performance of pattern creation, shader generation,
//! transformation, and drawing operations with various configurations.
//!
//! Run with: cargo bench --bench pattern_bench
//!
//! Benchmark groups:
//! - creation: Pattern creation from different sources (image, canvas, image_data)
//! - shader: Shader generation for different pattern types
//! - transform: set_transform operations on patterns
//! - drawing: Pattern fill vs solid color comparison
//! - repeat_modes: Different repeat modes ("repeat", "repeat-x", "repeat-y", "no-repeat")
//! - tile_sizes: Small vs large pattern tiles

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Context2D, DOMMatrix, ImageData, Image};
use skia_graphics_rs::context::{Dye, PatternSource};
use skia_graphics_rs::filter::{ImageFilter, FilterQuality};
use skia_safe::{ColorType, ColorSpace, Matrix, TileMode};
use std::f32::consts::PI;

/// Create a canvas with the specified dimensions and return the canvas and a static context reference.
///
/// SAFETY: Returns a raw pointer cast to &mut Context2D to avoid borrow checker
/// issues in benchmarks. The Canvas must outlive the context reference.
fn setup_canvas(width: f32, height: f32) -> (Canvas, &'static mut Context2D) {
    let mut canvas = Canvas::new(width, height).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();
    let ctx_ptr = ctx as *mut Context2D;
    (canvas, unsafe { &mut *ctx_ptr })
}

/// Create a checkerboard ImageData pattern of given size
fn create_checkerboard_image_data(size: u32) -> ImageData {
    let pixel_count = (size * size) as usize;
    let mut data = vec![0u8; pixel_count * 4];

    for y in 0..size {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            let is_white = ((x / 4) + (y / 4)) % 2 == 0;
            let color = if is_white { 255 } else { 0 };
            data[i] = color;     // R
            data[i + 1] = color; // G
            data[i + 2] = color; // B
            data[i + 3] = 255;   // A
        }
    }

    ImageData::from_buffer(
        &data,
        size,
        Some(size),
        ColorType::RGBA8888,
        ColorSpace::new_srgb(),
    ).expect("Failed to create ImageData")
}

/// Create an Image from raw pixel data
fn create_test_image(width: u32, height: u32) -> Image {
    let pixel_count = (width * height) as usize;
    let mut data = vec![0u8; pixel_count * 4];

    // Create a gradient pattern
    for y in 0..height {
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            data[i] = ((x as f32 / width as f32) * 255.0) as u8;     // R
            data[i + 1] = ((y as f32 / height as f32) * 255.0) as u8; // G
            data[i + 2] = 128; // B
            data[i + 3] = 255; // A
        }
    }

    let mut image = Image::new();
    let info = skia_safe::ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        skia_safe::AlphaType::Unpremul,
        ColorSpace::new_srgb(),
    );
    image.set_data(&data, Some(info));
    image
}

/// Create a pattern canvas with a simple design
fn create_pattern_canvas(size: f32) -> Canvas {
    let mut pattern_canvas = Canvas::new(size, size).expect("Failed to create pattern canvas");
    let ctx = pattern_canvas.get_context_2d();

    // Draw a simple pattern: quadrants of different colors
    ctx.set_fill_style("red".into());
    ctx.fill_rect(0.0, 0.0, size / 2.0, size / 2.0);
    ctx.set_fill_style("blue".into());
    ctx.fill_rect(size / 2.0, 0.0, size / 2.0, size / 2.0);
    ctx.set_fill_style("green".into());
    ctx.fill_rect(0.0, size / 2.0, size / 2.0, size / 2.0);
    ctx.set_fill_style("yellow".into());
    ctx.fill_rect(size / 2.0, size / 2.0, size / 2.0, size / 2.0);

    pattern_canvas
}

/// Create a complex pattern canvas with curves and gradients
fn create_complex_pattern_canvas(size: f32) -> Canvas {
    let mut pattern_canvas = Canvas::new(size, size).expect("Failed to create pattern canvas");
    let ctx = pattern_canvas.get_context_2d();

    // Background
    ctx.set_fill_style("white".into());
    ctx.fill_rect(0.0, 0.0, size, size);

    // Circle
    ctx.set_fill_style("rgba(255, 0, 0, 0.5)".into());
    ctx.begin_path();
    ctx.arc(size / 2.0, size / 2.0, size / 3.0, 0.0, 2.0 * PI, false);
    ctx.fill();

    // Border
    ctx.set_stroke_style("black".into());
    ctx.set_line_width(2.0);
    ctx.stroke_rect(1.0, 1.0, size - 2.0, size - 2.0);

    pattern_canvas
}

// =============================================================================
// PATTERN CREATION BENCHMARKS
// =============================================================================

fn bench_pattern_creation_from_image(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/creation/from_image");

    // Test with different image sizes
    for size in [16, 32, 64, 128, 256].iter() {
        group.bench_with_input(
            BenchmarkId::new("size", size),
            size,
            |b, &size| {
                let image = create_test_image(size, size);
                let (_canvas, _ctx) = setup_canvas(500.0, 500.0);

                b.iter(|| {
                    skia_graphics_rs::CanvasPattern::from_image(
                        black_box(&image),
                        black_box(500.0),
                        black_box(500.0),
                        black_box((TileMode::Repeat, TileMode::Repeat)),
                    )
                });
            },
        );
    }

    group.finish();
}

fn bench_pattern_creation_from_canvas(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/creation/from_canvas");

    // Test with different pattern canvas sizes
    for size in [10.0, 50.0, 100.0, 200.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("size", *size as u32),
            size,
            |b, &size| {
                let mut pattern_canvas = create_pattern_canvas(size);
                let pattern_ctx = pattern_canvas.get_context_2d();

                b.iter(|| {
                    skia_graphics_rs::CanvasPattern::from_canvas(
                        black_box(pattern_ctx),
                        black_box((TileMode::Repeat, TileMode::Repeat)),
                    )
                });
            },
        );
    }

    // Test with complex pattern content
    group.bench_function("complex_100x100", |b| {
        let mut pattern_canvas = create_complex_pattern_canvas(100.0);
        let pattern_ctx = pattern_canvas.get_context_2d();

        b.iter(|| {
            skia_graphics_rs::CanvasPattern::from_canvas(
                black_box(pattern_ctx),
                black_box((TileMode::Repeat, TileMode::Repeat)),
            )
        });
    });

    group.finish();
}

fn bench_pattern_creation_from_image_data(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/creation/from_image_data");

    // Test with different image data sizes
    for size in [8, 16, 32, 64, 128].iter() {
        group.bench_with_input(
            BenchmarkId::new("size", size),
            size,
            |b, &size| {
                let image_data = create_checkerboard_image_data(size);

                b.iter(|| {
                    skia_graphics_rs::CanvasPattern::from_image_data(
                        black_box(&image_data),
                        black_box((TileMode::Repeat, TileMode::Repeat)),
                    )
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// SHADER GENERATION BENCHMARKS
// =============================================================================

fn bench_shader_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/shader");

    // Shader from bitmap pattern
    group.bench_function("bitmap_pattern", |b| {
        let image = create_test_image(64, 64);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );
        let filter = ImageFilter { smoothing: true, quality: FilterQuality::Low };

        b.iter(|| {
            black_box(pattern.shader(black_box(filter.clone())))
        });
    });

    // Shader from vector pattern (canvas-based)
    group.bench_function("vector_pattern", |b| {
        let mut pattern_canvas = create_pattern_canvas(50.0);
        let pattern_ctx = pattern_canvas.get_context_2d();
        let pattern = skia_graphics_rs::CanvasPattern::from_canvas(
            pattern_ctx, (TileMode::Repeat, TileMode::Repeat)
        );
        let filter = ImageFilter { smoothing: true, quality: FilterQuality::Low };

        b.iter(|| {
            black_box(pattern.shader(black_box(filter.clone())))
        });
    });

    // Shader with different repeat modes
    let repeat_modes = [
        ("repeat", (TileMode::Repeat, TileMode::Repeat)),
        ("repeat_x", (TileMode::Repeat, TileMode::Decal)),
        ("repeat_y", (TileMode::Decal, TileMode::Repeat)),
        ("no_repeat", (TileMode::Decal, TileMode::Decal)),
    ];

    for (name, mode) in repeat_modes.iter() {
        group.bench_with_input(
            BenchmarkId::new("repeat_mode", name),
            mode,
            |b, mode| {
                let image = create_test_image(64, 64);
                let pattern = skia_graphics_rs::CanvasPattern::from_image(
                    &image, 500.0, 500.0, *mode
                );
                let filter = ImageFilter { smoothing: true, quality: FilterQuality::Low };

                b.iter(|| {
                    black_box(pattern.shader(black_box(filter.clone())))
                });
            },
        );
    }

    // Shader generation with different pattern sizes
    for size in [16, 64, 256].iter() {
        group.bench_with_input(
            BenchmarkId::new("pattern_size", size),
            size,
            |b, &size| {
                let image = create_test_image(size, size);
                let pattern = skia_graphics_rs::CanvasPattern::from_image(
                    &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
                );
                let filter = ImageFilter { smoothing: true, quality: FilterQuality::Low };

                b.iter(|| {
                    black_box(pattern.shader(black_box(filter.clone())))
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// SET_TRANSFORM BENCHMARKS
// =============================================================================

fn bench_set_transform(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/set_transform");

    // set_transform with identity matrix
    group.bench_function("identity", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );
        let matrix = Matrix::new_identity();

        b.iter(|| {
            pattern.set_transform(black_box(matrix));
        });
    });

    // set_transform with rotation
    group.bench_function("rotation", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );
        let mut matrix = Matrix::new_identity();
        matrix.set_rotate(45.0, None);

        b.iter(|| {
            pattern.set_transform(black_box(matrix));
        });
    });

    // set_transform with scale
    group.bench_function("scale", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );
        let mut matrix = Matrix::new_identity();
        matrix.set_scale((2.0, 2.0), None);

        b.iter(|| {
            pattern.set_transform(black_box(matrix));
        });
    });

    // set_transform_affine
    group.bench_function("affine", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            pattern.set_transform_affine(
                black_box(1.5), black_box(0.2),
                black_box(0.1), black_box(1.5),
                black_box(10.0), black_box(20.0),
            );
        });
    });

    // set_transform_from_dom_matrix
    group.bench_function("from_dom_matrix", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );
        let dom_matrix = DOMMatrix::from_2d(1.5, 0.2, 0.1, 1.5, 10.0, 20.0);

        b.iter(|| {
            pattern.set_transform_from_dom_matrix(black_box(&dom_matrix));
        });
    });

    // Complex transform chain
    group.bench_function("complex_chain", |b| {
        let image = create_test_image(64, 64);
        let mut pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            // Simulate a common transform sequence
            let mut matrix = Matrix::new_identity();
            matrix.pre_translate((50.0, 50.0));
            matrix.pre_rotate(black_box(30.0), None);
            matrix.pre_scale((0.5, 0.5), None);
            pattern.set_transform(matrix);
        });
    });

    group.finish();
}

// =============================================================================
// DRAWING BENCHMARKS: PATTERN VS SOLID COLOR
// =============================================================================

fn bench_drawing_pattern_vs_solid(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/drawing/vs_solid");

    // Baseline: solid color fill
    group.bench_function("solid_color", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_fill_style("blue".into());

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern fill (small tile - many repeats)
    group.bench_function("pattern_small_tile", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(10.0, 10.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("red".into());
        pattern_ctx.fill_rect(0.0, 0.0, 5.0, 5.0);
        pattern_ctx.set_fill_style("white".into());
        pattern_ctx.fill_rect(5.0, 5.0, 5.0, 5.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern fill (medium tile)
    group.bench_function("pattern_medium_tile", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(50.0, 50.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("green".into());
        pattern_ctx.fill_rect(0.0, 0.0, 50.0, 50.0);
        pattern_ctx.set_fill_style("white".into());
        pattern_ctx.begin_path();
        pattern_ctx.arc(25.0, 25.0, 15.0, 0.0, 2.0 * PI, false);
        pattern_ctx.fill();

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern fill (large tile - few repeats)
    group.bench_function("pattern_large_tile", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(200.0, 200.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("purple".into());
        pattern_ctx.fill_rect(0.0, 0.0, 200.0, 200.0);
        pattern_ctx.set_fill_style("gold".into());
        pattern_ctx.fill_rect(50.0, 50.0, 100.0, 100.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Bitmap pattern from ImageData
    group.bench_function("pattern_from_image_data", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        let image_data = create_checkerboard_image_data(32);

        let pattern = ctx.create_pattern(
            PatternSource::ImageData(&image_data),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// REPEAT MODES BENCHMARKS
// =============================================================================

fn bench_repeat_modes(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/repeat_modes");

    let modes = [
        ("repeat", "repeat"),
        ("repeat_x", "repeat-x"),
        ("repeat_y", "repeat-y"),
        ("no_repeat", "no-repeat"),
    ];

    for (name, mode) in modes.iter() {
        group.bench_with_input(
            BenchmarkId::new("mode", name),
            mode,
            |b, mode| {
                let (_canvas, ctx) = setup_canvas(500.0, 500.0);

                let mut pattern_canvas = Canvas::new(50.0, 50.0).expect("Failed to create pattern canvas");
                let pattern_ctx = pattern_canvas.get_context_2d();
                pattern_ctx.set_fill_style("coral".into());
                pattern_ctx.fill_rect(0.0, 0.0, 50.0, 50.0);
                pattern_ctx.set_fill_style("teal".into());
                pattern_ctx.fill_rect(10.0, 10.0, 30.0, 30.0);

                let pattern = ctx.create_pattern(
                    PatternSource::Context(pattern_ctx),
                    mode
                ).unwrap();
                ctx.set_fill_style(Dye::Pattern(pattern));

                b.iter(|| {
                    ctx.fill_rect(
                        black_box(0.0),
                        black_box(0.0),
                        black_box(500.0),
                        black_box(500.0),
                    );
                });
            },
        );
    }

    // Test repeat mode impact on different fill areas
    group.bench_function("repeat_large_area", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        let mut pattern_canvas = Canvas::new(20.0, 20.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("navy".into());
        pattern_ctx.fill_rect(0.0, 0.0, 20.0, 20.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(1000.0),
                black_box(1000.0),
            );
        });
    });

    group.bench_function("no_repeat_large_area", |b| {
        let (_canvas, ctx) = setup_canvas(1000.0, 1000.0);

        let mut pattern_canvas = Canvas::new(20.0, 20.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("navy".into());
        pattern_ctx.fill_rect(0.0, 0.0, 20.0, 20.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "no-repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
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
// TILE SIZE BENCHMARKS
// =============================================================================

fn bench_tile_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/tile_sizes");

    // Very small tile (8x8) - maximum repetition
    group.throughput(Throughput::Elements(1));

    for size in [8, 16, 32, 64, 128, 256].iter() {
        group.bench_with_input(
            BenchmarkId::new("tile_size", size),
            size,
            |b, &size| {
                let (_canvas, ctx) = setup_canvas(512.0, 512.0);

                let size_f = size as f32;
                let mut pattern_canvas = Canvas::new(size_f, size_f).expect("Failed to create pattern canvas");
                let pattern_ctx = pattern_canvas.get_context_2d();

                // Draw pattern content
                pattern_ctx.set_fill_style("maroon".into());
                pattern_ctx.fill_rect(0.0, 0.0, size_f, size_f);
                pattern_ctx.set_fill_style("gold".into());
                pattern_ctx.fill_rect(size_f * 0.25, size_f * 0.25, size_f * 0.5, size_f * 0.5);

                let pattern = ctx.create_pattern(
                    PatternSource::Context(pattern_ctx),
                    "repeat"
                ).unwrap();
                ctx.set_fill_style(Dye::Pattern(pattern));

                b.iter(|| {
                    ctx.fill_rect(
                        black_box(0.0),
                        black_box(0.0),
                        black_box(512.0),
                        black_box(512.0),
                    );
                });
            },
        );
    }

    // Compare bitmap vs vector pattern performance at same size
    group.bench_function("bitmap_64x64", |b| {
        let (_canvas, ctx) = setup_canvas(512.0, 512.0);
        let image_data = create_checkerboard_image_data(64);

        let pattern = ctx.create_pattern(
            PatternSource::ImageData(&image_data),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(512.0),
                black_box(512.0),
            );
        });
    });

    group.bench_function("vector_64x64", |b| {
        let (_canvas, ctx) = setup_canvas(512.0, 512.0);

        let mut pattern_canvas = Canvas::new(64.0, 64.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();

        // Draw checkerboard in canvas
        for y in 0..8 {
            for x in 0..8 {
                let is_white = (x + y) % 2 == 0;
                ctx.set_fill_style(if is_white { "white" } else { "black" }.into());
                pattern_ctx.fill_rect(x as f32 * 8.0, y as f32 * 8.0, 8.0, 8.0);
            }
        }

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(512.0),
                black_box(512.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// PATTERN WITH TRANSFORMATIONS BENCHMARKS
// =============================================================================

fn bench_pattern_with_transforms(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/drawing_with_transform");

    // Pattern without transform (baseline)
    group.bench_function("no_transform", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(40.0, 40.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("orange".into());
        pattern_ctx.fill_rect(0.0, 0.0, 40.0, 40.0);
        pattern_ctx.set_fill_style("black".into());
        pattern_ctx.fill_rect(10.0, 10.0, 20.0, 20.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern with rotation transform
    group.bench_function("with_rotation", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(40.0, 40.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("orange".into());
        pattern_ctx.fill_rect(0.0, 0.0, 40.0, 40.0);
        pattern_ctx.set_fill_style("black".into());
        pattern_ctx.fill_rect(10.0, 10.0, 20.0, 20.0);

        let mut pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();

        // Apply rotation transform to pattern
        let mut matrix = Matrix::new_identity();
        matrix.set_rotate(45.0, None);
        pattern.set_transform(matrix);

        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern with scale transform
    group.bench_function("with_scale", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(40.0, 40.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("cyan".into());
        pattern_ctx.fill_rect(0.0, 0.0, 40.0, 40.0);
        pattern_ctx.set_fill_style("magenta".into());
        pattern_ctx.fill_rect(10.0, 10.0, 20.0, 20.0);

        let mut pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();

        // Apply scale transform to pattern
        let mut matrix = Matrix::new_identity();
        matrix.set_scale((2.0, 2.0), None);
        pattern.set_transform(matrix);

        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Pattern with complex transform (rotate + scale + translate)
    group.bench_function("with_complex_transform", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(40.0, 40.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("lime".into());
        pattern_ctx.fill_rect(0.0, 0.0, 40.0, 40.0);
        pattern_ctx.set_fill_style("purple".into());
        pattern_ctx.fill_rect(10.0, 10.0, 20.0, 20.0);

        let mut pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();

        // Apply complex transform to pattern
        let mut matrix = Matrix::new_identity();
        matrix.pre_translate((10.0, 10.0));
        matrix.pre_rotate(30.0, None);
        matrix.pre_scale((1.5, 1.5), None);
        pattern.set_transform(matrix);

        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.fill_rect(
                black_box(0.0),
                black_box(0.0),
                black_box(500.0),
                black_box(500.0),
            );
        });
    });

    // Drawing with context transform (not pattern transform)
    group.bench_function("context_transform", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(40.0, 40.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("salmon".into());
        pattern_ctx.fill_rect(0.0, 0.0, 40.0, 40.0);
        pattern_ctx.set_fill_style("olive".into());
        pattern_ctx.fill_rect(10.0, 10.0, 20.0, 20.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            ctx.save();
            ctx.translate(250.0, 250.0);
            ctx.rotate(black_box(0.5));
            ctx.translate(-250.0, -250.0);
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
            ctx.restore();
        });
    });

    group.finish();
}

// =============================================================================
// PATTERN UTILITY METHODS BENCHMARKS
// =============================================================================

fn bench_pattern_utils(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/utils");

    // is_opaque check for bitmap pattern
    group.bench_function("is_opaque_bitmap", |b| {
        let image = create_test_image(64, 64);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.is_opaque())
        });
    });

    // is_opaque check for vector pattern
    group.bench_function("is_opaque_vector", |b| {
        let mut pattern_canvas = create_pattern_canvas(50.0);
        let pattern_ctx = pattern_canvas.get_context_2d();
        let pattern = skia_graphics_rs::CanvasPattern::from_canvas(
            pattern_ctx, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.is_opaque())
        });
    });

    // description() method
    group.bench_function("description", |b| {
        let image = create_test_image(64, 64);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.description())
        });
    });

    // dimensions() method
    group.bench_function("dimensions", |b| {
        let image = create_test_image(64, 64);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.dimensions())
        });
    });

    // repeat_mode() method
    group.bench_function("repeat_mode", |b| {
        let image = create_test_image(64, 64);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.repeat_mode())
        });
    });

    // Clone performance
    group.bench_function("clone_small", |b| {
        let image = create_test_image(32, 32);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.clone())
        });
    });

    group.bench_function("clone_large", |b| {
        let image = create_test_image(256, 256);
        let pattern = skia_graphics_rs::CanvasPattern::from_image(
            &image, 500.0, 500.0, (TileMode::Repeat, TileMode::Repeat)
        );

        b.iter(|| {
            black_box(pattern.clone())
        });
    });

    group.finish();
}

// =============================================================================
// END-TO-END WORKFLOW BENCHMARKS
// =============================================================================

fn bench_pattern_workflow(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/workflow");

    // Complete workflow: create pattern, set style, draw
    group.bench_function("complete_from_canvas", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        b.iter(|| {
            // Create pattern canvas
            let mut pattern_canvas = Canvas::new(30.0, 30.0).expect("Failed to create pattern canvas");
            let pattern_ctx = pattern_canvas.get_context_2d();
            pattern_ctx.set_fill_style("red".into());
            pattern_ctx.fill_rect(0.0, 0.0, 15.0, 15.0);
            pattern_ctx.set_fill_style("blue".into());
            pattern_ctx.fill_rect(15.0, 15.0, 15.0, 15.0);

            // Create pattern and draw
            let pattern = ctx.create_pattern(
                PatternSource::Context(pattern_ctx),
                "repeat"
            ).unwrap();
            ctx.set_fill_style(Dye::Pattern(pattern));
            ctx.fill_rect(black_box(0.0), black_box(0.0), black_box(500.0), black_box(500.0));
        });
    });

    // Workflow with transform
    group.bench_function("complete_with_transform", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        b.iter(|| {
            let mut pattern_canvas = Canvas::new(30.0, 30.0).expect("Failed to create pattern canvas");
            let pattern_ctx = pattern_canvas.get_context_2d();
            pattern_ctx.set_fill_style("green".into());
            pattern_ctx.fill_rect(0.0, 0.0, 30.0, 30.0);
            pattern_ctx.set_fill_style("white".into());
            pattern_ctx.fill_rect(5.0, 5.0, 20.0, 20.0);

            let mut pattern = ctx.create_pattern(
                PatternSource::Context(pattern_ctx),
                "repeat"
            ).unwrap();

            // Apply transform
            let mut matrix = Matrix::new_identity();
            matrix.set_rotate(black_box(15.0), None);
            pattern.set_transform(matrix);

            ctx.set_fill_style(Dye::Pattern(pattern));
            ctx.fill_rect(0.0, 0.0, 500.0, 500.0);
        });
    });

    // Reusing pattern (common pattern)
    group.bench_function("reuse_pattern", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(25.0, 25.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("purple".into());
        pattern_ctx.fill_rect(0.0, 0.0, 25.0, 25.0);
        pattern_ctx.set_fill_style("yellow".into());
        pattern_ctx.fill_rect(5.0, 5.0, 15.0, 15.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_fill_style(Dye::Pattern(pattern));

        b.iter(|| {
            // Draw multiple rectangles with same pattern
            ctx.fill_rect(black_box(0.0), black_box(0.0), black_box(200.0), black_box(200.0));
            ctx.fill_rect(black_box(250.0), black_box(0.0), black_box(200.0), black_box(200.0));
            ctx.fill_rect(black_box(0.0), black_box(250.0), black_box(200.0), black_box(200.0));
            ctx.fill_rect(black_box(250.0), black_box(250.0), black_box(200.0), black_box(200.0));
        });
    });

    // Switching between patterns
    group.bench_function("switch_patterns", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        // Create two patterns
        let mut pattern_canvas1 = Canvas::new(20.0, 20.0).expect("Failed to create pattern canvas");
        let pattern_ctx1 = pattern_canvas1.get_context_2d();
        pattern_ctx1.set_fill_style("red".into());
        pattern_ctx1.fill_rect(0.0, 0.0, 20.0, 20.0);
        let pattern1 = ctx.create_pattern(PatternSource::Context(pattern_ctx1), "repeat").unwrap();

        let mut pattern_canvas2 = Canvas::new(20.0, 20.0).expect("Failed to create pattern canvas");
        let pattern_ctx2 = pattern_canvas2.get_context_2d();
        pattern_ctx2.set_fill_style("blue".into());
        pattern_ctx2.fill_rect(0.0, 0.0, 20.0, 20.0);
        let pattern2 = ctx.create_pattern(PatternSource::Context(pattern_ctx2), "repeat").unwrap();

        b.iter(|| {
            ctx.set_fill_style(Dye::Pattern(pattern1.clone()));
            ctx.fill_rect(black_box(0.0), black_box(0.0), black_box(250.0), black_box(250.0));

            ctx.set_fill_style(Dye::Pattern(pattern2.clone()));
            ctx.fill_rect(black_box(250.0), black_box(0.0), black_box(250.0), black_box(250.0));

            ctx.set_fill_style(Dye::Pattern(pattern1.clone()));
            ctx.fill_rect(black_box(0.0), black_box(250.0), black_box(250.0), black_box(250.0));

            ctx.set_fill_style(Dye::Pattern(pattern2.clone()));
            ctx.fill_rect(black_box(250.0), black_box(250.0), black_box(250.0), black_box(250.0));
        });
    });

    group.finish();
}

// =============================================================================
// STROKE WITH PATTERN BENCHMARKS
// =============================================================================

fn bench_stroke_with_pattern(c: &mut Criterion) {
    let mut group = c.benchmark_group("pattern/stroke");

    // Stroke with solid color (baseline)
    group.bench_function("solid_color", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);
        ctx.set_stroke_style("black".into());
        ctx.set_line_width(10.0);

        b.iter(|| {
            ctx.stroke_rect(
                black_box(50.0),
                black_box(50.0),
                black_box(400.0),
                black_box(400.0),
            );
        });
    });

    // Stroke with pattern
    group.bench_function("pattern", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(20.0, 20.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("red".into());
        pattern_ctx.fill_rect(0.0, 0.0, 10.0, 10.0);
        pattern_ctx.set_fill_style("white".into());
        pattern_ctx.fill_rect(10.0, 10.0, 10.0, 10.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_stroke_style(Dye::Pattern(pattern));
        ctx.set_line_width(10.0);

        b.iter(|| {
            ctx.stroke_rect(
                black_box(50.0),
                black_box(50.0),
                black_box(400.0),
                black_box(400.0),
            );
        });
    });

    // Stroke path with pattern
    group.bench_function("pattern_path", |b| {
        let (_canvas, ctx) = setup_canvas(500.0, 500.0);

        let mut pattern_canvas = Canvas::new(15.0, 15.0).expect("Failed to create pattern canvas");
        let pattern_ctx = pattern_canvas.get_context_2d();
        pattern_ctx.set_fill_style("blue".into());
        pattern_ctx.fill_rect(0.0, 0.0, 15.0, 15.0);
        pattern_ctx.set_fill_style("yellow".into());
        pattern_ctx.fill_rect(3.0, 3.0, 9.0, 9.0);

        let pattern = ctx.create_pattern(
            PatternSource::Context(pattern_ctx),
            "repeat"
        ).unwrap();
        ctx.set_stroke_style(Dye::Pattern(pattern));
        ctx.set_line_width(15.0);

        b.iter(|| {
            ctx.begin_path();
            ctx.move_to(50.0, 250.0);
            ctx.line_to(150.0, 100.0);
            ctx.line_to(250.0, 250.0);
            ctx.line_to(350.0, 100.0);
            ctx.line_to(450.0, 250.0);
            ctx.stroke();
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
    targets = bench_pattern_creation_from_image,
              bench_pattern_creation_from_canvas,
              bench_pattern_creation_from_image_data
);

criterion_group!(
    name = shader_benches;
    config = Criterion::default();
    targets = bench_shader_generation
);

criterion_group!(
    name = transform_benches;
    config = Criterion::default();
    targets = bench_set_transform
);

criterion_group!(
    name = drawing_benches;
    config = Criterion::default();
    targets = bench_drawing_pattern_vs_solid
);

criterion_group!(
    name = repeat_mode_benches;
    config = Criterion::default();
    targets = bench_repeat_modes
);

criterion_group!(
    name = tile_size_benches;
    config = Criterion::default();
    targets = bench_tile_sizes
);

criterion_group!(
    name = transform_drawing_benches;
    config = Criterion::default();
    targets = bench_pattern_with_transforms
);

criterion_group!(
    name = utils_benches;
    config = Criterion::default();
    targets = bench_pattern_utils
);

criterion_group!(
    name = workflow_benches;
    config = Criterion::default();
    targets = bench_pattern_workflow
);

criterion_group!(
    name = stroke_benches;
    config = Criterion::default();
    targets = bench_stroke_with_pattern
);

criterion_main!(
    creation_benches,
    shader_benches,
    transform_benches,
    drawing_benches,
    repeat_mode_benches,
    tile_size_benches,
    transform_drawing_benches,
    utils_benches,
    workflow_benches,
    stroke_benches
);
