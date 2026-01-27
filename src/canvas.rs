//! Canvas implementation for 2D graphics operations.

use std::borrow::Cow;
use std::path::Path;
use skia_safe::SurfaceProps;
use serde_json::json;
use crate::context::page::ExportOptions;
use crate::gpu::RenderingEngine;
use crate::error::{Result, SkiaGraphicsError, validation};

/// Canvas for 2D graphics operations.
///
/// A Canvas represents a drawing surface with configurable dimensions and rendering properties.
/// It can be used to create graphics contexts and export images in various formats.
pub struct Canvas {
    /// Canvas width in pixels
    pub width: f32,
    /// Canvas height in pixels
    pub height: f32,
    /// Text contrast setting for font rendering
    pub text_contrast: f64,
    /// Text gamma setting for font rendering
    pub text_gamma: f64,
    /// Whether GPU was manually disabled by user
    pub gpu_disabled: bool,
    /// Graphics rendering engine (GPU or CPU)
    engine: Option<RenderingEngine>,
    /// Collection of rendering contexts (pages)
    contexts: Vec<crate::context::Context2D>,
}

/// Canvas creation options
#[derive(Debug, Clone)]
pub struct CanvasOptions {
    /// Text contrast for font rendering (0.0 to 1.0)
    pub text_contrast: f64,
    /// Text gamma for font rendering
    pub text_gamma: f64,
    /// Enable GPU acceleration (true by default)
    pub gpu: bool,
}

impl Default for CanvasOptions {
    fn default() -> Self {
        Self {
            text_contrast: 0.0,
            text_gamma: 1.4,
            gpu: true,
        }
    }
}

impl CanvasOptions {
    /// Create a new CanvasOptions with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Set text contrast (builder pattern)
    pub fn with_text_contrast(mut self, contrast: f64) -> Self {
        self.text_contrast = contrast;
        self
    }

    /// Set text gamma (builder pattern)
    pub fn with_text_gamma(mut self, gamma: f64) -> Self {
        self.text_gamma = gamma;
        self
    }

    /// Enable or disable GPU acceleration (builder pattern)
    pub fn with_gpu(mut self, gpu: bool) -> Self {
        self.gpu = gpu;
        self
    }
}

impl Canvas {
    /// Create a new Canvas with default options
    pub fn new(width: f32, height: f32) -> Result<Self> {
        Self::with_options(width, height, CanvasOptions::default())
    }
    
    /// Create a new Canvas with custom options
    pub fn with_options(width: f32, height: f32, options: CanvasOptions) -> Result<Self> {
        // Validate dimensions
        validation::validate_dimensions(width, height)?;
        
        // Validate text contrast
        let (min_c, max_c) = (SurfaceProps::MIN_CONTRAST_INCLUSIVE as f64, SurfaceProps::MAX_CONTRAST_INCLUSIVE as f64);
        if options.text_contrast < min_c || options.text_contrast > max_c {
            return Err(SkiaGraphicsError::canvas_error(format!(
                "Text contrast must be between {} and {}", min_c, max_c
            )));
        }
        
        // Validate text gamma
        let (min_g, max_g) = (SurfaceProps::MIN_GAMMA_INCLUSIVE as f64, SurfaceProps::MAX_GAMMA_EXCLUSIVE as f64);
        let mut text_gamma = options.text_gamma;
        if text_gamma == max_g {
            text_gamma -= f32::EPSILON as f64; // nudge down values right at the max
        }
        if text_gamma < min_g || text_gamma >= max_g {
            return Err(SkiaGraphicsError::canvas_error(format!(
                "Text gamma must be between {} and {}", min_g, max_g
            )));
        }
        
        Ok(Canvas {
            width,
            height,
            text_contrast: options.text_contrast,
            text_gamma,
            gpu_disabled: !options.gpu,
            engine: None,
            contexts: Vec::new(),
        })
    }
    
    /// Get canvas width
    pub fn width(&self) -> f32 {
        self.width
    }
    
    /// Get canvas height  
    pub fn height(&self) -> f32 {
        self.height
    }
    
