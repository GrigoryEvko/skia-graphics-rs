//! Error types for the skia-graphics-rs library.

use thiserror::Error;

/// The main error type for skia-graphics-rs operations
#[derive(Debug, Error)]
pub enum SkiaGraphicsError {
    /// Invalid dimensions provided (must be positive and finite)
    #[error("Invalid dimensions: {0}")]
    InvalidDimensions(String),

    /// Export operation failed
    #[error("Export failed: {0}")]
    ExportError(String),

    /// Font-related error
    #[error("Font error: {0}")]
    FontError(String),

    /// Path operation failed
    #[error("Path operation failed: {0}")]
    PathError(String),

    /// Image operation failed
    #[error("Image error: {0}")]
    ImageError(String),

    /// Color parsing or conversion error
    #[error("Color error: {0}")]
    ColorError(String),

    /// GPU/rendering engine error
    #[error("GPU error: {0}")]
    GpuError(String),

    /// Matrix operation error (e.g., non-invertible matrix)
    #[error("Matrix error: {0}")]
    MatrixError(String),

    /// Canvas operation error
    #[error("Canvas error: {0}")]
    CanvasError(String),

    /// Typography/text rendering error
    #[error("Typography error: {0}")]
    TypographyError(String),

    /// Filter operation error
    #[error("Filter error: {0}")]
    FilterError(String),

    /// I/O operation failed
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// JSON serialization/deserialization error
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// UTF-8 conversion error
    #[error("UTF-8 error: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),

    /// Generic error with custom message
    #[error("{0}")]
    Other(String),
}

impl From<&str> for SkiaGraphicsError {
    fn from(msg: &str) -> Self {
        Self::Other(msg.to_string())
    }
}

impl From<String> for SkiaGraphicsError {
    fn from(msg: String) -> Self {
        Self::Other(msg)
    }
}

impl SkiaGraphicsError {
    /// Create a new InvalidDimensions error
    pub fn invalid_dimensions(width: f32, height: f32) -> Self {
        Self::InvalidDimensions(format!(
            "width ({}) and height ({}) must be non-negative and finite", 
            width, height
        ))
    }

    /// Create a new ExportError
    pub fn export_error<S: Into<String>>(msg: S) -> Self {
        Self::ExportError(msg.into())
    }

    /// Create a new FontError
    pub fn font_error<S: Into<String>>(msg: S) -> Self {
        Self::FontError(msg.into())
    }

    /// Create a new PathError
    pub fn path_error<S: Into<String>>(msg: S) -> Self {
        Self::PathError(msg.into())
    }

    /// Create a new ImageError
    pub fn image_error<S: Into<String>>(msg: S) -> Self {
        Self::ImageError(msg.into())
    }

    /// Create a new ColorError
    pub fn color_error<S: Into<String>>(msg: S) -> Self {
        Self::ColorError(msg.into())
    }

    /// Create a new GpuError
    pub fn gpu_error<S: Into<String>>(msg: S) -> Self {
        Self::GpuError(msg.into())
    }

    /// Create a new MatrixError
    pub fn matrix_error<S: Into<String>>(msg: S) -> Self {
        Self::MatrixError(msg.into())
    }

    /// Create a new CanvasError
    pub fn canvas_error<S: Into<String>>(msg: S) -> Self {
        Self::CanvasError(msg.into())
    }

    /// Create a new TypographyError
    pub fn typography_error<S: Into<String>>(msg: S) -> Self {
        Self::TypographyError(msg.into())
    }

    /// Create a new FilterError
    pub fn filter_error<S: Into<String>>(msg: S) -> Self {
        Self::FilterError(msg.into())
    }

    /// Create a generic error
    pub fn other<S: Into<String>>(msg: S) -> Self {
        Self::Other(msg.into())
    }
}

/// A specialized Result type for skia-graphics-rs operations
pub type Result<T> = std::result::Result<T, SkiaGraphicsError>;

/// Validation utilities
pub mod validation {
    use super::{Result, SkiaGraphicsError};

    /// Validate that dimensions are positive and finite
    pub fn validate_dimensions(width: f32, height: f32) -> Result<()> {
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(SkiaGraphicsError::invalid_dimensions(width, height));
        }
        Ok(())
    }

    /// Validate that a single dimension is positive and finite
    pub fn validate_dimension(value: f32, name: &str) -> Result<()> {
        if !value.is_finite() || value < 0.0 {
            return Err(SkiaGraphicsError::InvalidDimensions(format!(
                "{} ({}) must be non-negative and finite", name, value
            )));
        }
        Ok(())
    }

    /// Validate that a value is finite
    pub fn validate_finite(value: f32, name: &str) -> Result<()> {
        if !value.is_finite() {
            return Err(SkiaGraphicsError::Other(format!(
                "{} ({}) must be finite", name, value
            )));
        }
        Ok(())
    }

    /// Validate that a range is valid (start <= end)
    pub fn validate_range(start: f32, end: f32, name: &str) -> Result<()> {
        if start > end {
            return Err(SkiaGraphicsError::Other(format!(
                "{} range invalid: start ({}) > end ({})", name, start, end
            )));
        }
        Ok(())
    }
}