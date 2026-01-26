//! Error types for the skia-graphics-rs library.
//!
//! This module provides comprehensive error handling that maps to JavaScript
//! error types (Error, TypeError, RangeError) for proper API semantics.

use thiserror::Error;

/// The main error type for skia-graphics-rs operations.
///
/// Error variants are categorized to match JavaScript error semantics:
/// - `InvalidArgument` maps to JavaScript TypeError (wrong type/value)
/// - `RangeError` maps to JavaScript RangeError (value out of valid range)
/// - Other variants map to JavaScript Error (generic errors)
#[derive(Debug, Error)]
pub enum SkiaGraphicsError {
    // ========================================================================
    // Type/Argument Errors (maps to JavaScript TypeError)
    // ========================================================================

    /// Invalid argument type or value provided.
    /// Maps to JavaScript TypeError for API consistency.
    ///
    /// Used for:
    /// - Wrong argument types (expected Path2D, got something else)
    /// - Missing required arguments
    /// - Invalid string values for enums
    #[error("TypeError: {0}")]
    InvalidArgument(String),

    // ========================================================================
    // Range Errors (maps to JavaScript RangeError)
    // ========================================================================

    /// Value is outside the valid range.
    /// Maps to JavaScript RangeError for API consistency.
    ///
    /// Used for:
    /// - Radius values must be positive
    /// - Color stop offsets must be between 0.0 and 1.0
    /// - textContrast/textGamma out of bounds
    #[error("RangeError: {0}")]
    RangeError(String),

    /// Invalid dimensions provided (must be non-negative and finite).
    /// Canvas creation allows zero dimensions; export requires positive.
    #[error("Invalid dimensions: {0}")]
    InvalidDimensions(String),

    // ========================================================================
    // Domain-Specific Errors (map to JavaScript Error)
    // ========================================================================

    /// Export operation failed (encoding, file writing, format issues).
    #[error("Export failed: {0}")]
    ExportError(String),

    /// Font loading, decoding, or rendering error.
    #[error("Font error: {0}")]
    FontError(String),

    /// Path operation failed (SVG parsing, boolean ops, interpolation).
    #[error("Path error: {0}")]
    PathError(String),

    /// Image loading, decoding, or processing error.
    #[error("Image error: {0}")]
    ImageError(String),

    /// Color parsing or conversion error.
    #[error("Color error: {0}")]
    ColorError(String),

    /// Gradient creation or color stop error.
    #[error("Gradient error: {0}")]
    GradientError(String),

    /// Texture/pattern creation or rendering error.
    #[error("Texture error: {0}")]
    TextureError(String),

    /// GPU/rendering engine error (Vulkan, Metal, context creation).
    #[error("GPU error: {0}")]
    GpuError(String),

    /// Matrix operation error (e.g., non-invertible matrix).
    #[error("Matrix error: {0}")]
    MatrixError(String),

    /// Canvas operation error (recording, pixel access).
    #[error("Canvas error: {0}")]
    CanvasError(String),

    /// Typography/text rendering error.
    #[error("Typography error: {0}")]
    TypographyError(String),

    /// CSS filter parsing or application error.
    #[error("Filter error: {0}")]
    FilterError(String),

    /// GUI/window system error.
    #[error("GUI error: {0}")]
    GuiError(String),

    /// Generic parsing error (SVG, CSS, etc.).
    #[error("Parse error: {0}")]
    ParseError(String),

    // ========================================================================
    // Wrapped External Errors
    // ========================================================================

    /// I/O operation failed.
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// JSON serialization/deserialization error.
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// UTF-8 conversion error (from Vec<u8>).
    #[error("UTF-8 error: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),

