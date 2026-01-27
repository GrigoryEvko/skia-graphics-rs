#![feature(portable_simd)]

//! # Skia Graphics RS
//!
//! A high-performance 2D graphics library built on Google's Skia graphics engine.
//! 
//! This library provides a complete HTML5 Canvas-compatible API with advanced features including:
//! - GPU-accelerated rendering (Metal on macOS, Vulkan on Linux/Windows)
//! - Advanced typography with OpenType features
//! - CSS3 filter effects
//! - Path operations and boolean operations
//! - Multiple export formats (PNG, JPEG, PDF, SVG, WebP)
//! - Desktop windowing support (optional)

#![allow(unused_braces)]
#![allow(clippy::unnecessary_wraps)]
#![deny(missing_docs)]
#![warn(clippy::all)]
#![allow(clippy::too_many_arguments)] // Canvas API often requires many parameters

// Core modules
pub mod canvas;
pub mod context;
pub mod path;
pub mod image;
/// Thread-local buffer pool for reusing pixel buffer allocations
pub mod buffer_pool;
/// SIMD-accelerated utility functions for performance-critical operations
pub mod simd_utils;
/// Async image loading support
pub mod image_loader;
/// CSS3 filter effects and image filtering
pub mod filter;
pub mod gradient;
pub mod pattern;
pub mod texture;
pub mod font_library;
pub mod typography;
pub mod utils;
/// GPU acceleration and rendering backends
pub mod gpu;
pub mod error;
pub mod dom_matrix;
/// Event system for async operations
pub mod event;

// GUI module is temporarily disabled until conversion is complete
// #[cfg(feature = "window")]
// pub mod gui;

// Re-export important Skia types for convenience
pub use skia_safe::{
    Color, Point, Rect, Size, Matrix,
    PaintStyle, BlendMode, ClipOp,
    ColorType, ColorSpace, AlphaType,
    PathFillType,
    font_style::{FontStyle, Weight, Width, Slant},
    paint::{Cap, Join},
};

// Re-export main types
pub use canvas::{Canvas, CanvasOptions};
pub use context::{Context2D, ContextAttributes, Dye, PatternSource, State};
pub use path::Path2D;
pub use image::{Image, ImageData, Content};
pub use image_loader::ImageLoader;
pub use event::{EventEmitter, EventData, ListenerId};
pub use gradient::CanvasGradient;
pub use pattern::CanvasPattern;
pub use texture::CanvasTexture;
pub use filter::{Filter, FilterQuality, ImageFilter};
pub use font_library::{FontLibrary, FontInfo, FamilyDetails};
pub use typography::{
    Typesetter, FontSpec, Baseline, DecorationStyle, Spacing,
    clear_metrics_cache, metrics_cache_len, utf16_range,
    to_slant, from_slant, to_width, from_width,
    to_text_align, from_text_align, to_text_baseline, from_text_baseline,
};
pub use dom_matrix::{DOMMatrix, DOMPoint, DOMRect};

// Export context page for export options
pub use context::page::ExportOptions;

// Export GPU types
pub use gpu::RenderingEngine;

// Export error types
pub use error::{SkiaGraphicsError, Result};

// GUI module is temporarily disabled until conversion is complete
// #[cfg(feature = "window")]
// pub use gui::*;

/// Library version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the graphics library
///
/// This function should be called once at the start of your application.
/// It sets up thread pools and other global state.
///
/// # Environment Variables
///
/// - `SKIA_GRAPHICS_THREADS`: Number of threads for the Rayon thread pool
/// - `SKIA_CANVAS_THREADS`: Legacy name, supported for backward compatibility
///
/// If both are set, `SKIA_GRAPHICS_THREADS` takes precedence.
pub fn init() -> Result<()> {
    // Set up custom thread pool if thread count is specified via environment variable.
    // Check new name first, then fall back to old name for backward compatibility
    // with users migrating from skia-canvas.
    let thread_count = std::env::var("SKIA_GRAPHICS_THREADS")
        .or_else(|_| std::env::var("SKIA_CANVAS_THREADS"))
        .ok()
        .and_then(|s| s.parse::<usize>().ok());

    if let Some(num) = thread_count {
        rayon::ThreadPoolBuilder::new()
            .num_threads(num)
            .build_global()
            .map_err(|e| SkiaGraphicsError::other(format!("Failed to initialize thread pool: {}", e)))?;
    }

    Ok(())
}

/// Check if GPU acceleration is available
pub fn gpu_available() -> bool {
    #[cfg(any(feature = "metal", feature = "vulkan"))]
    {
        // Check if GPU backend is actually available at runtime
        RenderingEngine::GPU.selectable()
    }
    #[cfg(not(any(feature = "metal", feature = "vulkan")))]
    {
        false
    }
}

/// Get information about available rendering backends
pub fn backend_info() -> serde_json::Value {
    let mut info = serde_json::json!({
        "version": VERSION,
        "skia_version": "0.87.0", // From skia-safe version
        "features": {
            "metal": cfg!(feature = "metal"),
            "vulkan": cfg!(feature = "vulkan"),
            "window": cfg!(feature = "window"),
            "freetype": cfg!(feature = "freetype"),
        },
        "gpu_available": gpu_available(),
    });
    
    // Add platform-specific information
    #[cfg(target_os = "macos")]
    {
        info["platform"] = serde_json::json!("macOS");
        info["preferred_backend"] = serde_json::json!("Metal");
    }
    
    #[cfg(target_os = "linux")]
    {
        info["platform"] = serde_json::json!("Linux");
        info["preferred_backend"] = serde_json::json!("Vulkan");
    }
    
    #[cfg(target_os = "windows")]
    {
        info["platform"] = serde_json::json!("Windows");
        info["preferred_backend"] = serde_json::json!("Vulkan");
    }
    
    info
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
    
    #[test]
    fn test_backend_info() {
        let info = backend_info();
        assert!(info["version"].is_string());
        assert!(info["features"].is_object());
    }
    
    #[test]
    fn test_init() {
        assert!(init().is_ok());
    }
}