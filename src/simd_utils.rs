//! SIMD-accelerated utility functions for performance-critical operations.
//!
//! This module provides vectorized implementations of common operations used
//! in image filtering, using `std::simd` (portable SIMD) for cross-platform
//! acceleration.
//!
//! # Performance Notes
//!
//! These functions process multiple values per iteration using SIMD lanes:
//! - `f32x8`: 8 single-precision floats per operation
//! - `f32x16`: 16 single-precision floats per operation (when beneficial)
//!
//! The actual speedup depends on the target architecture's SIMD capabilities.

use std::simd::{f32x8, num::SimdFloat};

/// SIMD width for f32 operations (8 lanes).
const SIMD_WIDTH: usize = 8;

/// Generate a contrast lookup table using SIMD acceleration.
///
/// Computes the contrast transformation for all 256 possible byte values:
/// `result = clamp(127.0 + amt * (i - 127.0), 0.0, 255.0)`
///
/// This is equivalent to the formula: `127 + amt * orig - 127 * amt`
/// where `orig` is the input value (0-255).
///
/// # Arguments
/// * `amt` - Contrast multiplier (0.0 = gray, 1.0 = unchanged, >1.0 = increased contrast)
///
/// # Returns
/// A 256-element lookup table where `lut[i]` is the output value for input `i`.
///
/// # Performance
/// Processes 8 values per iteration using f32x8 SIMD operations.
/// 256 / 8 = 32 iterations instead of 256 scalar iterations.
#[inline]
pub fn generate_contrast_lut_simd(amt: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];

    // Broadcast constants to SIMD vectors
    let amt_vec = f32x8::splat(amt);
    let offset = f32x8::splat(127.0 * (1.0 - amt));
    let min_val = f32x8::splat(0.0);
    let max_val = f32x8::splat(255.0);

    // Process 8 values at a time
    // Total: 256 values / 8 lanes = 32 iterations
    for chunk_idx in 0..32 {
        let base = (chunk_idx * SIMD_WIDTH) as f32;

        // Create vector of indices: [base, base+1, base+2, ..., base+7]
        let indices = f32x8::from_array([
            base,
            base + 1.0,
            base + 2.0,
            base + 3.0,
            base + 4.0,
            base + 5.0,
            base + 6.0,
            base + 7.0,
        ]);

        // Compute: result = amt * i + 127 * (1 - amt) = amt * i + offset
        // This simplifies from: 127 + amt * (i - 127)
        let result = amt_vec * indices + offset;

        // Clamp to [0, 255] range
        let clamped = result.simd_clamp(min_val, max_val);

        // Convert to u8 and store
        let arr = clamped.to_array();
        let start = chunk_idx * SIMD_WIDTH;
        for j in 0..SIMD_WIDTH {
            lut[start + j] = arr[j] as u8;
        }
    }

    lut
}

/// Generate an invert lookup table using SIMD acceleration.
///
/// Computes the invert transformation using the algebraically simplified formula:
/// `result = (1.0 - 2.0 * amt) * i + 255.0 * amt`
///
/// This is derived from: `orig * (1 - amt) + (255 - orig) * amt`
/// which simplifies to: `orig - 2 * orig * amt + 255 * amt = (1 - 2*amt) * orig + 255 * amt`
///
/// # Arguments
/// * `amt` - Invert amount (0.0 = unchanged, 1.0 = fully inverted, 0.5 = gray)
///
/// # Returns
/// A 256-element lookup table where `lut[i]` is the output value for input `i`.
///
/// # Performance
/// Processes 8 values per iteration using f32x8 SIMD operations.
/// Uses algebraic simplification to reduce from 4 operations to 2 per value.
#[inline]
pub fn generate_invert_lut_simd(amt: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];

    // Precompute constants for the simplified formula:
    // result = scale * i + offset
    // where scale = (1.0 - 2.0 * amt) and offset = 255.0 * amt
    let scale = f32x8::splat(1.0 - 2.0 * amt);
    let offset = f32x8::splat(255.0 * amt);
    let min_val = f32x8::splat(0.0);
    let max_val = f32x8::splat(255.0);

    // Process 8 values at a time
    for chunk_idx in 0..32 {
        let base = (chunk_idx * SIMD_WIDTH) as f32;

        // Create vector of indices
        let indices = f32x8::from_array([
            base,
            base + 1.0,
            base + 2.0,
            base + 3.0,
            base + 4.0,
            base + 5.0,
            base + 6.0,
            base + 7.0,
        ]);

        // Compute: result = scale * i + offset
        let result = scale * indices + offset;

        // Clamp to [0, 255] range (handles edge cases near amt = 0.5)
        let clamped = result.simd_clamp(min_val, max_val);

        // Convert to u8 and store
        let arr = clamped.to_array();
        let start = chunk_idx * SIMD_WIDTH;
        for j in 0..SIMD_WIDTH {
            lut[start + j] = arr[j] as u8;
        }
    }

    lut
}