    /// Set canvas width
    pub fn set_width(&mut self, width: f32) -> Result<()> {
        validation::validate_dimension(width, "width")?;
        self.width = width;
        // Reset the context when width is changed, matching Canvas API behavior
        if !self.contexts.is_empty() {
            self.contexts[0].reset_size((width, self.height));
        }
        Ok(())
    }
    
    /// Set canvas height
    pub fn set_height(&mut self, height: f32) -> Result<()> {
        validation::validate_dimension(height, "height")?;
        self.height = height;
        // Reset the context when height is changed, matching Canvas API behavior
        if !self.contexts.is_empty() {
            self.contexts[0].reset_size((self.width, height));
        }
        Ok(())
    }
    
    /// Set canvas dimensions
    pub fn set_size(&mut self, width: f32, height: f32) -> Result<()> {
        self.set_width(width)?;
        self.set_height(height)?;
        Ok(())
    }
    
    /// Get the current rendering engine
    pub fn engine(&mut self) -> RenderingEngine {
        *self.engine.get_or_insert_with(RenderingEngine::default)
    }
    
    /// Set the rendering engine
    pub fn set_engine(&mut self, engine: RenderingEngine) -> Result<()> {
        if !engine.selectable() {
            return Err(SkiaGraphicsError::gpu_error(format!(
                "Rendering engine {:?} is not supported on this platform", engine
            )));
        }
        // Track whether user manually disabled GPU (selected CPU)
        self.gpu_disabled = matches!(engine, RenderingEngine::CPU);
        self.engine = Some(engine);
        Ok(())
    }
    
    /// Get detailed engine status information
    pub fn engine_status(&mut self) -> serde_json::Value {
        let mut details = self.engine().status(self.gpu_disabled);
        details["textContrast"] = json!(self.text_contrast);
        details["textGamma"] = json!(self.text_gamma);
        details
    }
    
    /// Get export options for this canvas
    pub fn export_options(&self) -> ExportOptions {
        ExportOptions {
            text_contrast: self.text_contrast as f32,
            text_gamma: self.text_gamma as f32,
            ..Default::default()
        }
    }
    
    /// Export canvas to buffer asynchronously
    #[cfg(feature = "async")]
    pub async fn to_buffer(&mut self, pages: Vec<crate::context::Context2D>, options: ExportOptions) -> Result<Vec<u8>> {
        use crate::context::page::PageSequence;

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        // Note: Context2D -> Page conversion must be sequential because Context2D
        // contains RefCell<PageRecorder> with a Skia Surface (GPU memory not thread-safe).
        // Parallel processing is applied downstream in PageSequence::write_sequence.
        let engine = self.engine();
        let page_vec: Vec<crate::context::page::Page> = pages.iter()
            .map(|ctx| ctx.get_page_for_export(&options, &engine))
            .collect();
        let mut pages = PageSequence::from(page_vec, engine);
        pages.materialize(&engine, &options);

        let result = if options.format == "pdf" && pages.len() > 1 {
            pages.as_pdf(options)
        } else {
            pages.first().encoded_as(options, pages.engine)
        };

        result.map_err(|e| SkiaGraphicsError::export_error(e.to_string()))
    }
    
    /// Export canvas to buffer synchronously
    pub fn to_buffer_sync(&mut self, pages: Vec<crate::context::Context2D>, options: ExportOptions) -> Result<Vec<u8>> {
        use crate::context::page::PageSequence;

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        // Get engine once to avoid repeated mutable borrows in the loop
        let engine = self.engine();

        if pages.is_empty() {
            // If no pages provided, create one from the canvas itself
            let ctx = crate::context::Context2D::new(self.width, self.height);
            let page = ctx.get_page_for_export(&options, &engine);
            let pages = PageSequence::from(vec![page], engine);
            return pages.first().encoded_as(options, pages.engine)
                .map_err(|e| SkiaGraphicsError::export_error(e.to_string()));
        }

        // Note: Context2D -> Page conversion must be sequential because Context2D
        // contains RefCell<PageRecorder> with a Skia Surface (GPU memory not thread-safe).
        // Parallel processing is applied downstream in PageSequence::write_sequence.
        let page_vec: Vec<crate::context::page::Page> = pages.iter()
            .map(|ctx| ctx.get_page_for_export(&options, &engine))
            .collect();
        let pages = PageSequence::from(page_vec, engine);

        let result = if options.format == "pdf" && pages.len() > 1 {
            pages.as_pdf(options)
        } else {
            pages.first().encoded_as(options, pages.engine)
        };

        result.map_err(|e| SkiaGraphicsError::export_error(e.to_string()))
    }
    
