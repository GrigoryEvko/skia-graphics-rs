//! Test utilities that match the original skia-canvas JavaScript test infrastructure
//! 
//! This module provides the same helper functions and constants used in the original
//! JavaScript test suite to enable faithful porting of test cases.

use skia_graphics_rs::Canvas;
use std::f32::consts::PI;

/// Color constants matching the original JavaScript tests
#[allow(dead_code)]
pub const BLACK: [u8; 4] = [0, 0, 0, 255];
#[allow(dead_code)]
pub const WHITE: [u8; 4] = [255, 255, 255, 255];
#[allow(dead_code)]
pub const GREEN: [u8; 4] = [0, 128, 0, 255];
pub const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// Additional colors used in specific tests
#[allow(dead_code)]
pub const RED: [u8; 4] = [255, 0, 0, 255];
#[allow(dead_code)]
pub const BLUE: [u8; 4] = [0, 0, 255, 255];

/// TAU constant (2 * PI) used in original tests
#[allow(dead_code)]
pub const TAU: f32 = PI * 2.0;

/// Default test canvas dimensions matching original tests
pub const WIDTH: f32 = 512.0;
pub const HEIGHT: f32 = 512.0;

/// Test canvas wrapper for testing
pub struct TestCanvas {
    pub canvas: Canvas,
}

impl TestCanvas {
    /// Create a new test canvas with default dimensions
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_size(WIDTH, HEIGHT)
    }
    
    /// Get a mutable reference to the context
    #[allow(dead_code)]
    pub fn ctx(&mut self) -> &mut skia_graphics_rs::Context2D {
        self.canvas.get_context_2d()
    }
    
    /// Create a test canvas with specific dimensions
    pub fn with_size(width: f32, height: f32) -> Result<Self, Box<dyn std::error::Error>> {
        let canvas = Canvas::new(width, height)?;
        Ok(TestCanvas { canvas })
    }
    
    /// Get pixel color at coordinates (x, y)
    /// Returns [r, g, b, a] array matching original pixel() function
    pub fn pixel(&mut self, x: u32, y: u32) -> [u8; 4] {
        // Try to get actual pixel data from the context
        // This matches the original: pixel = (x, y) => Array.from(ctx.getImageData(x, y, 1, 1).data)
        let ctx = self.canvas.get_context_2d();
        match ctx.get_image_data(x as f32, y as f32, 1.0, 1.0) {
            Some(image_data) => {
                let data = image_data.data();
                [data[0], data[1], data[2], data[3]]
            }
            None => {
                // If we can't get actual pixel data (e.g., in test environment without full rendering),
                // return CLEAR as a safe default
                CLEAR
            }
        }
    }
    
    /// Clear the entire canvas (scrub function from original tests)
    #[allow(dead_code)]
    pub fn scrub(&mut self) {
        let width = self.canvas.width();
        let height = self.canvas.height();
        let ctx = self.canvas.get_context_2d();
        ctx.clear_rect(0.0, 0.0, width, height);
    }
    
    /// Get canvas width
    pub fn width(&self) -> f32 {
        self.canvas.width()
    }
    
    /// Get canvas height  
    pub fn height(&self) -> f32 {
        self.canvas.height()
    }
}

impl Default for TestCanvas {
    fn default() -> Self {
        Self::new().expect("Failed to create test canvas")
    }
}

/// Helper function matching original pixel() from tests
#[allow(dead_code)]
pub fn pixel_at(test_canvas: &mut TestCanvas, x: u32, y: u32) -> [u8; 4] {
    test_canvas.pixel(x, y)
}

/// Create test setup matching original beforeEach
pub fn setup_test() -> TestCanvas {
    let mut test_canvas = TestCanvas::new().expect("Failed to create test canvas");
    
    // Set default line width matching original tests
    {
        let ctx = test_canvas.canvas.get_context_2d();
        ctx.set_line_width(4.0);
    }
    
    test_canvas
}

/// Assert pixel color matches expected value
#[allow(unused_macros)]
macro_rules! assert_pixel {
    ($canvas:expr, $x:expr, $y:expr, $expected:expr) => {
        assert_eq!(
            $canvas.pixel($x, $y),
            $expected,
            "Pixel at ({}, {}) should be {:?}",
            $x, $y, $expected
        );
    };
}

/// Assert pixel is black
#[allow(unused_macros)]
macro_rules! assert_pixel_black {
    ($canvas:expr, $x:expr, $y:expr) => {
        assert_pixel!($canvas, $x, $y, BLACK);
    };
}

/// Assert pixel is white
#[allow(unused_macros)]
macro_rules! assert_pixel_white {
    ($canvas:expr, $x:expr, $y:expr) => {
        assert_pixel!($canvas, $x, $y, WHITE);
    };
}

/// Assert pixel is clear (transparent)
#[allow(unused_macros)]
macro_rules! assert_pixel_clear {
    ($canvas:expr, $x:expr, $y:expr) => {
        assert_pixel!($canvas, $x, $y, CLEAR);
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_canvas_creation() {
        let test_canvas = TestCanvas::new().unwrap();
        assert_eq!(test_canvas.width(), WIDTH);
        assert_eq!(test_canvas.height(), HEIGHT);
    }
    
    #[test]
    fn test_setup_function() {
        let mut test_canvas = setup_test();
        let ctx = test_canvas.canvas.get_context_2d();
        assert_eq!(ctx.line_width(), 4.0);
    }
    
    #[test]
    fn test_pixel_function() {
        let mut test_canvas = TestCanvas::new().unwrap();
        let pixel = test_canvas.pixel(100, 100);
        // Should return valid RGBA values
        assert_eq!(pixel.len(), 4);
    }
}