/// Generate a brightness lookup table using SIMD acceleration.
///
/// Computes: `result = clamp(amt * i, 0.0, 255.0)`
///
/// # Arguments
/// * `amt` - Brightness multiplier (0.0 = black, 1.0 = unchanged, >1.0 = brighter)
///
/// # Returns
/// A 256-element lookup table.
#[inline]
pub fn generate_brightness_lut_simd(amt: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];

    let amt_vec = f32x8::splat(amt);
    let min_val = f32x8::splat(0.0);
    let max_val = f32x8::splat(255.0);

    for chunk_idx in 0..32 {
        let base = (chunk_idx * SIMD_WIDTH) as f32;

        let indices = f32x8::from_array([
            base,
            base + 1.0,
            base + 2.0,
            base + 3.0,
            base + 4.0,
            base + 5.0,
            base + 6.0,
            base + 7.0,
        ]);

        let result = amt_vec * indices;
        let clamped = result.simd_clamp(min_val, max_val);

        let arr = clamped.to_array();
        let start = chunk_idx * SIMD_WIDTH;
        for j in 0..SIMD_WIDTH {
            lut[start + j] = arr[j] as u8;
        }
    }

    lut
}

/// Apply a gamma correction curve using SIMD.
///
/// Computes: `result = 255 * (i / 255) ^ gamma`
///
/// # Arguments
/// * `gamma` - Gamma exponent (1.0 = linear, <1.0 = brighter midtones, >1.0 = darker midtones)
///
/// # Returns
/// A 256-element lookup table with gamma-corrected values.
///
/// # Note
/// This function uses scalar powf() since SIMD pow is not available in std::simd.
/// The outer loop still benefits from better cache locality.
#[inline]
pub fn generate_gamma_lut(gamma: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];
    let inv_255 = 1.0 / 255.0;

    for i in 0..256 {
        let normalized = (i as f32) * inv_255;
        let corrected = normalized.powf(gamma);
        lut[i] = (corrected * 255.0).clamp(0.0, 255.0) as u8;
    }

    lut
}

/// Scalar fallback for contrast LUT generation (for reference and testing).
///
/// This is the original non-SIMD implementation, kept for:
/// - Verification of SIMD correctness
/// - Fallback on platforms without SIMD support
/// - Performance comparison benchmarks
#[inline]
#[allow(dead_code)]
pub fn generate_contrast_lut_scalar(amt: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];
    for i in 0..256 {
        let orig = i as f32;
        lut[i] = (127.0 + amt * orig - (127.0 * amt)).clamp(0.0, 255.0) as u8;
    }
    lut
}

/// Scalar fallback for invert LUT generation (for reference and testing).
#[inline]
#[allow(dead_code)]
pub fn generate_invert_lut_scalar(amt: f32) -> [u8; 256] {
    let mut lut = [0u8; 256];
    for i in 0..256 {
        let orig = i as f32;
        let inv = 255.0 - orig;
        lut[i] = (orig * (1.0 - amt) + inv * amt) as u8;
    }
    lut
}

// ============================================================================
// Color Matrix and LUT Generation Functions
// ============================================================================

/// Standard luminance weights per ITU-R BT.709 (sRGB primaries).
/// These coefficients model human perception of brightness:
/// - Red contributes ~21% to perceived luminance
/// - Green contributes ~72% (human eyes are most sensitive to green)
/// - Blue contributes ~7%
const LUMA_R: f32 = 0.2126;
const LUMA_G: f32 = 0.7152;
const LUMA_B: f32 = 0.0722;

