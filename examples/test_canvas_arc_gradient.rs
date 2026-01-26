// Test script to verify Canvas2D arc and gradient operations
// Run with: cd /home/grigory/theartisanai/skia-canvas/skia-graphics-rs && cargo run --example test_canvas_arc_gradient

use std::f32::consts::PI;

fn main() {
    println!("Testing Canvas2D arc and gradient operations...\n");

    // Test 1: Simple arc with solid fill
    test_simple_arc();

    // Test 2: Arc with linear gradient fill
    test_arc_with_linear_gradient();

    // Test 3: Arc with radial gradient fill (shadow simulation)
    test_arc_with_radial_gradient();

    // Test 4: Multiple operations in sequence (simulating LEGO brick)
    test_lego_brick_simulation();

    println!("\nAll tests completed. Check /tmp/ for output images.");
}

fn test_simple_arc() {
    use skia_graphics_rs::{Canvas, Color};

    println!("Test 1: Simple arc with solid fill");

    let mut canvas = Canvas::new(200.0, 200.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Clear background to white
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 200.0, 200.0);

    // Draw a red circle
    ctx.set_fill_style_color(255, 0, 0, 255);
    ctx.begin_path();
    ctx.arc(100.0, 100.0, 50.0, 0.0, 2.0 * PI, false);
    ctx.fill();

    // Export
    match canvas.to_png(vec![ctx.clone()]) {
        Ok(png_data) => {
            std::fs::write("/tmp/test_simple_arc.png", &png_data).expect("Failed to write PNG");
            println!("  - Saved to /tmp/test_simple_arc.png ({} bytes)", png_data.len());
        }
        Err(e) => println!("  - ERROR: {}", e),
    }
}

