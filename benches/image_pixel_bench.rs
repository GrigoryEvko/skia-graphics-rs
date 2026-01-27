//! Benchmarks for Image and pixel operations
//!
//! This benchmark suite tests the performance of image creation, pixel extraction,
//! ImageData operations, and context image manipulation methods to identify
//! bottlenecks and measure buffer pool effectiveness.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use skia_graphics_rs::{Canvas, Image, ImageData, Context2D};
use skia_graphics_rs::buffer_pool::{acquire_buffer, release_buffer};
use skia_safe::{ColorType, ColorSpace, Data, ImageInfo, AlphaType};

/// Create a test canvas with a rendering context
fn create_canvas_with_context(width: f32, height: f32) -> (Canvas, Context2D) {
    let mut canvas = Canvas::new(width, height).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d().clone();
    (canvas, ctx)
}

/// Create a test image with valid bitmap data
fn create_test_image(width: u32, height: u32) -> Image {
    // Create a valid PNG-like image by constructing raw RGBA data
    let pixel_count = (width as usize) * (height as usize);
    let mut data = Vec::with_capacity(pixel_count * 4);

    // Fill with a gradient pattern for realistic data
    for y in 0..height {
        for x in 0..width {
            let r = ((x * 255) / width.max(1)) as u8;
            let g = ((y * 255) / height.max(1)) as u8;
            let b = 128u8;
            let a = 255u8;
            data.extend_from_slice(&[r, g, b, a]);
        }
    }

    // Create image from raw RGBA data
    let mut image = Image::new();
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        ColorSpace::new_srgb(),
    );
    image.set_data(&data, Some(info));
    image
}

/// Create raw pixel data buffer for ImageData tests
fn create_pixel_buffer(width: usize, height: usize) -> Vec<u8> {
    let size = width * height * 4;
    let mut data = vec![0u8; size];
    // Fill with test pattern
    for i in 0..size {
        data[i] = (i % 256) as u8;
    }
    data
}

// =============================================================================
// Image::new() creation benchmarks
// =============================================================================

fn bench_image_new(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_new");

    group.bench_function("empty_image", |b| {
        b.iter(|| {
            black_box(Image::new())
        });
    });

    group.bench_function("default_image", |b| {
        b.iter(|| {
            black_box(Image::default())
        });
    });

    group.finish();
}

// =============================================================================
// Image::pixels() extraction benchmarks
// =============================================================================

fn bench_image_pixels(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_pixels");

    // Small image: 100x100 = 10,000 pixels = 40KB
    let small_image = create_test_image(100, 100);
    group.throughput(Throughput::Bytes(100 * 100 * 4));
    group.bench_function("small_100x100", |b| {
        b.iter(|| {
            black_box(small_image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb()))
        });
    });

    // Medium image: 500x500 = 250,000 pixels = 1MB
    let medium_image = create_test_image(500, 500);
    group.throughput(Throughput::Bytes(500 * 500 * 4));
    group.bench_function("medium_500x500", |b| {
        b.iter(|| {
            black_box(medium_image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb()))
        });
    });

    // Large image: 1920x1080 = 2,073,600 pixels = ~8MB
    let large_image = create_test_image(1920, 1080);
    group.throughput(Throughput::Bytes(1920 * 1080 * 4));
    group.bench_function("large_1920x1080", |b| {
        b.iter(|| {
            black_box(large_image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb()))
        });
    });

    group.finish();
}

// =============================================================================
// Image pixel extraction with different color types
// =============================================================================

fn bench_image_pixels_color_types(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_pixels_color_types");

    let image = create_test_image(500, 500);

    group.bench_function("RGBA8888", |b| {
        b.iter(|| {
            black_box(image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb()))
        });
    });

    group.bench_function("BGRA8888", |b| {
        b.iter(|| {
            black_box(image.pixels(ColorType::BGRA8888, ColorSpace::new_srgb()))
        });
    });

    group.bench_function("RGB888x", |b| {
        b.iter(|| {
            black_box(image.pixels(ColorType::RGB888x, ColorSpace::new_srgb()))
        });
    });

    group.finish();
}

// =============================================================================
// ImageData creation benchmarks
// =============================================================================

