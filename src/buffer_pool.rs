//! Thread-local buffer pool for pixel data to avoid repeated allocations.
//!
//! This module provides a simple thread-local buffer pool that reuses `Vec<u8>`
//! allocations for pixel buffers. The primary benefit is reducing allocation
//! overhead when the same buffer sizes are requested repeatedly.
//!
//! # Usage
//!
//! For internal temporary buffers that are not returned to callers:
//! ```ignore
//! use skia_graphics_rs::buffer_pool::PooledBuffer;
//!
//! let mut buffer = PooledBuffer::new(size);
//! // Use buffer.as_mut_slice() for Skia operations
//! // Buffer automatically returns to pool when dropped
//! ```
//!
//! For buffers that must be returned to callers:
//! ```ignore
//! use skia_graphics_rs::buffer_pool::{acquire_buffer, release_buffer};
//!
//! // Library code
//! let pixels = acquire_buffer(size);
//! // ... fill with pixel data ...
//! return pixels; // Caller gets ownership
//!
//! // Caller code (for maximum benefit)
//! let pixels = image.pixels(...);
//! // ... use pixels ...
//! release_buffer(pixels); // Return to pool for reuse
//! ```
//!
//! # Performance Notes
//!
//! - The pool is thread-local, avoiding synchronization overhead
//! - Buffers are categorized by size (small/medium/large) for efficient matching
//! - A limited number of buffers are kept per size category to bound memory usage
//! - When a buffer is reused, `resize()` still zero-fills, but allocation is avoided

use std::cell::RefCell;

// Thread-local buffer pool instance - avoids synchronization overhead
thread_local! {
    static BUFFER_POOL: RefCell<BufferPool> = RefCell::new(BufferPool::new());
}

struct BufferPool {
    /// Small buffers (up to 256KB) - common for small images
    small: Vec<Vec<u8>>,
    /// Medium buffers (256KB - 4MB) - typical canvas sizes
    medium: Vec<Vec<u8>>,
    /// Large buffers (4MB+) - large canvases
    large: Vec<Vec<u8>>,
}

impl BufferPool {
    /// 256KB threshold for small buffers
    const SMALL_THRESHOLD: usize = 256 * 1024;
    /// 4MB threshold for medium buffers
    const MEDIUM_THRESHOLD: usize = 4 * 1024 * 1024;
    /// Maximum pooled buffers per size class to bound memory usage
    const MAX_POOLED_PER_SIZE: usize = 4;

    #[inline]
    fn new() -> Self {
        Self {
            small: Vec::new(),
            medium: Vec::new(),
            large: Vec::new(),
        }
    }

    fn acquire(&mut self, size: usize) -> Vec<u8> {
        let pool = self.get_pool_for_size(size);

        // Find a buffer with sufficient capacity
        if let Some(idx) = pool.iter().position(|b| b.capacity() >= size) {
            let mut buf = pool.swap_remove(idx);
            buf.clear(); // Reset length to 0, keeps capacity
            buf.resize(size, 0); // Extends to requested size
            buf
        } else {
            // No suitable buffer, allocate new
            vec![0u8; size]
        }
    }

    fn release(&mut self, buf: Vec<u8>) {
        let cap = buf.capacity();
        let pool = self.get_pool_for_capacity(cap);

        // Only keep a limited number of buffers per size class
        if pool.len() < Self::MAX_POOLED_PER_SIZE {
            pool.push(buf);
        }
        // else: drop the buffer (Vec handles deallocation)
    }

    #[inline]
    fn get_pool_for_size(&mut self, size: usize) -> &mut Vec<Vec<u8>> {
        if size <= Self::SMALL_THRESHOLD {
            &mut self.small
        } else if size <= Self::MEDIUM_THRESHOLD {
            &mut self.medium
        } else {
            &mut self.large
        }
    }

    #[inline]
    fn get_pool_for_capacity(&mut self, capacity: usize) -> &mut Vec<Vec<u8>> {
        if capacity <= Self::SMALL_THRESHOLD {
            &mut self.small
        } else if capacity <= Self::MEDIUM_THRESHOLD {
            &mut self.medium
        } else {
            &mut self.large
        }
    }
}

/// Acquire a buffer of at least `size` bytes from the thread-local pool.
///
/// If a suitable buffer exists in the pool, it will be reused (avoiding allocation).
/// Otherwise, a new buffer is allocated.
///
/// # Arguments
///
/// * `size` - The required buffer size in bytes
///
/// # Returns
///
/// A `Vec<u8>` with length equal to `size`, zero-initialized.
#[inline]
pub fn acquire_buffer(size: usize) -> Vec<u8> {
    BUFFER_POOL.with(|pool| pool.borrow_mut().acquire(size))
}

