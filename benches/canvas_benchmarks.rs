//! Comprehensive benchmarks for Canvas operations
//!
//! This benchmark suite tests the performance of all Canvas API operations
//! to identify bottlenecks and track performance improvements.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use skia_graphics_rs::{Canvas, Context2D, Path2D, CanvasGradient, Filter, DOMMatrix};
use skia_graphics_rs::{Image, ImageData};
use rand::prelude::*;

// Helper function to create a test canvas
fn create_canvas(width: f32, height: f32) -> Canvas {
    Canvas::new(width, height).expect("Failed to create canvas")
}

// Benchmark basic drawing operations
fn bench_drawing_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("drawing");
    
    // Benchmark fill_rect with different sizes
    for size in [10.0, 100.0, 500.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("fill_rect", size),
            size,
            |b, &size| {
                let mut canvas = create_canvas(1000.0, 1000.0);
                let ctx = canvas.get_context("2d");
                let mut rng = thread_rng();
                b.iter(|| {
                    let x = rng.gen_range(0.0..500.0);
                    let y = rng.gen_range(0.0..500.0);
                    ctx.fill_rect(black_box(x), black_box(y), black_box(size), black_box(size));
                });
            },
        );
    }
    
    // Benchmark stroke_rect
    for size in [10.0, 100.0, 500.0].iter() {
        group.bench_with_input(
            BenchmarkId::new("stroke_rect", size),
            size,
            |b, &size| {
                let mut canvas = create_canvas(1000.0, 1000.0);
                let ctx = canvas.get_context("2d");
                let mut rng = thread_rng();
                b.iter(|| {
                    let x = rng.gen_range(0.0..500.0);
                    let y = rng.gen_range(0.0..500.0);
                    ctx.stroke_rect(black_box(x), black_box(y), black_box(size), black_box(size));
                });
            },
        );
    }
    
    // Benchmark clear_rect
    group.bench_function("clear_rect", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.clear_rect(black_box(0.0), black_box(0.0), black_box(100.0), black_box(100.0));
        });
    });
    
    group.finish();
}

// Benchmark path operations
fn bench_path_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("path");
    
    // Benchmark creating paths with different complexities
    group.bench_function("create_simple_path", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            path.move_to(black_box(0.0), black_box(0.0));
            path.line_to(black_box(100.0), black_box(100.0));
            path.line_to(black_box(0.0), black_box(100.0));
            path.close_path();
        });
    });
    
    group.bench_function("create_complex_path", |b| {
        b.iter(|| {
            let mut path = Path2D::new();
            for i in 0..100 {
                let angle = (i as f32) * 0.1;
                let x = angle.cos() * 100.0;
                let y = angle.sin() * 100.0;
                if i == 0 {
                    path.move_to(black_box(x), black_box(y));
                } else {
                    path.line_to(black_box(x), black_box(y));
                }
            }
            path.close_path();
        });
    });
    
    // Benchmark path filling and stroking
    group.bench_function("fill_path", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let mut path = Path2D::new();
        path.rect(0.0, 0.0, 100.0, 100.0);
        
        b.iter(|| {
            ctx.fill_path(&path);
        });
    });
    
    group.bench_function("stroke_path", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let mut path = Path2D::new();
        path.rect(0.0, 0.0, 100.0, 100.0);
        
        b.iter(|| {
            ctx.stroke_path(&path);
        });
    });
    
    // Benchmark arc operations
    group.bench_function("arc", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        
        b.iter(|| {
            ctx.begin_path();
            ctx.arc(black_box(50.0), black_box(50.0), black_box(40.0), 
                   black_box(0.0), black_box(std::f32::consts::PI * 2.0), 
                   black_box(false));
            ctx.fill();
        });
    });
    
    group.finish();
}

// Benchmark text operations
fn bench_text_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("text");
    
    // Benchmark fill_text with different text lengths
    for text in ["Hi", "Hello World", "Lorem ipsum dolor sit amet, consectetur adipiscing elit"].iter() {
        group.bench_with_input(
            BenchmarkId::new("fill_text", text.len()),
            text,
            |b, text| {
                let mut canvas = create_canvas(1000.0, 1000.0);
                let ctx = canvas.get_context("2d");
                ctx.set_font("20px Arial");
                b.iter(|| {
                    ctx.fill_text(black_box(text), black_box(50.0), black_box(50.0), None);
                });
            },
        );
    }
    
    // Benchmark stroke_text
    group.bench_function("stroke_text", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        ctx.set_font("20px Arial");
        b.iter(|| {
            ctx.stroke_text(black_box("Hello World"), black_box(50.0), black_box(50.0), None);
        });
    });
    
    // Benchmark measure_text - this is often a bottleneck
    group.bench_function("measure_text_short", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        ctx.set_font("20px Arial");
        b.iter(|| {
            ctx.measure_text(black_box("Hello"), None);
        });
    });
    
    group.bench_function("measure_text_long", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        ctx.set_font("20px Arial");
        let long_text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.";
        b.iter(|| {
            ctx.measure_text(black_box(long_text), None);
        });
    });
    
    // Benchmark font setting
    group.bench_function("set_font", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let fonts = vec![
            "12px Arial",
            "14px Helvetica",
            "16px 'Times New Roman'",
            "bold 18px sans-serif",
            "italic 20px serif",
        ];
        let mut i = 0;
        b.iter(|| {
            ctx.set_font(black_box(&fonts[i % fonts.len()]));
            i += 1;
        });
    });
    
    group.finish();
}

