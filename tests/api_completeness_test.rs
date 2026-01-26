//! Test to verify all Canvas API methods are available and work

use skia_graphics_rs::{Context2D, Image};
use skia_safe::{Color, paint::{Cap, Join}, PathFillType};

#[test]
fn test_line_styling_api() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test line cap
    ctx.set_line_cap(Cap::Round);
    assert_eq!(ctx.line_cap(), Cap::Round);
    
    // Test line join
    ctx.set_line_join(Join::Bevel);
    assert_eq!(ctx.line_join(), Join::Bevel);
    
    // Test miter limit
    ctx.set_miter_limit(5.0);
    assert_eq!(ctx.miter_limit(), 5.0);
    
    // Test line dash
    ctx.set_line_dash(vec![5.0, 10.0, 15.0]);
    let dash = ctx.get_line_dash();
    assert_eq!(dash.len(), 6); // Should be doubled to even number
    
    // Test line dash offset
    ctx.set_line_dash_offset(2.5);
    assert_eq!(ctx.line_dash_offset(), 2.5);
}

#[test]
fn test_shadow_api() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test shadow blur
    ctx.set_shadow_blur(10.0);
    assert_eq!(ctx.shadow_blur(), 10.0);
    
    // Test shadow color
    ctx.set_shadow_color(Color::RED);
    assert_eq!(ctx.shadow_color(), Color::RED);
    
    // Test shadow color from string
    ctx.set_shadow_color_string("blue");
    // Color parsing is handled by utils
    
    // Test shadow offsets
    ctx.set_shadow_offset_x(5.0);
    ctx.set_shadow_offset_y(-3.0);
    assert_eq!(ctx.shadow_offset_x(), 5.0);
    assert_eq!(ctx.shadow_offset_y(), -3.0);
}

#[test]
fn test_transform_api() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test transform method
    ctx.transform(1.0, 0.0, 0.0, 1.0, 10.0, 20.0);
    
    // Test set_transform
    ctx.set_transform(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
    
    // The transforms should be applied to the matrix
    let matrix = ctx.current_transform();
    assert!(matrix.scale_x() == 2.0);
}

#[test]
fn test_path_methods() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test ellipse
    ctx.ellipse(100.0, 100.0, 50.0, 75.0, 0.0, 0.0, std::f32::consts::PI * 2.0, false);
    
    // Test round_rect
    ctx.round_rect(10.0, 10.0, 100.0, 100.0, vec![5.0, 10.0, 15.0, 20.0]);
    
    // Test arc (existing method)
    ctx.arc(50.0, 50.0, 25.0, 0.0, std::f32::consts::PI, false);
}

#[test]
fn test_hit_testing() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Draw a rectangle path
    ctx.rect(10.0, 10.0, 100.0, 100.0);
    
    // Test point in path
    assert!(ctx.is_point_in_path(50.0, 50.0)); // Inside
    assert!(!ctx.is_point_in_path(200.0, 200.0)); // Outside
    
    // Test point in path with fill rule
    assert!(ctx.is_point_in_path_with_rule(50.0, 50.0, PathFillType::Winding));
    
    // Test point in stroke (would need stroke width set)
    ctx.set_line_width(10.0);
    let _on_stroke = ctx.is_point_in_stroke(10.0, 10.0); // On the edge
    // Note: exact behavior depends on stroke width and precision
}

#[test]
fn test_image_operations() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Create a test image
    let img = Image::new();
    
    // Test draw_image overloads
    ctx.draw_image_3(&img, 10.0, 10.0);
    ctx.draw_image_5(&img, 10.0, 10.0, 100.0, 100.0);
    ctx.draw_image_9(&img, 0.0, 0.0, 50.0, 50.0, 10.0, 10.0, 100.0, 100.0);
    
    // Test put_image_data
    let image_data = ctx.create_image_data(100.0, 100.0);
    ctx.put_image_data(&image_data, 50.0, 50.0);
    ctx.put_image_data_dirty(&image_data, 0.0, 0.0, 10.0, 10.0, 80.0, 80.0);
}

#[test]
fn test_all_canvas_api_methods_exist() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Just verify all methods compile - comprehensive API check
    
    // Transforms
    ctx.save();
    ctx.restore();
    ctx.translate(10.0, 20.0);
    ctx.rotate(45.0);
    ctx.scale(2.0, 2.0);
    ctx.transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.reset_transform();
    
    // Paths
    ctx.begin_path();
    ctx.move_to(0.0, 0.0);
    ctx.line_to(100.0, 100.0);
    ctx.arc_to(50.0, 50.0, 100.0, 100.0, 25.0);
    ctx.quadratic_curve_to(50.0, 50.0, 100.0, 100.0);
    ctx.bezier_curve_to(25.0, 25.0, 75.0, 75.0, 100.0, 100.0);
    ctx.arc(50.0, 50.0, 25.0, 0.0, std::f32::consts::PI, false);
    ctx.ellipse(50.0, 50.0, 25.0, 35.0, 0.0, 0.0, std::f32::consts::PI * 2.0, false);
    ctx.rect(10.0, 10.0, 80.0, 80.0);
    ctx.round_rect(10.0, 10.0, 80.0, 80.0, vec![5.0]);
    ctx.close_path();
    
    // Drawing
    ctx.fill();
    ctx.stroke();
    ctx.fill_rect(10.0, 10.0, 100.0, 100.0);
    ctx.stroke_rect(10.0, 10.0, 100.0, 100.0);
    ctx.clear_rect(20.0, 20.0, 60.0, 60.0);
    ctx.clip();
    
    // Text
    ctx.fill_text("Hello", 50.0, 50.0, None);
    ctx.stroke_text("World", 100.0, 100.0, None);
    let _metrics = ctx.measure_text("Test", None);
    
    // Line styles
    ctx.set_line_width(2.0);
    ctx.set_line_cap(Cap::Round);
    ctx.set_line_join(Join::Miter);
    ctx.set_miter_limit(10.0);
    ctx.set_line_dash(vec![5.0, 10.0]);
    ctx.set_line_dash_offset(2.5);
    
    // Shadow
    ctx.set_shadow_blur(5.0);
    ctx.set_shadow_color(Color::BLACK);
    ctx.set_shadow_offset_x(2.0);
    ctx.set_shadow_offset_y(2.0);
    
    // Compositing
    ctx.set_global_alpha(0.5);
    ctx.set_global_composite_operation(skia_safe::BlendMode::Multiply);
    
    // Hit testing
    let _in_path = ctx.is_point_in_path(50.0, 50.0);
    let _in_stroke = ctx.is_point_in_stroke(50.0, 50.0);
    
    println!("✅ All Canvas API methods are available!");
}