fn bench_imagedata_create(c: &mut Criterion) {
    let mut group = c.benchmark_group("imagedata_create");

    // ImageData::create() - creates empty buffer
    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);
        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("create_empty", &label),
            &(width, height),
            |b, &(w, h)| {
                b.iter(|| {
                    black_box(ImageData::create(
                        black_box(w),
                        black_box(h),
                        ColorType::RGBA8888,
                        ColorSpace::new_srgb(),
                    ))
                });
            },
        );
    }

    group.finish();
}

fn bench_imagedata_new(c: &mut Criterion) {
    let mut group = c.benchmark_group("imagedata_new");

    // ImageData::new() - from existing buffer
    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);
        let pixel_data = create_pixel_buffer(width as usize, height as usize);
        let buffer = Data::new_copy(&pixel_data);

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("new_from_buffer", &label),
            &(buffer.clone(), width, height),
            |b, (buf, w, h)| {
                b.iter(|| {
                    black_box(ImageData::new(
                        buf.clone(),
                        *w as f32,
                        *h as f32,
                        ColorType::RGBA8888,
                        ColorSpace::new_srgb(),
                    ))
                });
            },
        );
    }

    group.finish();
}

fn bench_imagedata_from_buffer(c: &mut Criterion) {
    let mut group = c.benchmark_group("imagedata_from_buffer");

    // ImageData::from_buffer() - validates and creates from raw bytes
    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);
        let pixel_data = create_pixel_buffer(width as usize, height as usize);

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("from_buffer", &label),
            &(pixel_data.clone(), width, height),
            |b, (data, w, h)| {
                b.iter(|| {
                    black_box(ImageData::from_buffer(
                        black_box(data),
                        black_box(*w),
                        Some(black_box(*h)),
                        ColorType::RGBA8888,
                        ColorSpace::new_srgb(),
                    ))
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// Context get_image_data() benchmarks
// =============================================================================

fn bench_get_image_data(c: &mut Criterion) {
    let mut group = c.benchmark_group("context_get_image_data");

    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);

        // Create a canvas with content to extract
        let (_, mut ctx) = create_canvas_with_context(width as f32, height as f32);
        ctx.set_fill_style_string("blue");
        ctx.fill_rect(0.0, 0.0, width as f32, height as f32);

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("get_image_data", &label),
            &(width, height),
            |b, &(w, h)| {
                b.iter(|| {
                    black_box(ctx.get_image_data(
                        black_box(0.0),
                        black_box(0.0),
                        black_box(w as f32),
                        black_box(h as f32),
                    ))
                });
            },
        );
    }

    // Benchmark partial region extraction
    group.bench_function("partial_region_100x100_from_1920x1080", |b| {
        let (_, mut ctx) = create_canvas_with_context(1920.0, 1080.0);
        ctx.set_fill_style_string("red");
        ctx.fill_rect(0.0, 0.0, 1920.0, 1080.0);

        b.iter(|| {
            black_box(ctx.get_image_data(
                black_box(100.0),
                black_box(100.0),
                black_box(100.0),
                black_box(100.0),
            ))
        });
    });

    group.finish();
}

// =============================================================================
// Context put_image_data() benchmarks
// =============================================================================

fn bench_put_image_data(c: &mut Criterion) {
    let mut group = c.benchmark_group("context_put_image_data");

    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);

        // Create ImageData to put
        let image_data = ImageData::create(
            width,
            height,
            ColorType::RGBA8888,
            ColorSpace::new_srgb(),
        ).expect("Failed to create ImageData");

        let (_, mut ctx) = create_canvas_with_context(width as f32, height as f32);

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("put_image_data", &label),
            &image_data,
            |b, data| {
                b.iter(|| {
                    ctx.put_image_data(black_box(data), black_box(0.0), black_box(0.0));
                });
            },
        );
    }

    // Benchmark put_image_data_dirty (partial update)
    let image_data = ImageData::create(
        500,
        500,
        ColorType::RGBA8888,
        ColorSpace::new_srgb(),
    ).expect("Failed to create ImageData");
    let (_, mut ctx) = create_canvas_with_context(500.0, 500.0);

    group.bench_function("put_image_data_dirty_100x100_region", |b| {
        b.iter(|| {
            ctx.put_image_data_dirty(
                black_box(&image_data),
                black_box(0.0),
                black_box(0.0),
                black_box(100.0),
                black_box(100.0),
                black_box(100.0),
                black_box(100.0),
            );
        });
    });

    group.finish();
}

// =============================================================================
// Context draw_image() benchmarks
// =============================================================================