    /// UTF-8 conversion error (from &[u8]).
    #[error("UTF-8 error: {0}")]
    Utf8StrError(#[from] std::str::Utf8Error),

    /// Integer parsing error.
    #[error("Parse error: {0}")]
    ParseIntError(#[from] std::num::ParseIntError),

    /// Float parsing error.
    #[error("Parse error: {0}")]
    ParseFloatError(#[from] std::num::ParseFloatError),

    /// Generic error with custom message.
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
    // ========================================================================
    // Type Error Constructors (JavaScript TypeError equivalents)
    // ========================================================================

    /// Create an InvalidArgument error for missing arguments.
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::error::SkiaGraphicsError;
    /// let err = SkiaGraphicsError::not_enough_arguments(&["x", "y", "width"][2..]);
    /// assert!(err.to_string().contains("missing: width"));
    /// ```
    pub fn not_enough_arguments(missing: &[&str]) -> Self {
        Self::InvalidArgument(format!("not enough arguments (missing: {})", missing.join(", ")))
    }

    /// Create an InvalidArgument error for expected type mismatch.
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::error::SkiaGraphicsError;
    /// let err = SkiaGraphicsError::expected_type("Path2D", "1st");
    /// assert!(err.to_string().contains("Expected a Path2D"));
    /// ```
    pub fn expected_type(expected: &str, position: &str) -> Self {
        Self::InvalidArgument(format!("Expected a {} for {} arg", expected, position))
    }

    /// Create an InvalidArgument error for expected value type on an attribute.
    pub fn expected_value_type(value_type: &str, attr: &str) -> Self {
        Self::InvalidArgument(format!("Expected a {} for \"{}\"", value_type, attr))
    }

    /// Create an InvalidArgument error for invalid enum/string value.
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::error::SkiaGraphicsError;
    /// let err = SkiaGraphicsError::invalid_enum_value("repetition", &["repeat", "repeat-x", "repeat-y", "no-repeat"]);
    /// ```
    pub fn invalid_enum_value(attr: &str, valid_values: &[&str]) -> Self {
        Self::InvalidArgument(format!(
            "Expected `{}` to be one of: {}",
            attr,
            valid_values.iter().map(|v| format!("\"{}\"", v)).collect::<Vec<_>>().join(", ")
        ))
    }

    /// Create an InvalidArgument error for a specific invalid argument.
    pub fn invalid_argument<S: Into<String>>(msg: S) -> Self {
        Self::InvalidArgument(msg.into())
    }

    // ========================================================================
    // Range Error Constructors (JavaScript RangeError equivalents)
    // ========================================================================

    /// Create a RangeError for a value that must be positive.
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::error::SkiaGraphicsError;
    /// let err = SkiaGraphicsError::must_be_positive("Radius");
    /// assert!(err.to_string().contains("must be positive"));
    /// ```
    pub fn must_be_positive(name: &str) -> Self {
        Self::RangeError(format!("{} value must be positive", name))
    }

    /// Create a RangeError for a value outside an inclusive range.
    ///
    /// # Example
    /// ```
    /// use skia_graphics_rs::error::SkiaGraphicsError;
    /// let err = SkiaGraphicsError::out_of_range("textContrast", 0.0, 1.0);
    /// ```
    pub fn out_of_range(name: &str, min: f32, max: f32) -> Self {
        Self::RangeError(format!(
            "Expected a number between {} and {} for `{}`",
            min, max, name
        ))
    }

    /// Create a RangeError with a custom message.
    pub fn range_error<S: Into<String>>(msg: S) -> Self {
        Self::RangeError(msg.into())
    }

    // ========================================================================
    // Dimension Error Constructors
    // ========================================================================

    /// Create an InvalidDimensions error for canvas creation.
    pub fn invalid_dimensions(width: f32, height: f32) -> Self {
        Self::InvalidDimensions(format!(
            "width ({}) and height ({}) must be non-negative and finite",
            width, height
        ))
    }

    /// Create an InvalidDimensions error for export operations (requires positive).
    pub fn invalid_dimensions_for_export(width: f32, height: f32) -> Self {
        Self::InvalidDimensions(format!(
            "Canvas width ({}) and height ({}) must be non-zero for export",
            width, height
        ))
    }

    // ========================================================================
    // Domain-Specific Error Constructors
    // ========================================================================

    /// Create a new ExportError.
    pub fn export_error<S: Into<String>>(msg: S) -> Self {
        Self::ExportError(msg.into())
    }

    /// Create an ExportError for unsupported format.
    pub fn unsupported_format(format: &str) -> Self {
        Self::ExportError(format!("Unsupported file format: {}", format))
    }

    /// Create an ExportError for encoding failure.
    pub fn encoding_failed(format: &str, details: Option<&str>) -> Self {
        match details {
            Some(d) => Self::ExportError(format!("Could not encode as {}: {}", format, d)),
            None => Self::ExportError(format!("Could not encode as {}", format)),
        }
    }

    /// Create a new FontError.
    pub fn font_error<S: Into<String>>(msg: S) -> Self {
        Self::FontError(msg.into())
    }

    /// Create a FontError for file read failure.
    pub fn font_file_error(path: &std::path::Path, reason: &str) -> Self {
        Self::FontError(format!("{}: \"{}\"", reason, path.display()))
    }

    /// Create a FontError for decode failure.
    pub fn font_decode_error(path: &std::path::Path) -> Self {
        Self::FontError(format!("Could not decode font data in {}", path.display()))
    }

    /// Create a new PathError.
    pub fn path_error<S: Into<String>>(msg: S) -> Self {
        Self::PathError(msg.into())
    }

    /// Create a PathError for invalid SVG path string.
    pub fn invalid_svg_path() -> Self {
        Self::PathError("Expected a valid SVG path string".to_string())
    }

    /// Create a PathError for failed path operation.
    pub fn path_op_failed() -> Self {
        Self::PathError("path operation failed".to_string())
    }

    /// Create a PathError for invalid path op name.
    pub fn invalid_path_op() -> Self {
        Self::PathError("pathOp must be Difference, Intersect, Union, XOR, or Complement".to_string())
    }

    /// Create a PathError for interpolation mismatch.
    pub fn interpolation_mismatch() -> Self {
        Self::PathError(
            "Can only interpolate between two Path2D objects with the same number of points and control points".to_string()
        )
    }

    /// Create a new ImageError.
    pub fn image_error<S: Into<String>>(msg: S) -> Self {
        Self::ImageError(msg.into())
    }

    /// Create an ImageError for pixel data failure.
    pub fn pixel_data_error(color_type: &str) -> Self {
        Self::ImageError(format!("Could not get image data (format: {})", color_type))
    }

    /// Create a new ColorError.
    pub fn color_error<S: Into<String>>(msg: S) -> Self {
        Self::ColorError(msg.into())
    }

    /// Create a new GradientError.
    pub fn gradient_error<S: Into<String>>(msg: S) -> Self {
        Self::GradientError(msg.into())
    }

    /// Create a GradientError for color stop offset out of range.
    pub fn color_stop_out_of_range() -> Self {
        Self::GradientError("Color stop offsets must be between 0.0 and 1.0".to_string())
    }

    /// Create a new TextureError.
    pub fn texture_error<S: Into<String>>(msg: S) -> Self {
        Self::TextureError(msg.into())
    }

    /// Create a new GpuError.
    pub fn gpu_error<S: Into<String>>(msg: S) -> Self {
        Self::GpuError(msg.into())
    }

    /// Create a GpuError for unsupported MSAA sample count.
    pub fn msaa_not_supported(requested: usize, valid: &[usize]) -> Self {
        Self::GpuError(format!(
            "{}x MSAA not supported by GPU (options: {:?})",
            requested, valid
        ))
    }

    /// Create a new MatrixError.
    pub fn matrix_error<S: Into<String>>(msg: S) -> Self {
        Self::MatrixError(msg.into())
    }

    /// Create a new CanvasError.
    pub fn canvas_error<S: Into<String>>(msg: S) -> Self {
        Self::CanvasError(msg.into())
    }

    /// Create a CanvasError for picture recorder failure.
    pub fn picture_recorder_failed() -> Self {
        Self::CanvasError("Canvas's PictureRecorder failed to generate an image".to_string())
    }

    /// Create a new TypographyError.
    pub fn typography_error<S: Into<String>>(msg: S) -> Self {
        Self::TypographyError(msg.into())
    }

    /// Create a new FilterError.
    pub fn filter_error<S: Into<String>>(msg: S) -> Self {
        Self::FilterError(msg.into())
    }

    /// Create a new GuiError.
    pub fn gui_error<S: Into<String>>(msg: S) -> Self {
        Self::GuiError(msg.into())
    }

    /// Create a GuiError for invalid event loop mode.
    pub fn invalid_event_loop_mode(mode: &str) -> Self {
        Self::GuiError(format!("Invalid event loop mode: {}", mode))
    }

    /// Create a new ParseError.
    pub fn parse_error<S: Into<String>>(msg: S) -> Self {
        Self::ParseError(msg.into())
    }

    /// Create a generic error.
    pub fn other<S: Into<String>>(msg: S) -> Self {
        Self::Other(msg.into())
    }

    // ========================================================================
    // Error Classification Methods
    // ========================================================================

    /// Returns true if this error should be thrown as a JavaScript TypeError.
    pub fn is_type_error(&self) -> bool {
        matches!(self, Self::InvalidArgument(_))
    }

    /// Returns true if this error should be thrown as a JavaScript RangeError.
    pub fn is_range_error(&self) -> bool {
        matches!(self, Self::RangeError(_) | Self::InvalidDimensions(_))
    }

    /// Returns the appropriate JavaScript error type name.
    pub fn js_error_type(&self) -> &'static str {
        if self.is_type_error() {
            "TypeError"
        } else if self.is_range_error() {
            "RangeError"
        } else {
            "Error"
        }
    }
}

/// A specialized Result type for skia-graphics-rs operations.
pub type Result<T> = std::result::Result<T, SkiaGraphicsError>;

/// Validation utilities for common parameter checks.
///
/// These functions provide consistent error messages and map to appropriate
/// JavaScript error types (TypeError, RangeError, Error).
pub mod validation {
    use super::{Result, SkiaGraphicsError};

    // ========================================================================
    // Dimension Validation
    // ========================================================================

    /// Validate that dimensions are non-negative and finite (allows zero).
    ///
    /// This matches HTML Canvas spec: zero dimensions are valid but produce
    /// a canvas that cannot be exported. Export operations should call
    /// `validate_dimensions_for_export` to reject zero dimensions.
    ///
    /// # Errors
    /// Returns `InvalidDimensions` if width or height is negative or non-finite.
    pub fn validate_dimensions(width: f32, height: f32) -> Result<()> {
        if !width.is_finite() || !height.is_finite() || width < 0.0 || height < 0.0 {
            return Err(SkiaGraphicsError::invalid_dimensions(width, height));
        }
        Ok(())
    }

    /// Validate that dimensions are positive and finite (for export operations).
    ///
    /// Export operations require positive non-zero dimensions since you cannot
    /// create a meaningful image with zero width or height.
    ///
    /// # Errors
    /// Returns `ExportError` if width or height is zero, negative, or non-finite.
    pub fn validate_dimensions_for_export(width: f32, height: f32) -> Result<()> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(SkiaGraphicsError::invalid_dimensions_for_export(width, height));
        }
        Ok(())
    }