fn test_arc_with_linear_gradient() {
    use skia_graphics_rs::{Canvas, Color};

    println!("Test 2: Arc with linear gradient fill");

    let mut canvas = Canvas::new(200.0, 200.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Clear background to white
    ctx.set_fill_style_color(255, 255, 255, 255);
    ctx.fill_rect(0.0, 0.0, 200.0, 200.0);

    // Create a 45-degree linear gradient (like lego studs)
    let radius = 50.0;
    let center_x = 100.0;
    let center_y = 100.0;
    let cos45 = (PI / 4.0).cos();
    let gradient_offset = radius * cos45;

    let mut gradient = ctx.create_linear_gradient(
        center_x - gradient_offset, center_y + gradient_offset,  // bottom-left
        center_x + gradient_offset, center_y - gradient_offset,  // top-right
    );

    let _ = gradient.add_color_stop(0.0, Color::from_argb(255, 100, 100, 100));  // dark
    let _ = gradient.add_color_stop(0.85, Color::from_argb(255, 150, 150, 150)); // mid
    let _ = gradient.add_color_stop(1.0, Color::from_argb(255, 220, 220, 220));  // bright

    ctx.set_fill_style_gradient(&gradient);
    ctx.begin_path();
    ctx.arc(center_x, center_y, radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    // Export
    match canvas.to_png(vec![ctx.clone()]) {
        Ok(png_data) => {
            std::fs::write("/tmp/test_arc_linear_gradient.png", &png_data).expect("Failed to write PNG");
            println!("  - Saved to /tmp/test_arc_linear_gradient.png ({} bytes)", png_data.len());
        }
        Err(e) => println!("  - ERROR: {}", e),
    }
}

fn test_arc_with_radial_gradient() {
    use skia_graphics_rs::{Canvas, Color};

    println!("Test 3: Arc with radial gradient fill (shadow simulation)");

    let mut canvas = Canvas::new(200.0, 200.0).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    // Clear background to light gray
    ctx.set_fill_style_color(200, 200, 200, 255);
    ctx.fill_rect(0.0, 0.0, 200.0, 200.0);

    // Create a radial gradient shadow
    let center_x = 100.0;
    let center_y = 100.0;
    let radius = 50.0;

    // Save and apply transforms like JS does for elliptical shadow
    ctx.save();
    ctx.translate(center_x, center_y);
    ctx.rotate(-PI / 4.0);  // -45 degrees
    ctx.scale(1.0, 0.85);   // Y-axis compression

    let mut gradient = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, radius);
    let _ = gradient.add_color_stop_str(0.0, "rgba(0,0,0,0.86)");
    let _ = gradient.add_color_stop_str(0.55, "rgba(0,0,0,0.7)");
    let _ = gradient.add_color_stop_str(1.0, "rgba(0,0,0,0)");

    ctx.set_fill_style_gradient(&gradient);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    ctx.restore();

    // Export
    match canvas.to_png(vec![ctx.clone()]) {
        Ok(png_data) => {
            std::fs::write("/tmp/test_arc_radial_gradient.png", &png_data).expect("Failed to write PNG");
            println!("  - Saved to /tmp/test_arc_radial_gradient.png ({} bytes)", png_data.len());
        }
        Err(e) => println!("  - ERROR: {}", e),
    }
}

fn test_lego_brick_simulation() {
    use skia_graphics_rs::{Canvas, Color};

    println!("Test 4: LEGO brick simulation (all operations combined)");

    let brick_size = 100.0;
    let mut canvas = Canvas::new(brick_size, brick_size).expect("Failed to create canvas");
    let ctx = canvas.get_context_2d();

    let base_r = 200u8;
    let base_g = 50u8;
    let base_b = 50u8;

    // 1. Fill base brick color
    ctx.set_fill_style_color(base_r, base_g, base_b, 255);
    ctx.fill_rect(0.0, 0.0, brick_size, brick_size);

    // 2. Draw border gradients
    let border_width = brick_size * 0.037;

    // Top border - gradient from bright to base
    let mut top_grad = ctx.create_linear_gradient(0.0, border_width, 0.0, 0.0);
    let _ = top_grad.add_color_stop_str(0.0, &format!("rgb({},{},{})", base_r, base_g, base_b));
    let _ = top_grad.add_color_stop_str(1.0, &format!("rgb({},{},{})",
        (base_r as u16 + 72).min(255) as u8,
        (base_g as u16 + 72).min(255) as u8,
        (base_b as u16 + 72).min(255) as u8));
    ctx.set_fill_style_gradient(&top_grad);
    ctx.fill_rect(0.0, 0.0, brick_size, border_width);

    // 3. Draw shadow ellipse
    let shadow_radius = brick_size * 0.4;
    let shadow_cx = brick_size * 0.455;
    let shadow_cy = brick_size * 0.55;

    ctx.save();
    ctx.translate(shadow_cx, shadow_cy);
    ctx.rotate(-PI / 4.0);
    ctx.scale(1.0, 0.85);

    let mut shadow_grad = ctx.create_radial_gradient(0.0, 0.0, 0.0, 0.0, 0.0, shadow_radius);
    let _ = shadow_grad.add_color_stop_str(0.0, "rgba(0,0,0,0.86)");
    let _ = shadow_grad.add_color_stop_str(0.55, "rgba(0,0,0,0.7)");
    let _ = shadow_grad.add_color_stop_str(1.0, "rgba(0,0,0,0)");

    ctx.set_fill_style_gradient(&shadow_grad);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, shadow_radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    ctx.restore();

    // 4. Draw stud (outer ridge ring with 45-deg gradient)
    let center = brick_size / 2.0;
    let stud_radius = brick_size * 0.3;  // half of 0.6 ratio
    let ridge_width = brick_size * 0.03;
    let inner_stud_radius = stud_radius - ridge_width;

    let cos45 = (PI / 4.0).cos();
    let gradient_offset = stud_radius * cos45;

    // Outer ridge
    let mut ridge_grad = ctx.create_linear_gradient(
        center - gradient_offset, center + gradient_offset,
        center + gradient_offset, center - gradient_offset,
    );
    let _ = ridge_grad.add_color_stop_str(0.0, &format!("rgb({},{},{})",
        base_r.saturating_sub(9), base_g.saturating_sub(9), base_b.saturating_sub(9)));  // dark
    let _ = ridge_grad.add_color_stop_str(0.85, &format!("rgb({},{},{})",
        (base_r as u16 + 55).min(255) as u8, (base_g as u16 + 55).min(255) as u8, (base_b as u16 + 55).min(255) as u8));  // mid
    let _ = ridge_grad.add_color_stop_str(1.0, &format!("rgb({},{},{})",
        (base_r as u16 + 105).min(255) as u8, (base_g as u16 + 105).min(255) as u8, (base_b as u16 + 105).min(255) as u8));  // bright

    ctx.set_fill_style_gradient(&ridge_grad);
    ctx.begin_path();
    ctx.arc(center, center, stud_radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    // Inner stud
    let inner_gradient_offset = inner_stud_radius * cos45;
    let mut inner_grad = ctx.create_linear_gradient(
        center - inner_gradient_offset, center + inner_gradient_offset,
        center + inner_gradient_offset, center - inner_gradient_offset,
    );
    let _ = inner_grad.add_color_stop_str(0.0, &format!("rgb({},{},{})", base_r, base_g, base_b));
    let _ = inner_grad.add_color_stop_str(0.85, &format!("rgb({},{},{})",
        (base_r as u16 + 16).min(255) as u8, (base_g as u16 + 16).min(255) as u8, (base_b as u16 + 16).min(255) as u8));
    let _ = inner_grad.add_color_stop_str(1.0, &format!("rgb({},{},{})",
        (base_r as u16 + 60).min(255) as u8, (base_g as u16 + 60).min(255) as u8, (base_b as u16 + 60).min(255) as u8));

    ctx.set_fill_style_gradient(&inner_grad);
    ctx.begin_path();
    ctx.arc(center, center, inner_stud_radius, 0.0, 2.0 * PI, false);
    ctx.fill();

    // Export
    match canvas.to_png(vec![ctx.clone()]) {
        Ok(png_data) => {
            std::fs::write("/tmp/test_lego_brick.png", &png_data).expect("Failed to write PNG");
            println!("  - Saved to /tmp/test_lego_brick.png ({} bytes)", png_data.len());
        }
        Err(e) => println!("  - ERROR: {}", e),
    }
}
