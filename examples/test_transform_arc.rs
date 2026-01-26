// Test script to specifically test the combination of transforms + arc + gradient fill
// This tests the exact pattern used in LEGO brick rendering

use std::f32::consts::PI;
use skia_graphics_rs::{Canvas, Color, CanvasGradient};

fn main() {
    test_simple_arc_fill();
    test_transformed_arc_fill();
    test_gradient_arc_fill();
    test_transformed_gradient_arc_fill();

    println!("\nAll tests completed. Check /tmp/ for output images.");
}

fn test_simple_arc_fill() {
    println!("Test 1: Simple arc + fill (no transforms)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // White background
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // Red circle at center
    ctx.set_fill_style_color(255, 0, 0, 255);
    ctx.begin_path();
    ctx.arc(50.0, 50.0, 30.0, 0.0, 2.0 * PI, false);
    ctx.fill();

    save_canvas(&mut canvas, "/tmp/test1_simple_arc.png");
}

fn test_transformed_arc_fill() {
    println!("Test 2: Arc + fill WITH transforms (save/translate/rotate/scale)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // White background
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // Red ellipse using transforms
    ctx.save();
    ctx.translate(50.0, 50.0);  // Move to center
    ctx.rotate(-PI / 4.0);       // Rotate -45 degrees
    ctx.scale(1.0, 0.85);        // Compress Y for ellipse

    ctx.set_fill_style_color(255, 0, 0, 255);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, 30.0, 0.0, 2.0 * PI, false);  // Arc at origin (transformed)
    ctx.fill();

    ctx.restore();

    save_canvas(&mut canvas, "/tmp/test2_transformed_arc.png");
}

fn test_gradient_arc_fill() {
    println!("Test 3: Arc + gradient fill (no transforms)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // White background
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // Radial gradient circle
    let mut gradient = ctx.create_radial_gradient(50.0, 50.0, 0.0, 50.0, 50.0, 30.0);
    let _ = gradient.add_color_stop_str(0.0, "rgba(0,0,0,0.9)");
    let _ = gradient.add_color_stop_str(0.5, "rgba(0,0,0,0.5)");
    let _ = gradient.add_color_stop_str(1.0, "rgba(0,0,0,0)");

    ctx.set_fill_style_gradient(&gradient);
    ctx.begin_path();
    ctx.arc(50.0, 50.0, 30.0, 0.0, 2.0 * PI, false);
    ctx.fill();

    save_canvas(&mut canvas, "/tmp/test3_gradient_arc.png");
}

fn test_transformed_gradient_arc_fill() {
    println!("Test 4: Arc + gradient fill WITH transforms (LEGO shadow pattern)");

    let mut canvas = Canvas::new(100.0, 100.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Light gray background
    ctx.set_fill_style_color(200, 200, 200, 255);
    ctx.fill_rect(0.0, 0.0, 100.0, 100.0);

    // This is the exact pattern used for LEGO shadows:
    ctx.save();
    ctx.translate(50.0, 55.0);  // Shadow offset position
    ctx.rotate(-PI / 4.0);       // -45 degrees
    ctx.scale(1.0, 0.85);        // Ellipse compression

    // Radial gradient at origin (since we translated)
    let radius = 40.0;
    let mut gradient = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, radius);
    let _ = gradient.add_color_stop_str(0.0, "rgba(0,0,0,0.86)");
    let _ = gradient.add_color_stop_str(0.55, "rgba(0,0,0,0.7)");
    let _ = gradient.add_color_stop_str(1.0, "rgba(0,0,0,0)");

    ctx.set_fill_style_gradient(&gradient);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    ctx.restore();

    save_canvas(&mut canvas, "/tmp/test4_transformed_gradient_arc.png");
}

fn save_canvas(canvas: &mut Canvas, path: &str) {
    // Clone the context first (this is how render.rs does it)
    let ctx_clone = {
        let ctx = canvas.get_context_2d();
        let _ = ctx.get_page();  // Flush pending operations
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