    /// Validate that a single dimension is non-negative and finite (allows zero).
    ///
    /// # Errors
    /// Returns `InvalidDimensions` if value is negative or non-finite.
    pub fn validate_dimension(value: f32, name: &str) -> Result<()> {
        if !value.is_finite() || value < 0.0 {
            return Err(SkiaGraphicsError::InvalidDimensions(format!(
                "{} ({}) must be non-negative and finite", name, value
            )));
        }
        Ok(())
    }

    // ========================================================================
    // Numeric Validation
    // ========================================================================

    /// Validate that a value is finite.
    ///
    /// # Errors
    /// Returns `InvalidArgument` if value is NaN or infinite.
    pub fn validate_finite(value: f32, name: &str) -> Result<()> {
        if !value.is_finite() {
            return Err(SkiaGraphicsError::InvalidArgument(format!(
                "{} ({}) must be finite", name, value
            )));
        }
        Ok(())
    }

    /// Validate that a value is positive (> 0).
    ///
    /// Used for radius values in arc operations.
    ///
    /// # Errors
    /// Returns `RangeError` if value is not positive.
    pub fn validate_positive(value: f32, name: &str) -> Result<()> {
        if value <= 0.0 || !value.is_finite() {
            return Err(SkiaGraphicsError::must_be_positive(name));
        }
        Ok(())
    }

