//! Context2D tests ported from the original skia-canvas library
//! 
//! These tests verify 2D drawing context functionality including drawing operations,
//! transformations, state management, and property getters/setters.

#[path = "test_utils.rs"]
mod test_utils;
use skia_graphics_rs::{Context2D, Point, Color, BlendMode, Path2D};
use skia_safe::PaintStyle;
use skia_safe::path::FillType;

#[test]
fn test_context2d_creation() {
    // Test context creation with dimensions
    let _ctx = Context2D::new(800.0, 600.0);
    
    // Test default context creation
    let _ctx_default = Context2D::new_default();
}

#[test]
fn test_context2d_state_management() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test save/restore chaining
    ctx.save()
       .translate(100.0, 50.0)
       .rotate(45.0)
       .scale(2.0, 2.0);
       
    // Test restore
    ctx.restore();
    
    // Should be able to chain multiple saves
    ctx.save().save().save();
    ctx.restore().restore().restore();
}

#[test]
fn test_context2d_transformations() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test transformation chaining
    ctx.translate(50.0, 100.0)
       .rotate(30.0)
       .scale(1.5, 2.0)
       .translate(25.0, -50.0);
       
    // Test individual transformations don't panic
    ctx.translate(10.0, 20.0);
    ctx.rotate(15.0);
    ctx.scale(0.8, 1.2);
}

#[test]
fn test_context2d_drawing_methods() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test rectangle drawing
    ctx.fill_rect(10.0, 10.0, 100.0, 50.0);
    ctx.stroke_rect(120.0, 10.0, 100.0, 50.0);
    
    // Test text drawing
    ctx.fill_text("Hello", 10.0, 100.0);
    ctx.stroke_text("World", 10.0, 120.0);
    
    // Test method chaining
    ctx.fill_rect(10.0, 150.0, 50.0, 30.0)
       .stroke_rect(70.0, 150.0, 50.0, 30.0)
       .fill_text("Test", 10.0, 200.0);
}

#[test]
fn test_context2d_property_getters() {
    let ctx = Context2D::new(400.0, 300.0);
    
    // Test property getters exist and return reasonable values
    let _fill_style = ctx.fill_style();
    let _stroke_style = ctx.stroke_style();
    let _line_width = ctx.line_width();
    let _global_alpha = ctx.global_alpha();
    let _composite_op = ctx.global_composite_operation();
    
    // Test initial values
    assert_eq!(ctx.line_width(), 1.0); // Default stroke width in Skia
    assert_eq!(ctx.global_alpha(), 1.0); // Default alpha
}

#[test]
fn test_context2d_property_setters() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test line width setting
    ctx.set_line_width(5.0);
    assert_eq!(ctx.line_width(), 5.0);
    
    // Test global alpha setting
    ctx.set_global_alpha(0.7);
    assert_eq!(ctx.global_alpha(), 0.7);
    
    // Test invalid alpha values are ignored
    ctx.set_global_alpha(0.5);
    ctx.set_global_alpha(-0.5);  // Should be ignored
    assert_eq!(ctx.global_alpha(), 0.5);
    
    ctx.set_global_alpha(1.5);  // Should be ignored
    assert_eq!(ctx.global_alpha(), 0.5);
    
    // Test blend mode setting
    ctx.set_global_composite_operation(BlendMode::Multiply);
    assert_eq!(ctx.global_composite_operation(), BlendMode::Multiply);
}

#[test]
fn test_context2d_chaining_setters() {
    let mut ctx = Context2D::new(400.0, 300.0);
    
    // Test that setters return self for chaining
    ctx.set_line_width(3.0)
       .set_global_alpha(0.8)
       .set_global_composite_operation(BlendMode::Screen)
       .save()
       .translate(50.0, 100.0)
       .scale(1.5, 1.5)
       .fill_rect(0.0, 0.0, 100.0, 50.0)
       .restore();
       
    // Verify values were set correctly
    assert_eq!(ctx.line_width(), 3.0);
    assert_eq!(ctx.global_alpha(), 0.8);
    assert_eq!(ctx.global_composite_operation(), BlendMode::Screen);
}

#[cfg(test)]
mod context2d_style_tests {
    use super::*;
    use skia_graphics_rs::context::Dye;
    
    #[test]
    fn test_style_setting() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test setting color styles
        let red_dye = Dye::Color(Color::RED);
        let blue_dye = Dye::Color(Color::BLUE);
        
        ctx.set_fill_style(red_dye.clone());
        ctx.set_stroke_style(blue_dye.clone());
        
        // Note: We can't easily test equality of Dye due to potential 
        // complexity in gradient/pattern comparison, but we can test
        // that the methods don't panic and accept the right types
    }
}

#[cfg(test)]
mod context2d_advanced_tests {
    use super::*;
    
    #[test]
    fn test_complex_drawing_sequence() {
        let mut ctx = Context2D::new(800.0, 600.0);
        
        // Simulate a complex drawing sequence with state changes
        ctx.save()
           .set_line_width(2.0)
           .set_global_alpha(0.8)
           .translate(100.0, 100.0)
           .rotate(30.0)
           .fill_rect(-50.0, -25.0, 100.0, 50.0)
           .restore()
           .save()
           .translate(300.0, 200.0)
           .scale(1.5, 1.5)
           .stroke_rect(-30.0, -30.0, 60.0, 60.0)
           .restore();
    }
    
    #[test]
    fn test_nested_state_saves() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        let initial_alpha = ctx.global_alpha();
        
