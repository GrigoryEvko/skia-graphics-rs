//! Test suite for skia-graphics-rs library
//! 
//! This test suite contains exact ports of the original skia-canvas JavaScript tests
//! to verify that our Rust implementation produces identical behavior.

// Test utilities module
#[path = "test_utils.rs"]
pub mod test_utils;

// Exact test ports from original JavaScript test suite
mod canvas_tests_exact;
mod context2d_tests_exact;
mod path2d_tests_exact;

// Re-export test utilities for use in test modules
pub use test_utils::*;

#[cfg(test)]
mod integration_tests {
    
    use skia_graphics_rs::*;
    use skia_graphics_rs::canvas::CanvasOptions;
    
    #[test]
    fn test_library_basic_functionality() {
        // High-level integration test to verify library loads and basic functionality works
        let canvas_result = Canvas::new(400.0, 300.0);
        assert!(canvas_result.is_ok(), "Canvas creation should succeed");
        
        let mut canvas = canvas_result.unwrap();
        let ctx = canvas.get_context_2d();
        
        // Test basic drawing operations don't panic
        ctx.save();
        ctx.translate(50.0, 50.0);
        ctx.scale(1.5, 1.5);
        ctx.rotate(std::f32::consts::PI / 4.0);
        ctx.restore();
        
        // Test path operations don't panic
        let mut path = Path2D::new();
        path.move_to(10.0, 10.0);
        path.line_to(100.0, 100.0);
        path.close_path();
        
        // Test that convenience methods exist
        let _circle = Path2D::circle(50.0, 50.0, 25.0);
        let _rect = Path2D::rectangle(10.0, 20.0, 100.0, 80.0);
        
        // If we reach here, basic functionality is working
        assert!(true);
    }
    
    #[test]
    fn test_error_handling() {
        // Test that our error handling improvements work
        let invalid_canvas = Canvas::new(-100.0, 200.0);
        assert!(invalid_canvas.is_err(), "Invalid canvas dimensions should fail");
        
        // Zero dimensions are actually allowed (as per original JS tests)
        let zero_canvas = Canvas::new(0.0, 200.0);
        assert!(zero_canvas.is_ok(), "Zero dimensions should succeed");
        
        let nan_canvas = Canvas::new(f32::NAN, 200.0);
        assert!(nan_canvas.is_err(), "NaN dimensions should fail");
        
        // Test that our custom error types are working
        if let Err(e) = invalid_canvas {
            let error_string = e.to_string();
            assert!(error_string.contains("Invalid") || error_string.contains("dimension"));
        }
    }
    
    #[test]
    fn test_builder_patterns() {
        // Test that our ergonomic builder patterns work
        let options = CanvasOptions::new()
            .with_text_contrast(0.8)
            .with_text_gamma(1.8);
        
        let canvas = Canvas::with_options(400.0, 300.0, options);
        assert!(canvas.is_ok(), "Canvas creation with options should succeed");
        
        // Test Path2D builder patterns
        let mut path = Path2D::new();
        path.move_to_point(Point::new(0.0, 0.0))
            .line_to_point(Point::new(100.0, 100.0))
            .close();
        
        assert!(!path.is_empty(), "Builder pattern path should not be empty");
        
        // Test convenience constructors
        let circle = Path2D::circle(100.0, 100.0, 50.0);
        assert!(!circle.is_empty(), "Circle constructor should create non-empty path");
        
        let rect = Path2D::rectangle(10.0, 20.0, 100.0, 80.0);
        assert!(!rect.is_empty(), "Rectangle constructor should create non-empty path");
    }
    
    #[test]
    fn test_method_chaining() {
        // Test that our method chaining works
        let mut canvas = Canvas::new(400.0, 300.0).unwrap();
        let ctx = canvas.get_context_2d();
        
        // Test Context2D chaining
        ctx.save()
           .translate(50.0, 50.0)
           .scale(1.5, 1.5)
           .set_line_width(3.0)
           .set_global_alpha(0.8);
        
        // Verify values were set (before restore)
        assert_eq!(ctx.line_width(), 3.0);
        assert_eq!(ctx.global_alpha(), 0.8);
        
        // Now restore and check that values reset
        ctx.restore();
        assert_eq!(ctx.line_width(), 1.0); // Default line width
        assert_eq!(ctx.global_alpha(), 1.0); // Default alpha
    }
}

#[cfg(test)]
mod api_compliance_tests {
    
    use skia_graphics_rs::*;
    
    #[test]
    fn test_canvas_api_compliance() {
        // Test that Canvas API matches original expectations
        let mut canvas = Canvas::new(512.0, 512.0).unwrap();
        
        // Test property access
        assert_eq!(canvas.width(), 512.0);
        assert_eq!(canvas.height(), 512.0);
        
        // Test size operations
        let (w, h) = canvas.size();
        assert_eq!(w, 512.0);
        assert_eq!(h, 512.0);
        
        // Test resize operations
        canvas.set_width(400.0).unwrap();
        canvas.set_height(300.0).unwrap();
        assert_eq!(canvas.width(), 400.0);
        assert_eq!(canvas.height(), 300.0);
        
        // Test context creation
        let ctx = canvas.get_context_2d();
        assert_eq!(ctx.bounds.width(), 400.0);
        assert_eq!(ctx.bounds.height(), 300.0);
    }
    
    #[test]
    fn test_context2d_api_compliance() {
        // Test that Context2D API matches original expectations
        let mut canvas = Canvas::new(400.0, 300.0).unwrap();
        let ctx = canvas.get_context_2d();
        
        // Test property getters/setters
        assert_eq!(ctx.global_alpha(), 1.0);
        ctx.set_global_alpha(0.5);
        assert_eq!(ctx.global_alpha(), 0.5);
        
        assert_eq!(ctx.line_width(), 1.0);
        ctx.set_line_width(3.0);
        assert_eq!(ctx.line_width(), 3.0);
        
        // Test drawing operations exist
        ctx.fill_rect(10.0, 10.0, 50.0, 50.0);
        ctx.stroke_rect(70.0, 10.0, 50.0, 50.0);
        ctx.fill_text("Hello", 10.0, 100.0, None);
        ctx.stroke_text("World", 10.0, 120.0, None);
        
        // Test transformation operations
        ctx.save();
        ctx.translate(50.0, 50.0);
        ctx.rotate(std::f32::consts::PI / 4.0);
        ctx.scale(1.5, 1.5);
        ctx.restore();
    }
    
    #[test]
    fn test_path2d_api_compliance() {
        // Test that Path2D API matches original expectations
        let mut path = Path2D::new();
        
        // Test basic path operations
        path.move_to(10.0, 10.0);
        path.line_to(100.0, 10.0);
        path.line_to(100.0, 100.0);
        path.line_to(10.0, 100.0);
        path.close_path();
        
        assert!(!path.is_empty());
        
        // Test utility methods
        let bounds = path.bounds();
        assert_eq!(bounds.left(), 10.0);
        assert_eq!(bounds.top(), 10.0);
        assert_eq!(bounds.right(), 100.0);
        assert_eq!(bounds.bottom(), 100.0);
        
        // Test contains
        assert!(path.contains(50.0, 50.0));
        
        // Test convenience constructors
        let circle = Path2D::circle(50.0, 50.0, 25.0);
        assert!(!circle.is_empty());
        
        let rect = Path2D::rectangle(0.0, 0.0, 100.0, 100.0);
        assert!(!rect.is_empty());
        
        // Test boolean operations
        let union_result = circle.op(&rect, skia_safe::PathOp::Union);
        assert!(union_result.is_ok());
    }
}