    /// Validate that a value is non-negative (>= 0).
    ///
    /// # Errors
    /// Returns `RangeError` if value is negative.
    pub fn validate_non_negative(value: f32, name: &str) -> Result<()> {
        if value < 0.0 || !value.is_finite() {
            return Err(SkiaGraphicsError::RangeError(format!(
                "{} value must be non-negative", name
            )));
        }
        Ok(())
    }

    /// Validate that a value is within an inclusive range [min, max].
    ///
    /// Used for textContrast, textGamma, opacity, etc.
    ///
    /// # Errors
    /// Returns `RangeError` if value is outside the range.
    pub fn validate_range_inclusive(value: f32, min: f32, max: f32, name: &str) -> Result<()> {
        if !value.is_finite() || value < min || value > max {
            return Err(SkiaGraphicsError::out_of_range(name, min, max));
        }
        Ok(())
    }

    /// Validate that a range is valid (start <= end).
    ///
    /// # Errors
    /// Returns generic error if start > end.
    pub fn validate_range(start: f32, end: f32, name: &str) -> Result<()> {
        if start > end {
            return Err(SkiaGraphicsError::Other(format!(
                "{} range invalid: start ({}) > end ({})", name, start, end
            )));
        }
        Ok(())
    }

    // ========================================================================
    // Color Stop Validation
    // ========================================================================

    /// Validate that a color stop offset is within [0.0, 1.0].
    ///
    /// # Errors
    /// Returns `GradientError` if offset is outside valid range.
    pub fn validate_color_stop_offset(offset: f32) -> Result<()> {
        if !offset.is_finite() || !(0.0..=1.0).contains(&offset) {
            return Err(SkiaGraphicsError::color_stop_out_of_range());
        }
        Ok(())
    }