// Benchmark image operations
fn bench_image_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("image");
    
    // Create test image data
    let width = 100;
    let height = 100;
    let mut data = vec![0u8; width * height * 4];
    for i in 0..data.len() {
        data[i] = (i % 255) as u8;
    }
    
    // Benchmark get_image_data
    group.bench_function("get_image_data", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        // Draw something first
        ctx.fill_rect(0.0, 0.0, 100.0, 100.0);
        
        b.iter(|| {
            ctx.get_image_data(black_box(0.0), black_box(0.0), 
                              black_box(100.0), black_box(100.0));
        });
    });
    
    // Benchmark put_image_data
    group.bench_function("put_image_data", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let image_data = ImageData::new(width as u32, height as u32, Some(data.clone()))
            .expect("Failed to create ImageData");
        
        b.iter(|| {
            ctx.put_image_data(&image_data, black_box(0.0), black_box(0.0), 
                              None, None, None, None);
        });
    });
    
    // Benchmark draw_image (if we had a loaded image)
    // This would require creating an actual image first
    
    group.finish();
}

// Benchmark transformation operations
fn bench_transform_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("transform");
    
    // Benchmark individual transformations
    group.bench_function("translate", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.translate(black_box(10.0), black_box(10.0));
        });
    });
    
    group.bench_function("rotate", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.rotate(black_box(0.1));
        });
    });
    
    group.bench_function("scale", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.scale(black_box(1.1), black_box(1.1));
        });
    });
    
    // Benchmark save/restore
    group.bench_function("save_restore", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.save();
            ctx.translate(10.0, 10.0);
            ctx.rotate(0.1);
            ctx.scale(1.1, 1.1);
            ctx.restore();
        });
    });
    
    // Benchmark setting transform matrix
    group.bench_function("set_transform", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let matrix = DOMMatrix::new_with_values(1.0, 0.0, 0.0, 1.0, 10.0, 10.0);
        b.iter(|| {
            ctx.set_transform_matrix(&matrix);
        });
    });
    
    group.finish();
}

// Benchmark style operations
fn bench_style_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("style");
    
    // Benchmark color parsing and setting
    group.bench_function("set_fill_style_color", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let colors = vec![
            "red", "#FF0000", "rgb(255, 0, 0)", "rgba(255, 0, 0, 0.5)",
            "hsl(0, 100%, 50%)", "hsla(0, 100%, 50%, 0.5)",
        ];
        let mut i = 0;
        b.iter(|| {
            ctx.set_fill_style_color(black_box(colors[i % colors.len()]));
            i += 1;
        });
    });
    
    // Benchmark gradient creation
    group.bench_function("create_linear_gradient", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            let gradient = ctx.create_linear_gradient(
                black_box(0.0), black_box(0.0), 
                black_box(100.0), black_box(100.0)
            );
            gradient.add_color_stop(0.0, "red").unwrap();
            gradient.add_color_stop(1.0, "blue").unwrap();
        });
    });
    
    group.bench_function("create_radial_gradient", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            let gradient = ctx.create_radial_gradient(
                black_box(50.0), black_box(50.0), black_box(0.0),
                black_box(50.0), black_box(50.0), black_box(50.0)
            );
            gradient.add_color_stop(0.0, "red").unwrap();
            gradient.add_color_stop(1.0, "blue").unwrap();
        });
    });
    
    // Benchmark shadow settings
    group.bench_function("set_shadows", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.set_shadow_color(black_box("rgba(0, 0, 0, 0.5)"));
            ctx.set_shadow_blur(black_box(5.0));
            ctx.set_shadow_offset_x(black_box(2.0));
            ctx.set_shadow_offset_y(black_box(2.0));
        });
    });
    
    // Benchmark filter parsing and setting
    group.bench_function("set_filter", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let filters = vec![
            "blur(5px)",
            "brightness(150%)",
            "contrast(200%)",
            "grayscale(100%)",
            "blur(2px) brightness(110%)",
        ];
        let mut i = 0;
        b.iter(|| {
            ctx.set_filter(black_box(filters[i % filters.len()]));
            i += 1;
        });
    });
    
    group.finish();
}