        ctx.save()
           .set_global_alpha(0.5)
           .save()
           .set_global_alpha(0.3)
           .save()
           .set_global_alpha(0.1)
           .restore()  // Should be back to 0.3
           .restore()  // Should be back to 0.5
           .restore(); // Should be back to initial
           
        assert_eq!(ctx.global_alpha(), initial_alpha);
    }
    
    #[test]
    fn test_transformation_with_drawing() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test that transformations work with drawing operations
        ctx.save()
           .translate(200.0, 150.0)  // Move to center
           .rotate(45.0)             // Rotate 45 degrees
           .fill_rect(-25.0, -25.0, 50.0, 50.0)  // Draw centered square
           .restore()
           .translate(100.0, 100.0)
           .scale(2.0, 0.5)          // Stretch horizontally, compress vertically
           .fill_rect(0.0, 0.0, 50.0, 50.0)
           .restore();
    }
}

#[cfg(test)]
mod context2d_path_tests {
    use super::*;
    
    #[test]
    fn test_path_drawing() {
        let mut ctx = Context2D::new(400.0, 300.0);
        let mut path = Path2D::new();
        
        // Build a simple path
        path.move_to(50.0, 50.0);
        path.line_to(150.0, 50.0);
        path.line_to(100.0, 150.0);
        path.close_path();
        
        // Test that path operations don't panic
        ctx.draw_path(Some(path.path.clone()), PaintStyle::Fill, None);
        ctx.draw_path(Some(path.path.clone()), PaintStyle::Stroke, None);
    }
    
    #[test]
    fn test_clip_operations() {
        let mut ctx = Context2D::new(400.0, 300.0);
        let mut path = Path2D::new();
        
        path.rect(50.0, 50.0, 100.0, 100.0);
        
        // Test clipping operations
        ctx.clip_path(Some(path.path.clone()), FillType::Winding);
        ctx.clip_path(Some(path.path.clone()), FillType::EvenOdd);
        
        // Test hit testing
        let hit_result = ctx.hit_test_path(&mut path.path.clone(), Point::new(75.0, 75.0), None, PaintStyle::Fill);
        // Point (75, 75) should be inside the rectangle (50, 50, 100, 100)
        assert!(hit_result, "Point (75, 75) should be inside the path");
    }
}

#[cfg(test)]
mod context2d_validation_tests {
    use super::*;
    
    #[test]
    fn test_alpha_validation() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test valid alpha values
        ctx.set_global_alpha(0.5);
        assert_eq!(ctx.global_alpha(), 0.5);
        
        ctx.set_global_alpha(0.0);
        assert_eq!(ctx.global_alpha(), 0.0);
        
        ctx.set_global_alpha(1.0);
        assert_eq!(ctx.global_alpha(), 1.0);
        
        // Test invalid alpha values are ignored
        ctx.set_global_alpha(0.5);
        ctx.set_global_alpha(-0.5);  // Should be ignored
        assert_eq!(ctx.global_alpha(), 0.5);
        
        ctx.set_global_alpha(1.5);  // Should be ignored
        assert_eq!(ctx.global_alpha(), 0.5);
        
        ctx.set_global_alpha(2.0);  // Should be ignored
        assert_eq!(ctx.global_alpha(), 0.5);
    }
    
    #[test]
    fn test_line_width_validation() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test valid line widths
        ctx.set_line_width(5.0);
        assert_eq!(ctx.line_width(), 5.0);
        
        ctx.set_line_width(0.5);
        assert_eq!(ctx.line_width(), 0.5);
        
        // Test that negative/invalid values are ignored
        let original_width = ctx.line_width();
        
        ctx.set_line_width(-1.0);
        assert_eq!(ctx.line_width(), original_width, "Negative line width should be ignored");
        
        ctx.set_line_width(f32::INFINITY);
        assert_eq!(ctx.line_width(), original_width, "Infinite line width should be ignored");
        
        ctx.set_line_width(f32::NAN);
        assert_eq!(ctx.line_width(), original_width, "NaN line width should be ignored");
    }
}

#[cfg(test)]
mod context2d_text_tests {
    use super::*;
    
    #[test]
    fn test_text_drawing() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test text drawing methods exist and don't panic
        ctx.fill_text("Hello", 10.0, 50.0);
        ctx.stroke_text("World", 10.0, 100.0);
        
        // Test with chaining
        ctx.fill_text("Chain", 10.0, 150.0)
           .stroke_text("Test", 10.0, 200.0);
    }
    
    #[test]
    fn test_text_with_invalid_args() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test with NaN coordinates (should not panic)
        ctx.fill_text("test", f32::NAN, 50.0);
        ctx.fill_text("test", 50.0, f32::NAN);
        ctx.stroke_text("test", f32::NAN, f32::NAN);
    }
}

#[cfg(test)]
mod context2d_bounds_tests {
    use super::*;
    
    #[test]
    fn test_bounds() {
        let ctx = Context2D::new(800.0, 600.0);
        
        // Test that bounds are set correctly on creation
        assert_eq!(ctx.bounds.width(), 800.0);
        assert_eq!(ctx.bounds.height(), 600.0);
    }
    
    #[test]
    fn test_resize() {
        let mut ctx = Context2D::new(400.0, 300.0);
        
        // Test resize operations
        ctx.reset_size((800.0, 600.0));
        assert_eq!(ctx.bounds.width(), 800.0);
        assert_eq!(ctx.bounds.height(), 600.0);
        
        ctx.resize((1024.0, 768.0));
        assert_eq!(ctx.bounds.width(), 1024.0);
        assert_eq!(ctx.bounds.height(), 768.0);
    }
}