    /// Save canvas to file asynchronously
    #[cfg(feature = "async")]
    pub async fn save<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, file_path: P, options: ExportOptions) -> Result<()> {
        use crate::context::page::PageSequence;

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        // Note: Context2D -> Page conversion must be sequential because Context2D
        // contains RefCell<PageRecorder> with a Skia Surface (GPU memory not thread-safe).
        // Parallel processing is applied downstream in PageSequence::write_sequence.
        let engine = self.engine();
        let page_vec: Vec<crate::context::page::Page> = pages.iter()
            .map(|ctx| ctx.get_page_for_export(&options, &engine))
            .collect();
        let mut pages = PageSequence::from(page_vec, engine);
        pages.materialize(&engine, &options);

        let file_path = file_path.as_ref().to_string_lossy();

        let result = if options.format == "pdf" {
            pages.write_pdf(&file_path, options)
        } else {
            pages.write_image(&file_path, options)
        };

        result.map_err(|e| SkiaGraphicsError::export_error(format!("I/O Error: {}", e)))
    }
    
    /// Save canvas to file synchronously
    pub fn save_sync<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, file_path: P, options: ExportOptions) -> Result<()> {
        use crate::context::page::PageSequence;

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        // If no pages provided, use the current context
        let pages_to_export = if pages.is_empty() {
            vec![self.get_context_2d().clone()]
        } else {
            pages
        };

        // Note: Context2D -> Page conversion must be sequential because Context2D
        // contains RefCell<PageRecorder> with a Skia Surface (GPU memory not thread-safe).
        // Parallel processing is applied downstream in PageSequence::write_sequence.
        let engine = self.engine();
        let page_vec: Vec<crate::context::page::Page> = pages_to_export.iter()
            .map(|ctx| ctx.get_page_for_export(&options, &engine))
            .collect();
        let pages = PageSequence::from(page_vec, engine);
        let file_path = file_path.as_ref().to_string_lossy();

        let result = if options.format == "pdf" {
            pages.write_pdf(&file_path, options)
        } else {
            pages.write_image(&file_path, options)
        };

        result.map_err(|e| SkiaGraphicsError::export_error(format!("I/O Error: {}", e)))
    }
    
    /// Save image sequence to files
    pub fn save_sequence<P: AsRef<Path>>(
        &mut self,
        pages: Vec<crate::context::Context2D>,
        name_pattern: P,
        padding: Option<f32>,
        options: ExportOptions
    ) -> Result<()> {
        use crate::context::page::PageSequence;

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        // Note: Context2D -> Page conversion must be sequential because Context2D
        // contains RefCell<PageRecorder> with a Skia Surface (GPU memory not thread-safe).
        // Parallel processing is applied downstream in PageSequence::write_sequence
        // which uses rayon's par_iter() on the thread-safe Page objects.
        let engine = self.engine();
        let page_vec: Vec<crate::context::page::Page> = pages.iter()
            .map(|ctx| ctx.get_page_for_export(&options, &engine))
            .collect();
        let pages = PageSequence::from(page_vec, engine);
        let name_pattern = name_pattern.as_ref().to_string_lossy();
        let padding = padding.unwrap_or(-1.0);

        pages.write_sequence(&name_pattern, padding, options)
            .map_err(|e| SkiaGraphicsError::export_error(format!("I/O Error: {}", e)))
    }
    
    /// Create a 2D rendering context for this canvas
    /// 
    /// If no context exists, creates a new one. Otherwise returns the first (current) context.
    pub fn get_context_2d(&mut self) -> &mut crate::context::Context2D {
        if self.contexts.is_empty() {
            self.new_page(None, None);
        }
        self.contexts.first_mut().unwrap()
    }
    
    /// Create a new page/context with optional dimensions
    /// 
    /// Creates a new rendering context and adds it to the beginning of the contexts list.
    /// If width/height are provided, updates the canvas dimensions.
    pub fn new_page(&mut self, width: Option<f32>, height: Option<f32>) -> &mut crate::context::Context2D {
        // Update dimensions if provided
        if let Some(w) = width {
            self.width = w;
        }
        if let Some(h) = height {
            self.height = h;
        }
        
        // Create new context and add to beginning
        let ctx = crate::context::Context2D::new(self.width, self.height);
        self.contexts.insert(0, ctx);
        self.contexts.first_mut().unwrap()
    }
    
    /// Get all pages/contexts in reverse order (oldest first)
    pub fn pages(&self) -> Vec<&crate::context::Context2D> {
        self.contexts.iter().rev().collect()
    }
    
    /// Get all pages/contexts mutably in reverse order (oldest first)
    pub fn pages_mut(&mut self) -> Vec<&mut crate::context::Context2D> {
        self.contexts.iter_mut().rev().collect()
    }
    
    /// Check if GPU rendering is enabled
    ///
    /// Returns true only if GPU was not manually disabled AND engine is GPU
    pub fn gpu(&mut self) -> bool {
        !self.gpu_disabled && matches!(self.engine(), RenderingEngine::GPU)
    }

    /// Set GPU rendering mode
    ///
    /// When disabled, sets gpu_disabled flag to track manual user preference.
    /// The gpu_disabled flag is updated by set_engine() only if the engine change succeeds.
    pub fn set_gpu(&mut self, enabled: bool) -> Result<()> {
        let engine = if enabled {
            RenderingEngine::GPU
        } else {
            RenderingEngine::CPU
        };
        self.set_engine(engine)
    }
    
    // Convenience methods for common export operations
    
    /// Export canvas as PNG buffer
    pub fn to_png(&mut self, pages: Vec<crate::context::Context2D>) -> Result<Vec<u8>> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("png");
        self.to_buffer_sync(pages, options)
    }

    /// Export canvas as JPEG buffer
    pub fn to_jpeg(&mut self, pages: Vec<crate::context::Context2D>) -> Result<Vec<u8>> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("jpeg");
        self.to_buffer_sync(pages, options)
    }

    /// Export canvas as WebP buffer
    pub fn to_webp(&mut self, pages: Vec<crate::context::Context2D>) -> Result<Vec<u8>> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("webp");
        self.to_buffer_sync(pages, options)
    }

    /// Export canvas as PDF buffer
    pub fn to_pdf(&mut self, pages: Vec<crate::context::Context2D>) -> Result<Vec<u8>> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("pdf");
        self.to_buffer_sync(pages, options)
    }

    /// Export canvas as SVG buffer
    pub fn to_svg(&mut self, pages: Vec<crate::context::Context2D>) -> Result<Vec<u8>> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("svg");
        self.to_buffer_sync(pages, options)
    }
    
    /// Save canvas as PNG file
    pub fn save_as_png<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, path: P) -> Result<()> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("png");
        self.save_sync(pages, path, options)
    }

    /// Save canvas as JPEG file
    pub fn save_as_jpeg<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, path: P) -> Result<()> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("jpeg");
        self.save_sync(pages, path, options)
    }

    /// Save canvas as WebP file
    pub fn save_as_webp<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, path: P) -> Result<()> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("webp");
        self.save_sync(pages, path, options)
    }

    /// Save canvas as PDF file
    pub fn save_as_pdf<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, path: P) -> Result<()> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("pdf");
        self.save_sync(pages, path, options)
    }

    /// Save canvas as SVG file
    pub fn save_as_svg<P: AsRef<Path>>(&mut self, pages: Vec<crate::context::Context2D>, path: P) -> Result<()> {
        let mut options = self.export_options();
        options.format = Cow::Borrowed("svg");
        self.save_sync(pages, path, options)
    }
    
    /// Convert canvas to data URL asynchronously
    #[cfg(feature = "async")]
    pub async fn to_data_url(&mut self, format: &str, options: ExportOptions) -> Result<String> {
        use base64::{Engine as _, engine::general_purpose::STANDARD};

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        let pages = if self.contexts.is_empty() {
            vec![crate::context::Context2D::new(self.width, self.height)]
        } else {
            self.contexts.clone()
        };

        let mut opts = options;
        opts.format = Cow::Owned(format.to_owned());

        let buffer = self.to_buffer(pages, opts).await?;
        let mime = match format {
            "png" => "image/png",
            "jpeg" | "jpg" => "image/jpeg",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => "application/octet-stream",
        };

        Ok(format!("data:{};base64,{}", mime, STANDARD.encode(&buffer)))
    }

    /// Convert canvas to data URL synchronously
    pub fn to_data_url_sync(&mut self, format: &str, options: ExportOptions) -> Result<String> {
        use base64::{Engine as _, engine::general_purpose::STANDARD};

        // Validate dimensions before export - zero dimensions are not allowed for export
        validation::validate_dimensions_for_export(self.width, self.height)?;

        let pages = if self.contexts.is_empty() {
            vec![crate::context::Context2D::new(self.width, self.height)]
        } else {
            self.contexts.clone()
        };

        let mut opts = options;
        opts.format = Cow::Owned(format.to_owned());

        let buffer = self.to_buffer_sync(pages, opts)?;
        let mime = match format {
            "png" => "image/png",
            "jpeg" | "jpg" => "image/jpeg",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => "application/octet-stream",
        };

        Ok(format!("data:{};base64,{}", mime, STANDARD.encode(&buffer)))
    }
    
    /// Clear the entire canvas by resetting its content
    ///
    /// Clears all pages/contexts by painting the full canvas area with transparent pixels.
    /// This matches the HTML5 Canvas API behavior where clearRect clears to transparent black.
    pub fn clear(&mut self) {
        // Clear all contexts/pages using clear_rect with full canvas dimensions
        for ctx in &mut self.contexts {
            ctx.clear_rect(0.0, 0.0, self.width, self.height);
        }
    }
    
    /// Get canvas size as a tuple (width, height)
    pub fn size(&self) -> (f32, f32) {
        (self.width, self.height)
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            width: 300.0,
            height: 150.0,
            text_contrast: 0.0,
            text_gamma: 1.4,
            gpu_disabled: false,
            engine: None,
            contexts: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(800.0, 600.0).unwrap();
        assert_eq!(canvas.width(), 800.0);
        assert_eq!(canvas.height(), 600.0);
    }

    #[test]
    fn test_canvas_validation() {
        // Negative dimensions should be rejected
        assert!(Canvas::new(-100.0, 200.0).is_err());
        assert!(Canvas::new(100.0, -200.0).is_err());
        // Zero dimensions are ALLOWED (matching HTML Canvas spec)
        // but export operations will fail
        assert!(Canvas::new(0.0, 200.0).is_ok());
        assert!(Canvas::new(100.0, 0.0).is_ok());
        assert!(Canvas::new(0.0, 0.0).is_ok());
    }

    #[test]
    fn test_canvas_options() {
        let options = CanvasOptions {
            text_contrast: 0.5,
            text_gamma: 2.0,
            gpu: true,
        };
        let canvas = Canvas::with_options(400.0, 300.0, options).unwrap();
        assert_eq!(canvas.text_contrast, 0.5);
        assert_eq!(canvas.text_gamma, 2.0);
    }

    #[test]
    fn test_size_setters() {
        let mut canvas = Canvas::default();
        canvas.set_width(500.0).unwrap();
        canvas.set_height(400.0).unwrap();
        assert_eq!(canvas.width(), 500.0);
        assert_eq!(canvas.height(), 400.0);

        // Negative dimensions should be rejected
        assert!(canvas.set_width(-100.0).is_err());
        assert!(canvas.set_height(-100.0).is_err());
        // Zero dimensions are ALLOWED (matching HTML Canvas spec)
        assert!(canvas.set_width(0.0).is_ok());
        assert!(canvas.set_height(0.0).is_ok());
    }

    #[test]
    fn test_zero_dimension_export_fails() {
        let mut canvas = Canvas::new(0.0, 100.0).unwrap();
        let result = canvas.to_png(vec![]);
        assert!(result.is_err());
        let error = result.unwrap_err().to_string();
        assert!(error.contains("non-zero"), "Error should mention non-zero: {}", error);
    }
}