/// Generate grayscale lookup tables using SIMD acceleration.
///
/// Creates three separate LUTs for R, G, B channels that, when summed,
/// produce the grayscale luminance value:
/// `gray = R_lut[r] + G_lut[g] + B_lut[b]`
///
/// The grayscale formula uses ITU-R BT.709 luminance coefficients:
/// `Y = 0.2126*R + 0.7152*G + 0.0722*B`
///
/// # Arguments
/// * `amt` - Grayscale effect strength (0.0 = no effect, 1.0 = full grayscale)
///
/// # Returns
/// A tuple of three 256-element lookup tables (R_lut, G_lut, B_lut).
///
/// # Usage
/// ```ignore
/// let (r_lut, g_lut, b_lut) = generate_grayscale_lut_simd(1.0);
/// let gray = r_lut[pixel.r] + g_lut[pixel.g] + b_lut[pixel.b];
/// ```
///
/// # Performance
/// Processes 8 values per iteration using f32x8 SIMD operations.
/// Generates all three LUTs in 3 * 32 = 96 SIMD iterations.
#[inline]
pub fn generate_grayscale_lut_simd(amt: f32) -> ([u8; 256], [u8; 256], [u8; 256]) {
    let mut r_lut = [0u8; 256];
    let mut g_lut = [0u8; 256];
    let mut b_lut = [0u8; 256];

    // Precompute weighted coefficients scaled by amount
    let r_weight = f32x8::splat(LUMA_R * amt);
    let g_weight = f32x8::splat(LUMA_G * amt);
    let b_weight = f32x8::splat(LUMA_B * amt);
    let min_val = f32x8::splat(0.0);
    let max_val = f32x8::splat(255.0);

    for chunk_idx in 0..32 {
        let base = (chunk_idx * SIMD_WIDTH) as f32;

        let indices = f32x8::from_array([
            base,
            base + 1.0,
            base + 2.0,
            base + 3.0,
            base + 4.0,
            base + 5.0,
            base + 6.0,
            base + 7.0,
        ]);

        // Compute weighted contributions: weight * i
        let r_result = (r_weight * indices).simd_clamp(min_val, max_val);
        let g_result = (g_weight * indices).simd_clamp(min_val, max_val);
        let b_result = (b_weight * indices).simd_clamp(min_val, max_val);

        let r_arr = r_result.to_array();
        let g_arr = g_result.to_array();
        let b_arr = b_result.to_array();

        let start = chunk_idx * SIMD_WIDTH;
        for j in 0..SIMD_WIDTH {
            r_lut[start + j] = r_arr[j] as u8;
            g_lut[start + j] = g_arr[j] as u8;
            b_lut[start + j] = b_arr[j] as u8;
        }
    }

    (r_lut, g_lut, b_lut)
}

/// Scalar fallback for grayscale LUT generation (for testing/verification).
#[inline]
#[allow(dead_code)]
pub fn generate_grayscale_lut_scalar(amt: f32) -> ([u8; 256], [u8; 256], [u8; 256]) {
    let mut r_lut = [0u8; 256];
    let mut g_lut = [0u8; 256];
    let mut b_lut = [0u8; 256];

    for i in 0..256 {
        let val = i as f32;
        r_lut[i] = (val * LUMA_R * amt).clamp(0.0, 255.0) as u8;
        g_lut[i] = (val * LUMA_G * amt).clamp(0.0, 255.0) as u8;
        b_lut[i] = (val * LUMA_B * amt).clamp(0.0, 255.0) as u8;
    }

    (r_lut, g_lut, b_lut)
}