fn bench_draw_image(c: &mut Criterion) {
    let mut group = c.benchmark_group("context_draw_image");

    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);

        // Create source image
        let image = create_test_image(width, height);
        let (_, mut ctx) = create_canvas_with_context(width as f32, height as f32);

        group.throughput(Throughput::Bytes((width * height * 4) as u64));

        // draw_image_3 - simple position
        group.bench_with_input(
            BenchmarkId::new("draw_image_3", &label),
            &image,
            |b, img| {
                b.iter(|| {
                    ctx.draw_image_3(black_box(img), black_box(0.0), black_box(0.0));
                });
            },
        );

        // draw_image_5 - position + size
        group.bench_with_input(
            BenchmarkId::new("draw_image_5", &label),
            &(image.clone(), width, height),
            |b, (img, w, h)| {
                b.iter(|| {
                    ctx.draw_image_5(
                        black_box(img),
                        black_box(0.0),
                        black_box(0.0),
                        black_box(*w as f32),
                        black_box(*h as f32),
                    );
                });
            },
        );

        // draw_image_9 - source and destination rects
        group.bench_with_input(
            BenchmarkId::new("draw_image_9", &label),
            &(image.clone(), width, height),
            |b, (img, w, h)| {
                b.iter(|| {
                    ctx.draw_image_9(
                        black_box(img),
                        black_box(0.0),
                        black_box(0.0),
                        black_box(*w as f32),
                        black_box(*h as f32),
                        black_box(0.0),
                        black_box(0.0),
                        black_box(*w as f32),
                        black_box(*h as f32),
                    );
                });
            },
        );
    }

    // Benchmark scaled drawing
    let large_image = create_test_image(1920, 1080);
    let (_, mut ctx) = create_canvas_with_context(500.0, 500.0);

    group.bench_function("draw_scaled_1920x1080_to_500x500", |b| {
        b.iter(|| {
            ctx.draw_image_5(
                black_box(&large_image),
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
// Buffer pool effectiveness benchmarks
// =============================================================================

fn bench_buffer_pool_effectiveness(c: &mut Criterion) {
    let mut group = c.benchmark_group("buffer_pool_effectiveness");

    // Test repeated pixel extractions with buffer pool
    let image = create_test_image(500, 500);
    let buffer_size = 500 * 500 * 4;

    // Benchmark: Repeated allocations WITHOUT returning to pool
    group.bench_function("repeated_alloc_no_release", |b| {
        b.iter(|| {
            let pixels = image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb());
            black_box(pixels);
            // Buffer dropped, not returned to pool
        });
    });

    // Benchmark: Repeated allocations WITH returning to pool
    group.bench_function("repeated_alloc_with_release", |b| {
        b.iter(|| {
            let pixels = image.pixels(ColorType::RGBA8888, ColorSpace::new_srgb());
            if let Some(p) = pixels {
                black_box(&p);
                release_buffer(p);
            }
        });
    });

    // Benchmark: Direct buffer pool acquire/release cycle
    group.bench_function("buffer_pool_acquire_release_cycle", |b| {
        b.iter(|| {
            let buf = acquire_buffer(black_box(buffer_size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    // Benchmark: Raw Vec allocation for comparison
    group.bench_function("raw_vec_allocation", |b| {
        b.iter(|| {
            let buf = vec![0u8; black_box(buffer_size)];
            black_box(buf);
        });
    });

    // Benchmark: Different buffer size categories
    for size in [
        (64 * 1024, "small_64KB"),
        (256 * 1024, "small_256KB"),
        (1024 * 1024, "medium_1MB"),
        (4 * 1024 * 1024, "medium_4MB"),
        (8 * 1024 * 1024, "large_8MB"),
    ] {
        group.bench_function(format!("pool_cycle_{}", size.1), |b| {
            b.iter(|| {
                let buf = acquire_buffer(black_box(size.0));
                black_box(&buf);
                release_buffer(buf);
            });
        });
    }

    // Benchmark: Warm pool vs cold pool
    group.bench_function("cold_pool_first_alloc", |b| {
        // Each iteration uses a unique size to avoid pool hits
        let mut counter = 0usize;
        b.iter(|| {
            counter += 1;
            let unique_size = buffer_size + (counter % 1000);
            let buf = acquire_buffer(black_box(unique_size));
            black_box(buf);
            // Don't release - simulates cold pool
        });
    });

    group.bench_function("warm_pool_reuse", |b| {
        // Prime the pool first
        let buf = acquire_buffer(buffer_size);
        release_buffer(buf);

        b.iter(|| {
            let buf = acquire_buffer(black_box(buffer_size));
            black_box(&buf);
            release_buffer(buf);
        });
    });

    group.finish();
}

// =============================================================================
// Image loading from data benchmarks
// =============================================================================

fn bench_image_set_data(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_set_data");

    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);

        // Create raw RGBA data
        let pixel_data = create_pixel_buffer(width as usize, height as usize);
        let info = ImageInfo::new(
            (width as i32, height as i32),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            ColorSpace::new_srgb(),
        );

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("set_data_raw_rgba", &label),
            &(pixel_data.clone(), info.clone()),
            |b, (data, img_info)| {
                b.iter(|| {
                    let mut image = Image::new();
                    black_box(image.set_data(black_box(data), Some(img_info.clone())))
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// ImageData data access benchmarks
// =============================================================================

fn bench_imagedata_access(c: &mut Criterion) {
    let mut group = c.benchmark_group("imagedata_access");

    let image_data = ImageData::create(
        500,
        500,
        ColorType::RGBA8888,
        ColorSpace::new_srgb(),
    ).expect("Failed to create ImageData");

    // Read-only access
    group.bench_function("data_slice_access", |b| {
        b.iter(|| {
            let data = image_data.data();
            black_box(data.len());
            black_box(data[0]);
        });
    });

    // Copy data for modification
    group.bench_function("data_copy", |b| {
        b.iter(|| {
            black_box(image_data.data_copy())
        });
    });

    // ImageInfo generation
    group.bench_function("image_info", |b| {
        b.iter(|| {
            black_box(image_data.image_info())
        });
    });

    group.finish();
}

// =============================================================================
// Content::from_image_data benchmark
// =============================================================================

fn bench_content_from_imagedata(c: &mut Criterion) {
    use skia_graphics_rs::Content;

    let mut group = c.benchmark_group("content_from_imagedata");

    for (width, height) in [(100, 100), (500, 500), (1920, 1080)] {
        let label = format!("{}x{}", width, height);

        let image_data = ImageData::create(
            width,
            height,
            ColorType::RGBA8888,
            ColorSpace::new_srgb(),
        ).expect("Failed to create ImageData");

        group.throughput(Throughput::Bytes((width * height * 4) as u64));
        group.bench_with_input(
            BenchmarkId::new("from_image_data", &label),
            &image_data,
            |b, data| {
                b.iter(|| {
                    black_box(Content::from_image_data(black_box(data)))
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// Round-trip benchmark (get then put)
// =============================================================================

fn bench_image_data_roundtrip(c: &mut Criterion) {
    let mut group = c.benchmark_group("image_data_roundtrip");

    for (width, height) in [(100, 100), (500, 500)] {
        let label = format!("{}x{}", width, height);

        let (_, mut ctx) = create_canvas_with_context(width as f32, height as f32);
        ctx.set_fill_style_string("green");
        ctx.fill_rect(0.0, 0.0, width as f32, height as f32);

        group.throughput(Throughput::Bytes((width * height * 4 * 2) as u64)); // get + put
        group.bench_with_input(
            BenchmarkId::new("get_then_put", &label),
            &(width, height),
            |b, &(w, h)| {
                b.iter(|| {
                    if let Some(data) = ctx.get_image_data(0.0, 0.0, w as f32, h as f32) {
                        ctx.put_image_data(black_box(&data), black_box(0.0), black_box(0.0));
                    }
                });
            },
        );
    }

    group.finish();
}

// =============================================================================
// Main benchmark groups
// =============================================================================

criterion_group!(
    image_creation,
    bench_image_new,
    bench_image_set_data,
);

criterion_group!(
    image_pixels,
    bench_image_pixels,
    bench_image_pixels_color_types,
);

criterion_group!(
    imagedata_ops,
    bench_imagedata_create,
    bench_imagedata_new,
    bench_imagedata_from_buffer,
    bench_imagedata_access,
    bench_content_from_imagedata,
);

criterion_group!(
    context_image_ops,
    bench_get_image_data,
    bench_put_image_data,
    bench_draw_image,
    bench_image_data_roundtrip,
);

criterion_group!(
    buffer_pool,
    bench_buffer_pool_effectiveness,
);

criterion_main!(
    image_creation,
    image_pixels,
    imagedata_ops,
    context_image_ops,
    buffer_pool,
);
