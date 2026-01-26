//! Canvas tests ported from the original skia-canvas library
//! 
//! These tests verify core Canvas functionality including creation, sizing,
//! export operations, and basic drawing operations.

#[path = "test_utils.rs"]
mod test_utils;
use skia_graphics_rs::Canvas;
use skia_graphics_rs::canvas::CanvasOptions;

#[test]
fn test_canvas_creation() {
    // Test basic canvas creation
    let canvas = Canvas::new(800.0, 600.0).unwrap();
    assert_eq!(canvas.width(), 800.0);
    assert_eq!(canvas.height(), 600.0);
}

#[test]
fn test_canvas_default() {
    // Test default canvas creation
    let canvas = Canvas::default();
    assert_eq!(canvas.width(), 300.0);
    assert_eq!(canvas.height(), 150.0);
}

#[test]
fn test_canvas_with_options() {
    // Test canvas creation with custom options
    let options = CanvasOptions::new()
        .with_text_contrast(0.5)
        .with_text_gamma(2.0);
        
    let canvas = Canvas::with_options(400.0, 300.0, options).unwrap();
    assert_eq!(canvas.width(), 400.0);
    assert_eq!(canvas.height(), 300.0);
    assert_eq!(canvas.text_contrast, 0.5);
    assert_eq!(canvas.text_gamma, 2.0);
}

#[test]
fn test_canvas_size_methods() {
    let mut canvas = Canvas::default();
    
    // Test size getter
    let (width, height) = canvas.size();
    assert_eq!(width, 300.0);
    assert_eq!(height, 150.0);
    
    // Test individual setters
    canvas.set_width(500.0).unwrap();
    canvas.set_height(400.0).unwrap();
    assert_eq!(canvas.width(), 500.0);
    assert_eq!(canvas.height(), 400.0);
    
    // Test combined setter
    canvas.set_size(800.0, 600.0).unwrap();
    assert_eq!(canvas.width(), 800.0);
    assert_eq!(canvas.height(), 600.0);
}

#[test]
fn test_canvas_validation() {
    // Test invalid dimensions - negative and non-finite should be rejected
    assert!(Canvas::new(-100.0, 200.0).is_err());
    assert!(Canvas::new(100.0, -200.0).is_err());
    assert!(Canvas::new(f32::NAN, 200.0).is_err());
    assert!(Canvas::new(100.0, f32::INFINITY).is_err());

    // Zero dimensions are ALLOWED at creation time (matches HTML Canvas spec)
    // Export operations will fail with "must be non-zero" error
    assert!(Canvas::new(0.0, 200.0).is_ok());
    assert!(Canvas::new(100.0, 0.0).is_ok());
    assert!(Canvas::new(0.0, 0.0).is_ok());
}

#[test]
fn test_canvas_size_validation() {
    let mut canvas = Canvas::default();

    // Test invalid width/height setting - negative and non-finite should be rejected
    assert!(canvas.set_width(-100.0).is_err());
    assert!(canvas.set_height(-100.0).is_err());
    assert!(canvas.set_width(f32::NAN).is_err());
    assert!(canvas.set_height(f32::INFINITY).is_err());

    // Zero dimensions are ALLOWED at setting time (matches HTML Canvas spec)
    // Export operations will fail with "must be non-zero" error
    assert!(canvas.set_width(0.0).is_ok());
    assert!(canvas.set_height(0.0).is_ok());
}

#[test]
fn test_zero_dimension_export_rejected() {
    // Zero dimensions are allowed but export should fail
    let mut canvas = Canvas::new(0.0, 100.0).unwrap();
    let result = canvas.to_png(vec![]);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("non-zero"), "Error should mention non-zero: {}", error_msg);
}

#[test]
fn test_canvas_context_creation() {
    let mut canvas = Canvas::new(400.0, 300.0).unwrap();
    let _ctx = canvas.get_context_2d();
    
    // Basic context validation - in a real implementation,
    // we'd test that the context has the correct bounds
    // For now, just ensure it can be created
}

#[test]
fn test_canvas_export_options() {
    let canvas = Canvas::new(400.0, 300.0).unwrap();
    let options = canvas.export_options();
    
    // Verify export options match canvas settings
    assert_eq!(options.text_contrast, canvas.text_contrast as f32);
    assert_eq!(options.text_gamma, canvas.text_gamma as f32);
}

#[test]
fn test_canvas_clear() {
    let mut canvas = Canvas::new(400.0, 300.0).unwrap();
    
    // Clear should not panic
    canvas.clear();
}

#[cfg(test)]
mod canvas_builder_tests {
    use super::*;
    
    #[test]
    fn test_canvas_options_builder() {
        let options = CanvasOptions::new()
            .with_text_contrast(0.8)
            .with_text_gamma(1.8);
            
        assert_eq!(options.text_contrast, 0.8);
        assert_eq!(options.text_gamma, 1.8);
    }
    
    #[test]
    fn test_canvas_options_chaining() {
        let canvas = Canvas::with_options(
            800.0, 
            600.0, 
            CanvasOptions::new()
                .with_text_contrast(0.6)
                .with_text_gamma(1.6)
        ).unwrap();
        
        assert_eq!(canvas.width(), 800.0);
        assert_eq!(canvas.height(), 600.0);
        assert_eq!(canvas.text_contrast, 0.6);
        assert_eq!(canvas.text_gamma, 1.6);
    }
}

#[cfg(test)]
mod canvas_convenience_tests {
    use super::*;
    
    // Note: These tests would need mock contexts or actual image data to fully test
    // For now, they test that the methods exist and accept the right parameters
    
    #[test]
    fn test_convenience_export_methods_exist() {
        let mut canvas = Canvas::new(100.0, 100.0).unwrap();
        // Create an empty context for testing
        let empty_pages = vec![];
        
        // These would return errors without proper implementation,
        // but they verify the API exists
        let _result = canvas.to_png(empty_pages.clone());
        let _result = canvas.to_jpeg(empty_pages.clone());
        let _result = canvas.to_webp(empty_pages.clone());
        let _result = canvas.to_pdf(empty_pages.clone());
        let _result = canvas.to_svg(empty_pages.clone());
    }
    
    #[test]
    fn test_convenience_save_methods_exist() {
        let mut canvas = Canvas::new(100.0, 100.0).unwrap();
        // Create an empty context for testing
        let empty_pages = vec![];
        
        // These would return errors without proper implementation,
        // but they verify the API exists
        let _result = canvas.save_as_png(empty_pages.clone(), "/tmp/test.png");
        let _result = canvas.save_as_jpeg(empty_pages.clone(), "/tmp/test.jpg");
        let _result = canvas.save_as_webp(empty_pages.clone(), "/tmp/test.webp");
        let _result = canvas.save_as_pdf(empty_pages.clone(), "/tmp/test.pdf");
        let _result = canvas.save_as_svg(empty_pages.clone(), "/tmp/test.svg");
    }
}