// Benchmark compositing operations
fn bench_compositing_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("compositing");
    
    // Benchmark global alpha
    group.bench_function("set_global_alpha", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let mut alpha = 0.0;
        b.iter(|| {
            ctx.set_global_alpha(black_box(alpha));
            alpha = (alpha + 0.1) % 1.0;
        });
    });
    
    // Benchmark composite operations
    group.bench_function("set_global_composite_operation", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let operations = vec![
            "source-over", "source-in", "source-out", "source-atop",
            "destination-over", "destination-in", "destination-out",
            "lighter", "copy", "xor", "multiply", "screen", "overlay",
        ];
        let mut i = 0;
        b.iter(|| {
            ctx.set_global_composite_operation(black_box(operations[i % operations.len()]));
            i += 1;
        });
    });
    
    group.finish();
}

// Benchmark clipping operations
fn bench_clipping_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("clipping");
    
    // Benchmark rectangular clipping
    group.bench_function("clip_rect", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            ctx.save();
            ctx.begin_path();
            ctx.rect(black_box(10.0), black_box(10.0), black_box(100.0), black_box(100.0));
            ctx.clip();
            ctx.restore();
        });
    });
    
    // Benchmark path clipping
    group.bench_function("clip_path", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        let mut path = Path2D::new();
        path.arc(50.0, 50.0, 40.0, 0.0, std::f32::consts::PI * 2.0, false);
        
        b.iter(|| {
            ctx.save();
            ctx.clip_path(&path);
            ctx.restore();
        });
    });
    
    group.finish();
}

// Benchmark state management
fn bench_state_management(c: &mut Criterion) {
    let mut group = c.benchmark_group("state");
    
    // Benchmark deep save/restore stack
    group.bench_function("deep_save_restore", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            for _ in 0..10 {
                ctx.save();
                ctx.translate(1.0, 1.0);
            }
            for _ in 0..10 {
                ctx.restore();
            }
        });
    });
    
    // Benchmark state reset
    group.bench_function("reset", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        b.iter(|| {
            // Modify state
            ctx.translate(10.0, 10.0);
            ctx.rotate(0.5);
            ctx.set_fill_style_color("red");
            ctx.set_global_alpha(0.5);
            // Reset
            ctx.reset();
        });
    });
    
    group.finish();
}

// Benchmark hit testing operations
fn bench_hit_testing(c: &mut Criterion) {
    let mut group = c.benchmark_group("hit_testing");
    
    // Benchmark isPointInPath
    group.bench_function("is_point_in_path", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        ctx.begin_path();
        ctx.rect(10.0, 10.0, 100.0, 100.0);
        
        b.iter(|| {
            ctx.is_point_in_path(black_box(50.0), black_box(50.0), None);
        });
    });
    
    // Benchmark isPointInStroke
    group.bench_function("is_point_in_stroke", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let ctx = canvas.get_context("2d");
        ctx.begin_path();
        ctx.rect(10.0, 10.0, 100.0, 100.0);
        ctx.set_line_width(5.0);
        
        b.iter(|| {
            ctx.is_point_in_stroke(black_box(12.0), black_box(12.0));
        });
    });
    
    group.finish();
}

// Benchmark canvas operations
fn bench_canvas_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("canvas");
    
    // Benchmark canvas creation
    group.bench_function("create_canvas", |b| {
        b.iter(|| {
            create_canvas(black_box(1000.0), black_box(1000.0));
        });
    });
    
    // Benchmark canvas resize
    group.bench_function("resize_canvas", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        let mut size = 1000.0;
        b.iter(|| {
            size = if size == 1000.0 { 1200.0 } else { 1000.0 };
            canvas.resize(black_box(size), black_box(size));
        });
    });
    
    // Benchmark context creation
    group.bench_function("get_context", |b| {
        let mut canvas = create_canvas(1000.0, 1000.0);
        b.iter(|| {
            canvas.get_context(black_box("2d"));
        });
    });
    
    group.finish();
}

// Benchmark export operations
fn bench_export_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("export");
    
    // Create a canvas with some content
    let mut canvas = create_canvas(100.0, 100.0);
    let ctx = canvas.get_context("2d");
    ctx.set_fill_style_color("red");
    ctx.fill_rect(10.0, 10.0, 80.0, 80.0);
    
    // Benchmark PNG export
    group.bench_function("to_buffer_png", |b| {
        b.iter(|| {
            canvas.to_buffer("png", 1.0);
        });
    });
    
    // Benchmark JPEG export
    group.bench_function("to_buffer_jpeg", |b| {
        b.iter(|| {
            canvas.to_buffer("jpeg", 0.9);
        });
    });
    
    // Benchmark WebP export
    group.bench_function("to_buffer_webp", |b| {
        b.iter(|| {
            canvas.to_buffer("webp", 0.9);
        });
    });
    
    group.finish();
}

// Main benchmark groups
criterion_group!(
    benches,
    bench_drawing_operations,
    bench_path_operations,
    bench_text_operations,
    bench_image_operations,
    bench_transform_operations,
    bench_style_operations,
    bench_compositing_operations,
    bench_clipping_operations,
    bench_state_management,
    bench_hit_testing,
    bench_canvas_operations,
    bench_export_operations
);

criterion_main!(benches);