/// Return a buffer to the thread-local pool for reuse.
///
/// Callers should call this when they're done with a buffer obtained from
/// `acquire_buffer` or from library methods that return pixel data.
///
/// # Arguments
///
/// * `buf` - The buffer to return to the pool
///
/// # Notes
///
/// - Buffers that exceed the pool's capacity limit will be dropped
/// - Calling this is optional but improves performance for repeated operations
#[inline]
pub fn release_buffer(buf: Vec<u8>) {
    BUFFER_POOL.with(|pool| pool.borrow_mut().release(buf))
}

/// RAII guard that returns buffer to pool on drop.
///
/// Use this for temporary internal buffers that should be automatically
/// returned to the pool when they go out of scope.
///
/// # Example
///
/// ```ignore
/// let mut buffer = PooledBuffer::new(1024);
/// // Use buffer via Deref/DerefMut traits
/// surface.read_pixels(&info, &mut buffer, ...);
/// // Buffer automatically returned to pool when `buffer` goes out of scope
/// ```
pub struct PooledBuffer {
    buffer: Option<Vec<u8>>,
}

impl PooledBuffer {
    /// Create a new pooled buffer of the specified size.
    #[inline]
    pub fn new(size: usize) -> Self {
        Self {
            buffer: Some(acquire_buffer(size)),
        }
    }

    /// Get a mutable slice to the buffer contents.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        self.buffer.as_mut().expect("buffer already taken").as_mut_slice()
    }

    /// Take ownership of the buffer, preventing it from returning to the pool.
    ///
    /// Use this when you need to return the buffer to a caller.
    /// After calling this, the `PooledBuffer` will not return the buffer
    /// to the pool on drop.
    #[inline]
    pub fn take(mut self) -> Vec<u8> {
        self.buffer.take().expect("buffer already taken")
    }

    /// Get the length of the buffer.
    #[inline]
    pub fn len(&self) -> usize {
        self.buffer.as_ref().map(|b| b.len()).unwrap_or(0)
    }

    /// Check if the buffer is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Drop for PooledBuffer {
    fn drop(&mut self) {
        if let Some(buf) = self.buffer.take() {
            release_buffer(buf);
        }
    }
}

impl std::ops::Deref for PooledBuffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.buffer.as_ref().expect("buffer already taken")
    }
}

impl std::ops::DerefMut for PooledBuffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        self.buffer.as_mut().expect("buffer already taken")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_acquire_release() {
        // Acquire a buffer
        let buf = acquire_buffer(1024);
        assert_eq!(buf.len(), 1024);
        assert!(buf.iter().all(|&b| b == 0));

        // Release it
        release_buffer(buf);

        // Acquire again - should reuse from pool
        let buf2 = acquire_buffer(512);
        assert_eq!(buf2.len(), 512);
        // Capacity should be >= 1024 from the first allocation
        assert!(buf2.capacity() >= 1024);

        release_buffer(buf2);
    }

    #[test]
    fn test_pooled_buffer_raii() {
        {
            let mut buffer = PooledBuffer::new(2048);
            assert_eq!(buffer.len(), 2048);
            buffer[0] = 42;
            assert_eq!(buffer[0], 42);
            // buffer dropped here, returned to pool
        }

        // Acquire from pool - should get the same buffer back
        let buf = acquire_buffer(1024);
        assert!(buf.capacity() >= 2048);
        release_buffer(buf);
    }

    #[test]
    fn test_pooled_buffer_take() {
        let buffer = PooledBuffer::new(1024);
        let vec = buffer.take();
        assert_eq!(vec.len(), 1024);
        // vec is now owned by us, not returned to pool
    }

    #[test]
    fn test_size_categories() {
        // Small buffer
        let small = acquire_buffer(100 * 1024); // 100KB
        release_buffer(small);

        // Medium buffer
        let medium = acquire_buffer(1024 * 1024); // 1MB
        release_buffer(medium);

        // Large buffer
        let large = acquire_buffer(8 * 1024 * 1024); // 8MB
        release_buffer(large);

        // Verify each category reuses correctly
        let small2 = acquire_buffer(50 * 1024);
        assert!(small2.capacity() >= 100 * 1024);
        release_buffer(small2);

        let medium2 = acquire_buffer(500 * 1024);
        assert!(medium2.capacity() >= 1024 * 1024);
        release_buffer(medium2);

        let large2 = acquire_buffer(5 * 1024 * 1024);
        assert!(large2.capacity() >= 8 * 1024 * 1024);
        release_buffer(large2);
    }

    #[test]
    fn test_pool_capacity_limit() {
        // Release more buffers than the pool limit
        for _ in 0..10 {
            let buf = acquire_buffer(1024);
            release_buffer(buf);
        }

        // Pool should only keep MAX_POOLED_PER_SIZE (4) buffers
        // This is hard to test directly, but we can verify the pool
        // doesn't grow unbounded by checking memory usage doesn't explode
    }
}