/// Generate a sepia color matrix with blending.
///
/// Creates a 5x4 color matrix (stored as 20 floats in row-major order) for
/// the sepia effect. The matrix transforms RGB values according to:
///
/// ```text
/// R' = 0.393*R + 0.769*G + 0.189*B
/// G' = 0.349*R + 0.686*G + 0.168*B
/// B' = 0.272*R + 0.534*G + 0.131*B
/// A' = A (alpha unchanged)
/// ```
///
/// With amount blending, each coefficient is interpolated between the
/// identity matrix and the sepia matrix.
///
/// # Arguments
/// * `amt` - Sepia effect strength (0.0 = no effect/identity, 1.0 = full sepia)
///
/// # Returns
/// A 20-element array representing the 5x4 color matrix in row-major order:
/// `[r_r, r_g, r_b, r_a, r_offset, g_r, g_g, g_b, g_a, g_offset, ...]`
///
/// # Matrix Layout
/// ```text
/// | R' |   | r_r  r_g  r_b  r_a  r_off |   | R |
/// | G' | = | g_r  g_g  g_b  g_a  g_off | * | G |
/// | B' |   | b_r  b_g  b_b  b_a  b_off |   | B |
/// | A' |   | a_r  a_g  a_b  a_a  a_off |   | A |
///                                          | 1 |
/// ```
#[inline]
pub fn generate_sepia_matrix(amt: f32) -> [f32; 20] {
    // Sepia coefficients from CSS filter-effects spec
    // https://www.w3.org/TR/filter-effects-1/#sepiaEquivalent
    const SEPIA_R_R: f32 = 0.393;
    const SEPIA_R_G: f32 = 0.769;
    const SEPIA_R_B: f32 = 0.189;
    const SEPIA_G_R: f32 = 0.349;
    const SEPIA_G_G: f32 = 0.686;
    const SEPIA_G_B: f32 = 0.168;
    const SEPIA_B_R: f32 = 0.272;
    const SEPIA_B_G: f32 = 0.534;
    const SEPIA_B_B: f32 = 0.131;

    // Interpolate between identity and sepia matrices
    // For diagonal elements: lerp(1.0, sepia, amt) = 1.0 - amt + sepia * amt = 1.0 - amt * (1.0 - sepia)
    // For off-diagonal: lerp(0.0, sepia, amt) = sepia * amt
    let inv_amt = 1.0 - amt;

    [
        // Row 0: Red output
        SEPIA_R_R * amt + inv_amt, // R contribution (diagonal has identity component)
        SEPIA_R_G * amt,           // G contribution
        SEPIA_R_B * amt,           // B contribution
        0.0,                       // A contribution (no effect)
        0.0,                       // Offset
        // Row 1: Green output
        SEPIA_G_R * amt,
        SEPIA_G_G * amt + inv_amt,
        SEPIA_G_B * amt,
        0.0,
        0.0,
        // Row 2: Blue output
        SEPIA_B_R * amt,
        SEPIA_B_G * amt,
        SEPIA_B_B * amt + inv_amt,
        0.0,
        0.0,
        // Row 3: Alpha output (identity)
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// Generate a saturation color matrix using SIMD acceleration.
///
/// Creates a 5x4 color matrix that adjusts color saturation while preserving
/// luminance. Uses ITU-R BT.709 luminance coefficients for perceptually
/// accurate desaturation.
///
/// The saturation transformation blends between grayscale (amt=0) and
/// identity (amt=1), with oversaturation possible for amt>1.
///
/// # Arguments
/// * `amt` - Saturation multiplier:
///   - 0.0 = fully desaturated (grayscale)
///   - 1.0 = unchanged (identity)
///   - >1.0 = oversaturated
///
/// # Returns
/// A 20-element array representing the 5x4 color matrix.
///
/// # Performance
/// Uses f32x4 SIMD to compute 4 coefficients per operation where beneficial.
/// The actual speedup is modest due to the small data size, but the function
/// serves as a template for more complex SIMD matrix operations.
///
/// # Mathematical Derivation
/// For each output channel C', with luminance weights (wr, wg, wb):
/// ```text
/// C' = C * amt + luminance * (1 - amt)
///    = C * amt + (R*wr + G*wg + B*wb) * (1 - amt)
/// ```
/// Expanding for R output:
/// ```text
/// R' = R * (amt + wr*(1-amt)) + G * (wg*(1-amt)) + B * (wb*(1-amt))
///    = R * (wr + (1-wr)*amt)  + G * (wg - wg*amt) + B * (wb - wb*amt)
/// ```
#[inline]
pub fn generate_saturate_matrix_simd(amt: f32) -> [f32; 20] {
    use std::simd::f32x4;

    // Luminance weights as SIMD vector (with padding for alignment)
    let luma = f32x4::from_array([LUMA_R, LUMA_G, LUMA_B, 0.0]);

    // (1 - amt) factor for off-diagonal elements
    let one_minus_amt = f32x4::splat(1.0 - amt);

    // Base off-diagonal contributions: luma * (1 - amt)
    // This is what each channel contributes to all outputs when desaturating
    let off_diag = luma * one_minus_amt;
    let off_arr = off_diag.to_array();

    // For diagonal elements, we need: luma + (1 - luma) * amt = luma * (1 - amt) + amt
    // Which equals: off_diag + amt
    let amt_vec = f32x4::splat(amt);
    let diag = off_diag + amt_vec;
    let diag_arr = diag.to_array();

    [
        // Row 0: Red output
        // R coefficient: LUMA_R + (1 - LUMA_R) * amt = LUMA_R * (1-amt) + amt
        diag_arr[0], // R -> R (diagonal)
        off_arr[1],  // G -> R
        off_arr[2],  // B -> R
        0.0,         // A -> R
        0.0,         // offset
        // Row 1: Green output
        off_arr[0],  // R -> G
        diag_arr[1], // G -> G (diagonal)
        off_arr[2],  // B -> G
        0.0,
        0.0,
        // Row 2: Blue output
        off_arr[0],  // R -> B
        off_arr[1],  // G -> B
        diag_arr[2], // B -> B (diagonal)
        0.0,
        0.0,
        // Row 3: Alpha output (identity)
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

/// Scalar fallback for saturation matrix (for testing/verification).
#[inline]
#[allow(dead_code)]
pub fn generate_saturate_matrix_scalar(amt: f32) -> [f32; 20] {
    let inv_amt = 1.0 - amt;

    [
        // Row 0: Red
        LUMA_R * inv_amt + amt,
        LUMA_G * inv_amt,
        LUMA_B * inv_amt,
        0.0,
        0.0,
        // Row 1: Green
        LUMA_R * inv_amt,
        LUMA_G * inv_amt + amt,
        LUMA_B * inv_amt,
        0.0,
        0.0,
        // Row 2: Blue
        LUMA_R * inv_amt,
        LUMA_G * inv_amt,
        LUMA_B * inv_amt + amt,
        0.0,
        0.0,
        // Row 3: Alpha
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contrast_lut_simd_vs_scalar() {
        // Test various contrast levels
        for &amt in &[0.0, 0.5, 1.0, 1.5, 2.0, 3.0] {
            let simd_lut = generate_contrast_lut_simd(amt);
            let scalar_lut = generate_contrast_lut_scalar(amt);

            for i in 0..256 {
                assert_eq!(
                    simd_lut[i], scalar_lut[i],
                    "Mismatch at index {} for amt={}: simd={}, scalar={}",
                    i, amt, simd_lut[i], scalar_lut[i]
                );
            }
        }
    }

    #[test]
    fn test_invert_lut_simd_vs_scalar() {
        // Test various invert amounts
        for &amt in &[0.0, 0.25, 0.5, 0.75, 1.0] {
            let simd_lut = generate_invert_lut_simd(amt);
            let scalar_lut = generate_invert_lut_scalar(amt);

            for i in 0..256 {
                // Allow 1 unit difference due to floating point rounding
                let diff = (simd_lut[i] as i32 - scalar_lut[i] as i32).abs();
                assert!(
                    diff <= 1,
                    "Mismatch at index {} for amt={}: simd={}, scalar={}, diff={}",
                    i, amt, simd_lut[i], scalar_lut[i], diff
                );
            }
        }
    }

    #[test]
    fn test_contrast_identity() {
        // amt = 1.0 should be identity (output == input)
        let lut = generate_contrast_lut_simd(1.0);
        for i in 0..256 {
            assert_eq!(lut[i], i as u8, "Identity contrast failed at index {}", i);
        }
    }

    #[test]
    fn test_contrast_zero_gives_gray() {
        // amt = 0.0 should give all gray (127)
        let lut = generate_contrast_lut_simd(0.0);
        for i in 0..256 {
            assert_eq!(lut[i], 127, "Zero contrast should give 127 at index {}", i);
        }
    }

    #[test]
    fn test_invert_identity() {
        // amt = 0.0 should be identity (output == input)
        let lut = generate_invert_lut_simd(0.0);
        for i in 0..256 {
            assert_eq!(lut[i], i as u8, "Identity invert failed at index {}", i);
        }
    }

    #[test]
    fn test_invert_full() {
        // amt = 1.0 should fully invert (output == 255 - input)
        let lut = generate_invert_lut_simd(1.0);
        for i in 0..256 {
            assert_eq!(
                lut[i],
                (255 - i) as u8,
                "Full invert failed at index {}: expected {}, got {}",
                i,
                255 - i,
                lut[i]
            );
        }
    }

    #[test]
    fn test_brightness_identity() {
        // amt = 1.0 should be identity
        let lut = generate_brightness_lut_simd(1.0);
        for i in 0..256 {
            assert_eq!(lut[i], i as u8, "Brightness identity failed at index {}", i);
        }
    }

    #[test]
    fn test_brightness_zero() {
        // amt = 0.0 should give all black
        let lut = generate_brightness_lut_simd(0.0);
        for i in 0..256 {
            assert_eq!(lut[i], 0, "Zero brightness should give 0 at index {}", i);
        }
    }

    #[test]
    fn test_gamma_identity() {
        // gamma = 1.0 should be identity
        let lut = generate_gamma_lut(1.0);
        for i in 0..256 {
            assert_eq!(lut[i], i as u8, "Gamma identity failed at index {}", i);
        }
    }

    // ========================================================================
    // Grayscale LUT Tests
    // ========================================================================

    #[test]
    fn test_grayscale_lut_simd_vs_scalar() {
        for &amt in &[0.0, 0.25, 0.5, 0.75, 1.0] {
            let (r_simd, g_simd, b_simd) = generate_grayscale_lut_simd(amt);
            let (r_scalar, g_scalar, b_scalar) = generate_grayscale_lut_scalar(amt);

            for i in 0..256 {
                assert_eq!(
                    r_simd[i], r_scalar[i],
                    "R LUT mismatch at index {} for amt={}: simd={}, scalar={}",
                    i, amt, r_simd[i], r_scalar[i]
                );
                assert_eq!(
                    g_simd[i], g_scalar[i],
                    "G LUT mismatch at index {} for amt={}: simd={}, scalar={}",
                    i, amt, g_simd[i], g_scalar[i]
                );
                assert_eq!(
                    b_simd[i], b_scalar[i],
                    "B LUT mismatch at index {} for amt={}: simd={}, scalar={}",
                    i, amt, b_simd[i], b_scalar[i]
                );
            }
        }
    }

    #[test]
    fn test_grayscale_lut_zero_amount() {
        // amt = 0.0 should give all zeros (no contribution to grayscale)
        let (r_lut, g_lut, b_lut) = generate_grayscale_lut_simd(0.0);
        for i in 0..256 {
            assert_eq!(r_lut[i], 0, "R LUT should be 0 at index {} for amt=0", i);
            assert_eq!(g_lut[i], 0, "G LUT should be 0 at index {} for amt=0", i);
            assert_eq!(b_lut[i], 0, "B LUT should be 0 at index {} for amt=0", i);
        }
    }

    #[test]
    fn test_grayscale_lut_full_amount() {
        // amt = 1.0: verify LUT sum for white (255,255,255) is approximately 255
        let (r_lut, g_lut, b_lut) = generate_grayscale_lut_simd(1.0);
        let gray = r_lut[255] as u16 + g_lut[255] as u16 + b_lut[255] as u16;
        // Due to rounding, allow small deviation
        assert!(
            (250..=256).contains(&gray),
            "Grayscale of white should be ~255, got {}",
            gray
        );

        // Verify proportions are correct (G should be largest, B smallest)
        assert!(g_lut[255] > r_lut[255], "G weight should exceed R weight");
        assert!(r_lut[255] > b_lut[255], "R weight should exceed B weight");
    }

    #[test]
    fn test_grayscale_lut_weights() {
        // Verify the weights at index 255 match expected luminance coefficients
        let (r_lut, g_lut, b_lut) = generate_grayscale_lut_simd(1.0);

        let expected_r = (255.0 * LUMA_R) as u8; // ~54
        let expected_g = (255.0 * LUMA_G) as u8; // ~182
        let expected_b = (255.0 * LUMA_B) as u8; // ~18

        assert_eq!(r_lut[255], expected_r, "R weight at 255 should be {}", expected_r);
        assert_eq!(g_lut[255], expected_g, "G weight at 255 should be {}", expected_g);
        assert_eq!(b_lut[255], expected_b, "B weight at 255 should be {}", expected_b);
    }

    // ========================================================================
    // Sepia Matrix Tests
    // ========================================================================

    #[test]
    fn test_sepia_matrix_identity() {
        // amt = 0.0 should give identity matrix
        let matrix = generate_sepia_matrix(0.0);

        // Check diagonal elements are 1.0
        assert!((matrix[0] - 1.0).abs() < 1e-6, "R->R should be 1.0, got {}", matrix[0]);
        assert!((matrix[6] - 1.0).abs() < 1e-6, "G->G should be 1.0, got {}", matrix[6]);
        assert!((matrix[12] - 1.0).abs() < 1e-6, "B->B should be 1.0, got {}", matrix[12]);
        assert!((matrix[18] - 1.0).abs() < 1e-6, "A->A should be 1.0, got {}", matrix[18]);

        // Check off-diagonal color elements are 0.0
        assert!((matrix[1]).abs() < 1e-6, "R->G should be 0.0");
        assert!((matrix[2]).abs() < 1e-6, "R->B should be 0.0");
        assert!((matrix[5]).abs() < 1e-6, "G->R should be 0.0");
        assert!((matrix[7]).abs() < 1e-6, "G->B should be 0.0");
        assert!((matrix[10]).abs() < 1e-6, "B->R should be 0.0");
        assert!((matrix[11]).abs() < 1e-6, "B->G should be 0.0");
    }

    #[test]
    fn test_sepia_matrix_full() {
        // amt = 1.0 should give full sepia coefficients
        let matrix = generate_sepia_matrix(1.0);

        // Sepia coefficients from CSS spec
        assert!((matrix[0] - 0.393).abs() < 1e-6, "Sepia R->R should be 0.393");
        assert!((matrix[1] - 0.769).abs() < 1e-6, "Sepia R->G should be 0.769");
        assert!((matrix[2] - 0.189).abs() < 1e-6, "Sepia R->B should be 0.189");

        assert!((matrix[5] - 0.349).abs() < 1e-6, "Sepia G->R should be 0.349");
        assert!((matrix[6] - 0.686).abs() < 1e-6, "Sepia G->G should be 0.686");
        assert!((matrix[7] - 0.168).abs() < 1e-6, "Sepia G->B should be 0.168");

        assert!((matrix[10] - 0.272).abs() < 1e-6, "Sepia B->R should be 0.272");
        assert!((matrix[11] - 0.534).abs() < 1e-6, "Sepia B->G should be 0.534");
        assert!((matrix[12] - 0.131).abs() < 1e-6, "Sepia B->B should be 0.131");
    }

    #[test]
    fn test_sepia_matrix_half() {
        // amt = 0.5 should interpolate halfway between identity and sepia
        let matrix = generate_sepia_matrix(0.5);

        // R->R: lerp(1.0, 0.393, 0.5) = 0.6965
        let expected_rr = 0.5 * 0.393 + 0.5;
        assert!(
            (matrix[0] - expected_rr).abs() < 1e-6,
            "Half sepia R->R should be {}, got {}",
            expected_rr, matrix[0]
        );

        // R->G: lerp(0.0, 0.769, 0.5) = 0.3845
        let expected_rg = 0.5 * 0.769;
        assert!(
            (matrix[1] - expected_rg).abs() < 1e-6,
            "Half sepia R->G should be {}, got {}",
            expected_rg, matrix[1]
        );
    }

    #[test]
    fn test_sepia_matrix_alpha_preserved() {
        // Alpha row should always be identity regardless of amount
        for &amt in &[0.0, 0.5, 1.0] {
            let matrix = generate_sepia_matrix(amt);
            assert!((matrix[15]).abs() < 1e-6, "A->R should be 0.0");
            assert!((matrix[16]).abs() < 1e-6, "A->G should be 0.0");
            assert!((matrix[17]).abs() < 1e-6, "A->B should be 0.0");
            assert!((matrix[18] - 1.0).abs() < 1e-6, "A->A should be 1.0");
            assert!((matrix[19]).abs() < 1e-6, "A offset should be 0.0");
        }
    }

    // ========================================================================
    // Saturate Matrix Tests
    // ========================================================================

    #[test]
    fn test_saturate_matrix_simd_vs_scalar() {
        for &amt in &[0.0, 0.5, 1.0, 1.5, 2.0] {
            let simd_matrix = generate_saturate_matrix_simd(amt);
            let scalar_matrix = generate_saturate_matrix_scalar(amt);

            for i in 0..20 {
                assert!(
                    (simd_matrix[i] - scalar_matrix[i]).abs() < 1e-6,
                    "Matrix mismatch at index {} for amt={}: simd={}, scalar={}",
                    i, amt, simd_matrix[i], scalar_matrix[i]
                );
            }
        }
    }

    #[test]
    fn test_saturate_matrix_identity() {
        // amt = 1.0 should give identity matrix
        let matrix = generate_saturate_matrix_simd(1.0);

        // Diagonal should be 1.0
        assert!((matrix[0] - 1.0).abs() < 1e-6, "R->R should be 1.0");
        assert!((matrix[6] - 1.0).abs() < 1e-6, "G->G should be 1.0");
        assert!((matrix[12] - 1.0).abs() < 1e-6, "B->B should be 1.0");
        assert!((matrix[18] - 1.0).abs() < 1e-6, "A->A should be 1.0");

        // Off-diagonal color elements should be 0.0
        assert!((matrix[1]).abs() < 1e-6, "G->R should be 0.0");
        assert!((matrix[2]).abs() < 1e-6, "B->R should be 0.0");
        assert!((matrix[5]).abs() < 1e-6, "R->G should be 0.0");
        assert!((matrix[7]).abs() < 1e-6, "B->G should be 0.0");
        assert!((matrix[10]).abs() < 1e-6, "R->B should be 0.0");
        assert!((matrix[11]).abs() < 1e-6, "G->B should be 0.0");
    }

    #[test]
    fn test_saturate_matrix_grayscale() {
        // amt = 0.0 should give grayscale matrix (all rows equal for RGB)
        let matrix = generate_saturate_matrix_simd(0.0);

        // Each row's RGB coefficients should equal luminance weights
        // Row 0 (Red output)
        assert!((matrix[0] - LUMA_R).abs() < 1e-6, "R->R should be LUMA_R");
        assert!((matrix[1] - LUMA_G).abs() < 1e-6, "G->R should be LUMA_G");
        assert!((matrix[2] - LUMA_B).abs() < 1e-6, "B->R should be LUMA_B");

        // Row 1 (Green output) - same coefficients
        assert!((matrix[5] - LUMA_R).abs() < 1e-6, "R->G should be LUMA_R");
        assert!((matrix[6] - LUMA_G).abs() < 1e-6, "G->G should be LUMA_G");
        assert!((matrix[7] - LUMA_B).abs() < 1e-6, "B->G should be LUMA_B");

        // Row 2 (Blue output) - same coefficients
        assert!((matrix[10] - LUMA_R).abs() < 1e-6, "R->B should be LUMA_R");
        assert!((matrix[11] - LUMA_G).abs() < 1e-6, "G->B should be LUMA_G");
        assert!((matrix[12] - LUMA_B).abs() < 1e-6, "B->B should be LUMA_B");
    }

    #[test]
    fn test_saturate_matrix_oversaturated() {
        // amt > 1.0 should oversaturate (diagonal > 1, off-diagonal negative)
        let matrix = generate_saturate_matrix_simd(2.0);

        // Diagonal elements should be > 1.0
        // R->R = LUMA_R * (1-2) + 2 = LUMA_R * -1 + 2 = 2 - LUMA_R = ~1.787
        let expected_diag_r = LUMA_R * (1.0 - 2.0) + 2.0;
        assert!(
            (matrix[0] - expected_diag_r).abs() < 1e-6,
            "Oversaturated R->R should be {}, got {}",
            expected_diag_r, matrix[0]
        );
        assert!(matrix[0] > 1.0, "Oversaturated diagonal should be > 1.0");

        // Off-diagonal should be negative
        // G->R = LUMA_G * (1-2) = LUMA_G * -1 = ~-0.715
        let expected_off_diag = LUMA_G * (1.0 - 2.0);
        assert!(
            (matrix[1] - expected_off_diag).abs() < 1e-6,
            "Oversaturated G->R should be {}, got {}",
            expected_off_diag, matrix[1]
        );
        assert!(matrix[1] < 0.0, "Oversaturated off-diagonal should be negative");
    }

    #[test]
    fn test_saturate_matrix_row_sum() {
        // For any saturation, each row's RGB coefficients should sum to 1.0
        // This preserves overall brightness
        for &amt in &[0.0, 0.5, 1.0, 1.5, 2.0] {
            let matrix = generate_saturate_matrix_simd(amt);

            let row0_sum = matrix[0] + matrix[1] + matrix[2];
            let row1_sum = matrix[5] + matrix[6] + matrix[7];
            let row2_sum = matrix[10] + matrix[11] + matrix[12];

            assert!(
                (row0_sum - 1.0).abs() < 1e-6,
                "Row 0 sum should be 1.0 for amt={}, got {}",
                amt, row0_sum
            );
            assert!(
                (row1_sum - 1.0).abs() < 1e-6,
                "Row 1 sum should be 1.0 for amt={}, got {}",
                amt, row1_sum
            );
            assert!(
                (row2_sum - 1.0).abs() < 1e-6,
                "Row 2 sum should be 1.0 for amt={}, got {}",
                amt, row2_sum
            );
        }
    }

    #[test]
    fn test_saturate_matrix_alpha_preserved() {
        // Alpha row should always be identity regardless of amount
        for &amt in &[0.0, 0.5, 1.0, 2.0] {
            let matrix = generate_saturate_matrix_simd(amt);
            assert!((matrix[15]).abs() < 1e-6, "A->R should be 0.0");
            assert!((matrix[16]).abs() < 1e-6, "A->G should be 0.0");
            assert!((matrix[17]).abs() < 1e-6, "A->B should be 0.0");
            assert!((matrix[18] - 1.0).abs() < 1e-6, "A->A should be 1.0");
            assert!((matrix[19]).abs() < 1e-6, "A offset should be 0.0");
        }
    }
}
