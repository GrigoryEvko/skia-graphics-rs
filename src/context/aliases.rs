//! CamelCase aliases for Canvas API compatibility
//!
//! This module provides JavaScript-style camelCase method names to match
//! the HTML5 Canvas API specification.

use super::Context2D;

/// Generate camelCase alias methods for Context2D
/// 
/// This macro creates inline forwarding methods with JavaScript-style names
/// that call the corresponding snake_case Rust methods.
macro_rules! canvas_aliases {
    (
        $(
            $(#[$attr:meta])*
            $camel:ident => $snake:ident ( $($arg:ident : $ty:ty),* ) $(-> $ret:ty)?
        );* $(;)?
    ) => {
        impl Context2D {
            $(
                $(#[$attr])*
                #[inline]
                pub fn $camel(&mut self, $($arg: $ty),*) $(-> $ret)? {
                    self.$snake($($arg),*)
                }
            )*
        }
    };
}

// Generate all the camelCase aliases
canvas_aliases! {
    // State management
    /// Save the current graphics state (camelCase alias)
    save => push() -> &mut Self;
    /// Restore the previous graphics state (camelCase alias) 
    restore => pop() -> &mut Self;
    
    // Transformation methods
    /// Get the current transformation matrix (camelCase alias)
    getTransform => get_transform() -> crate::dom_matrix::DOMMatrix;
    /// Reset the transformation matrix (camelCase alias)
    resetTransform => reset_transform() -> &mut Self;
    /// Set the transformation matrix (camelCase alias)
    setTransform => set_transform(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32) -> &mut Self;
    
    // Drawing rectangles
    /// Fill a rectangle (camelCase alias)
    fillRect => fill_rect(x: f32, y: f32, width: f32, height: f32) -> &mut Self;
    /// Stroke a rectangle (camelCase alias)
    strokeRect => stroke_rect(x: f32, y: f32, width: f32, height: f32) -> &mut Self;
    /// Clear a rectangle (camelCase alias)
    clearRect => clear_rect(x: f32, y: f32, width: f32, height: f32) -> &mut Self;
    
    // Drawing text
    /// Fill text (camelCase alias)
    fillText => fill_text(text: &str, x: f32, y: f32) -> &mut Self;
    /// Stroke text (camelCase alias)
    strokeText => stroke_text(text: &str, x: f32, y: f32) -> &mut Self;
    
    // Path methods
    /// Begin a new path (camelCase alias)
    beginPath => begin_path() -> &mut Self;
    /// Close the current path (camelCase alias)
    closePath => close_path() -> &mut Self;
    /// Move to a point (camelCase alias)
    moveTo => move_to(x: f32, y: f32) -> &mut Self;
    /// Draw a line to a point (camelCase alias)
    lineTo => line_to(x: f32, y: f32) -> &mut Self;
    /// Draw a quadratic Bezier curve (camelCase alias)
    quadraticCurveTo => quadratic_curve_to(cpx: f32, cpy: f32, x: f32, y: f32) -> &mut Self;
    /// Draw a cubic Bezier curve (camelCase alias)
    bezierCurveTo => bezier_curve_to(cp1x: f32, cp1y: f32, cp2x: f32, cp2y: f32, x: f32, y: f32) -> &mut Self;
    /// Draw an arc with tangent points (camelCase alias)
    arcTo => arc_to(x1: f32, y1: f32, x2: f32, y2: f32, radius: f32) -> &mut Self;
    
    // Path testing
    /// Check if a point is in the current path (camelCase alias)
    isPointInPath => is_point_in_path(x: f32, y: f32) -> bool;
    /// Check if a point is in the stroke of the current path (camelCase alias)
    isPointInStroke => is_point_in_stroke(x: f32, y: f32) -> bool;
    
    // Image data
    /// Get image data from a rectangle (camelCase alias)
    getImageData => get_image_data(x: f32, y: f32, width: f32, height: f32) -> crate::image::ImageData;
    /// Put image data at a position (camelCase alias)
    putImageData => put_image_data(image_data: &crate::image::ImageData, x: f32, y: f32);
    /// Create new image data (camelCase alias)
    createImageData => create_image_data(width: f32, height: f32) -> crate::image::ImageData;
    
    // Gradients and patterns
    /// Create a linear gradient (camelCase alias)
    createLinearGradient => create_linear_gradient(x0: f32, y0: f32, x1: f32, y1: f32) -> crate::gradient::CanvasGradient;
    /// Create a radial gradient (camelCase alias)
    createRadialGradient => create_radial_gradient(x0: f32, y0: f32, r0: f32, x1: f32, y1: f32, r1: f32) -> crate::gradient::CanvasGradient;
    /// Create a conic gradient (camelCase alias)
    createConicGradient => create_conic_gradient(start_angle: f32, cx: f32, cy: f32) -> crate::gradient::CanvasGradient;
    /// Create a pattern from an image (camelCase alias)
    createPattern => create_pattern(source: &crate::image::Image, repetition: &str) -> crate::pattern::CanvasPattern;
    
    // Drawing images
    /// Draw an image (camelCase alias)
    drawImage => draw_image(img: &crate::image::Image, dx: f32, dy: f32);
}

// Additional method aliases that don't fit the macro pattern
impl Context2D {
    /// Measure text (camelCase alias)
    #[inline]
    pub fn measureText(&mut self, text: &str) -> serde_json::Value {
        self.measure_text(text, None)
    }
}

// Property getter/setter aliases
impl Context2D {
    // Style properties
    
    /// Get the fill style (camelCase alias)
    #[inline]
    pub fn fillStyle(&self) -> &crate::context::Dye {
        self.fill_style()
    }
    
    /// Set the fill style (camelCase alias)
    #[inline]
    pub fn setFillStyle(&mut self, style: crate::context::Dye) -> &mut Self {
        self.set_fill_style(style)
    }
    
    /// Get the stroke style (camelCase alias)
    #[inline]
    pub fn strokeStyle(&self) -> &crate::context::Dye {
        self.stroke_style()
    }
    
    /// Set the stroke style (camelCase alias)
    #[inline]
    pub fn setStrokeStyle(&mut self, style: crate::context::Dye) -> &mut Self {
        self.set_stroke_style(style)
    }
    
    // Compositing properties
    
    /// Get the global alpha (camelCase alias)
    #[inline]
    pub fn globalAlpha(&self) -> f32 {
        self.global_alpha()
    }
    
    /// Set the global alpha (camelCase alias)
    #[inline]
    pub fn setGlobalAlpha(&mut self, alpha: f32) -> &mut Self {
        self.set_global_alpha(alpha)
    }
    
    /// Get the global composite operation (camelCase alias)
    #[inline]
    pub fn globalCompositeOperation(&self) -> skia_safe::BlendMode {
        self.global_composite_operation()
    }
    
    /// Set the global composite operation (camelCase alias)
    #[inline]
    pub fn setGlobalCompositeOperation(&mut self, mode: skia_safe::BlendMode) -> &mut Self {
        self.set_global_composite_operation(mode)
    }
    
    // Line style properties
    
    /// Get the line width (camelCase alias)
    #[inline]
    pub fn lineWidth(&self) -> f32 {
        self.line_width()
    }
    
    /// Set the line width (camelCase alias)
    #[inline]
    pub fn setLineWidth(&mut self, width: f32) -> &mut Self {
        self.set_line_width(width)
    }
    
    /// Get the line cap style (camelCase alias)
    #[inline]
    pub fn lineCap(&self) -> skia_safe::paint::Cap {
        self.line_cap()
    }
    
    /// Set the line cap style (camelCase alias)
    #[inline]
    pub fn setLineCap(&mut self, cap: skia_safe::paint::Cap) -> &mut Self {
        self.set_line_cap(cap)
    }
    
    /// Get the line join style (camelCase alias)
    #[inline]
    pub fn lineJoin(&self) -> skia_safe::paint::Join {
        self.line_join()
    }
    
    /// Set the line join style (camelCase alias)
    #[inline]
    pub fn setLineJoin(&mut self, join: skia_safe::paint::Join) -> &mut Self {
        self.set_line_join(join)
    }
    
    /// Get the miter limit (camelCase alias)
    #[inline]
    pub fn miterLimit(&self) -> f32 {
        self.miter_limit()
    }
    
    /// Set the miter limit (camelCase alias)
    #[inline]
    pub fn setMiterLimit(&mut self, limit: f32) -> &mut Self {
        self.set_miter_limit(limit)
    }
    
    /// Get the line dash pattern (camelCase alias)
    #[inline]
    pub fn getLineDash(&self) -> Vec<f32> {
        self.get_line_dash()
    }
    
    /// Set the line dash pattern (camelCase alias)
    #[inline]
    pub fn setLineDash(&mut self, segments: Vec<f32>) -> &mut Self {
        self.set_line_dash(segments)
    }
    
    /// Get the line dash offset (camelCase alias)
    #[inline]
    pub fn lineDashOffset(&self) -> f32 {
        self.line_dash_offset()
    }
    
    /// Set the line dash offset (camelCase alias)
    #[inline]
    pub fn setLineDashOffset(&mut self, offset: f32) -> &mut Self {
        self.set_line_dash_offset(offset)
    }
    
    // Shadow properties
    
    /// Get the shadow blur amount (camelCase alias)
    #[inline]
    pub fn shadowBlur(&self) -> f32 {
        self.shadow_blur()
    }
    
    /// Set the shadow blur amount (camelCase alias)
    #[inline]
    pub fn setShadowBlur(&mut self, blur: f32) -> &mut Self {
        self.set_shadow_blur(blur)
    }
    
    /// Get the shadow color (camelCase alias)
    #[inline]
    pub fn shadowColor(&self) -> skia_safe::Color {
        self.shadow_color()
    }
    
    /// Set the shadow color (camelCase alias)
    #[inline]
    pub fn setShadowColor(&mut self, color: skia_safe::Color) -> &mut Self {
        self.set_shadow_color(color)
    }
    
    /// Get the shadow X offset (camelCase alias)
    #[inline]
    pub fn shadowOffsetX(&self) -> f32 {
        self.shadow_offset_x()
    }
    
    /// Set the shadow X offset (camelCase alias)
    #[inline]
    pub fn setShadowOffsetX(&mut self, offset: f32) -> &mut Self {
        self.set_shadow_offset_x(offset)
    }
    
    /// Get the shadow Y offset (camelCase alias)
    #[inline]
    pub fn shadowOffsetY(&self) -> f32 {
        self.shadow_offset_y()
    }
    
    /// Set the shadow Y offset (camelCase alias)
    #[inline]
    pub fn setShadowOffsetY(&mut self, offset: f32) -> &mut Self {
        self.set_shadow_offset_y(offset)
    }
    
    // Text properties
    
    /// Get the text align (camelCase alias)
    #[inline]
    pub fn textAlign(&self) -> &str {
        self.text_align()
    }
    
    /// Set the text align (camelCase alias)
    #[inline]
    pub fn setTextAlign(&mut self, align: &str) -> &mut Self {
        self.set_text_align(align)
    }
    
    /// Get the text baseline (camelCase alias)
    #[inline]
    pub fn textBaseline(&self) -> crate::typography::Baseline {
        self.text_baseline()
    }
    
    /// Set the text baseline (camelCase alias)
    #[inline]
    pub fn setTextBaseline(&mut self, baseline: crate::typography::Baseline) -> &mut Self {
        self.set_text_baseline(baseline)
    }
    
    // Image smoothing
    
    /// Get image smoothing enabled state (camelCase alias)
    #[inline]
    pub fn imageSmoothingEnabled(&self) -> bool {
        self.image_smoothing_enabled()
    }
    
    /// Set image smoothing enabled state (camelCase alias)
    #[inline]
    pub fn setImageSmoothingEnabled(&mut self, enabled: bool) -> &mut Self {
        self.set_image_smoothing_enabled(enabled)
    }
    
    /// Get image smoothing quality (camelCase alias)
    #[inline]
    pub fn imageSmoothingQuality(&self) -> crate::filter::FilterQuality {
        self.image_smoothing_quality()
    }
    
    /// Set image smoothing quality (camelCase alias)
    #[inline]
    pub fn setImageSmoothingQuality(&mut self, quality: crate::filter::FilterQuality) -> &mut Self {
        self.set_image_smoothing_quality(quality)
    }
}