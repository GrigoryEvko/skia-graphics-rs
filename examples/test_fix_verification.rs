// Test to verify the fix for the draw_path inverse transform bug
// This manually applies the fix by using fill_path with an explicit Path2D
// instead of using the internal current path

use std::f32::consts::PI;
use skia_graphics_rs::{Canvas, Path2D};

fn main() {
    println!("Testing workaround for draw_path transform bug...\n");

    test_workaround_transformed_arc();
    test_workaround_transformed_gradient();

    println!("\nTests completed. Check /tmp/ for output images.");
}

fn test_workaround_transformed_arc() {
    println!("Test: Transformed arc using explicit Path2D (workaround)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // White background
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // Apply transforms
    ctx.save();
    ctx.translate(50.0, 50.0);
    ctx.rotate(-PI / 4.0);
    ctx.scale(1.0, 0.85);

    // Create an explicit Path2D and draw with fill_path
    // This bypasses the buggy draw_path logic for internal paths
    let mut path = Path2D::new();
    path.arc(0.0, 0.0, 30.0, 0.0, 2.0 * PI, false);

    ctx.set_fill_style_color(255, 0, 0, 255);
    ctx.fill_path(&path);

    ctx.restore();

    save_canvas(&mut canvas, "/tmp/test_workaround_arc.png");
}

fn test_workaround_transformed_gradient() {
    println!("Test: Transformed gradient arc using explicit Path2D (workaround)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Light gray background
    ctx.set_fill_style_color(200, 200, 200, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // Apply transforms (LEGO shadow pattern)
    ctx.save();
    ctx.translate(50.0, 55.0);
    ctx.rotate(-PI / 4.0);
    ctx.scale(1.0, 0.85);

    // Radial gradient
    let radius = 40.0;
    let mut gradient = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, radius);
    let _ = gradient.add_color_stop_str(0.0, "rgba(0,0,0,0.86)");
    let _ = gradient.add_color_stop_str(0.55, "rgba(0,0,0,0.7)");
    let _ = gradient.add_color_stop_str(1.0, "rgba(0,0,0,0)");

    ctx.set_fill_style_gradient(&gradient);

    // Create explicit Path2D
    let mut path = Path2D::new();
    path.arc(0.0, 0.0, radius, 0.0, 2.0 * PI, false);

    ctx.fill_path(&path);

    ctx.restore();

    save_canvas(&mut canvas, "/tmp/test_workaround_gradient.png");
}

fn save_canvas(canvas: &mut Canvas, path: &str) {
    let ctx_clone = {
        let ctx = canvas.get_context_2d();
        let _ = ctx.get_page();
        ctx.clone()
    };

    match canvas.to_png(vec![ctx_clone]) {
        Ok(png_data) => {
            std::fs::write(path, &png_data).expect("Failed to write PNG");
            println!("  - Saved to {} ({} bytes)", path, png_data.len());
        }
        Err(e) => println!("  - ERROR: {}", e),
    }
}