    // ========================================================================
    // Argument Count Validation
    // ========================================================================

    /// Validate that at least the minimum number of arguments were provided.
    ///
    /// # Arguments
    /// * `actual` - The number of arguments actually provided
    /// * `required` - The minimum number of required arguments
    /// * `names` - Names of all expected arguments (for error message)
    ///
    /// # Errors
    /// Returns `InvalidArgument` if not enough arguments.
    pub fn validate_argument_count(actual: usize, required: usize, names: &[&str]) -> Result<()> {
        if actual < required {
            let missing = &names[actual..required.min(names.len())];
            return Err(SkiaGraphicsError::not_enough_arguments(missing));
        }
        Ok(())
    }

    // ========================================================================
    // Optional Value Extraction with Validation
    // ========================================================================

    /// Ensure a value is Some, returning a type error if None.
    ///
    /// # Errors
    /// Returns `InvalidArgument` if value is None.
    pub fn require_some<T>(value: Option<T>, expected: &str, position: &str) -> Result<T> {
        value.ok_or_else(|| SkiaGraphicsError::expected_type(expected, position))
    }

    /// Ensure a result is Ok, mapping the error to InvalidArgument.
    ///
    /// # Errors
    /// Returns `InvalidArgument` with custom message if result is Err.
    pub fn require_ok<T, E>(result: std::result::Result<T, E>, error_msg: &str) -> Result<T> {
        result.map_err(|_| SkiaGraphicsError::InvalidArgument(error_msg.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::validation::*;

    #[test]
    fn test_dimension_validation() {
        assert!(validate_dimensions(100.0, 100.0).is_ok());
        assert!(validate_dimensions(0.0, 0.0).is_ok());
        assert!(validate_dimensions(-1.0, 100.0).is_err());
        assert!(validate_dimensions(f32::NAN, 100.0).is_err());
        assert!(validate_dimensions(f32::INFINITY, 100.0).is_err());
    }

    #[test]
    fn test_dimension_for_export_validation() {
        assert!(validate_dimensions_for_export(100.0, 100.0).is_ok());
        assert!(validate_dimensions_for_export(0.0, 100.0).is_err());
        assert!(validate_dimensions_for_export(100.0, 0.0).is_err());
    }

    #[test]
    fn test_positive_validation() {
        assert!(validate_positive(1.0, "Radius").is_ok());
        assert!(validate_positive(0.0, "Radius").is_err());
        assert!(validate_positive(-1.0, "Radius").is_err());
    }

    #[test]
    fn test_range_inclusive_validation() {
        assert!(validate_range_inclusive(0.5, 0.0, 1.0, "opacity").is_ok());
        assert!(validate_range_inclusive(0.0, 0.0, 1.0, "opacity").is_ok());
        assert!(validate_range_inclusive(1.0, 0.0, 1.0, "opacity").is_ok());
        assert!(validate_range_inclusive(-0.1, 0.0, 1.0, "opacity").is_err());
        assert!(validate_range_inclusive(1.1, 0.0, 1.0, "opacity").is_err());
    }

    #[test]
    fn test_color_stop_validation() {
        assert!(validate_color_stop_offset(0.0).is_ok());
        assert!(validate_color_stop_offset(0.5).is_ok());
        assert!(validate_color_stop_offset(1.0).is_ok());
        assert!(validate_color_stop_offset(-0.1).is_err());
        assert!(validate_color_stop_offset(1.1).is_err());
    }

    #[test]
    fn test_argument_count_validation() {
        let names = &["x", "y", "width", "height"];
        assert!(validate_argument_count(4, 4, names).is_ok());
        assert!(validate_argument_count(2, 2, names).is_ok());
        assert!(validate_argument_count(2, 4, names).is_err());
    }

    #[test]
    fn test_error_classification() {
        assert!(SkiaGraphicsError::invalid_argument("test").is_type_error());
        assert!(SkiaGraphicsError::range_error("test").is_range_error());
        assert!(SkiaGraphicsError::invalid_dimensions(0.0, 0.0).is_range_error());
        assert!(!SkiaGraphicsError::other("test").is_type_error());
        assert!(!SkiaGraphicsError::other("test").is_range_error());
    }

    #[test]
    fn test_js_error_type() {
        assert_eq!(SkiaGraphicsError::invalid_argument("test").js_error_type(), "TypeError");
        assert_eq!(SkiaGraphicsError::range_error("test").js_error_type(), "RangeError");
        assert_eq!(SkiaGraphicsError::other("test").js_error_type(), "Error");
    }
}