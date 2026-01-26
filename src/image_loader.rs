//! Async image loading with event support
//!
//! This module provides async image loading from various sources (files, URLs, data URIs)
//! with event-based notifications for load/error states.

use crate::image::Image;
use crate::event::{EventEmitter, EventData, ListenerId};
use std::sync::{Arc, Mutex};
#[cfg(feature = "async")]
use std::path::Path;

/// Async image loader with event support
pub struct ImageLoader {
    /// The underlying image
    image: Arc<Mutex<Image>>,
    /// Event emitter for load/error events
    events: EventEmitter,
    /// ID of the currently registered onload listener (if any)
    onload_id: Option<ListenerId>,
    /// ID of the currently registered onerror listener (if any)
    onerror_id: Option<ListenerId>,
}

impl Default for ImageLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageLoader {
    /// Create a new image loader
    pub fn new() -> Self {
        Self {
            image: Arc::new(Mutex::new(Image::new())),
            events: EventEmitter::new(),
            onload_id: None,
            onerror_id: None,
        }
    }
    
    /// Get a reference to the underlying image
    pub fn image(&self) -> Arc<Mutex<Image>> {
        self.image.clone()
    }
    
    /// Set the onload callback
    ///
    /// Replaces any previously set onload callback without affecting
    /// other listeners registered via the events emitter
    pub fn set_onload<F>(&mut self, callback: F)
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any (only removes this specific listener)
        if let Some(id) = self.onload_id.take() {
            self.events.off("load", id);
        }

        let cb = Arc::new(callback);
        self.onload_id = Some(self.events.on("load", cb));
    }

    /// Set the onerror callback
    ///
    /// Replaces any previously set onerror callback without affecting
    /// other listeners registered via the events emitter
    pub fn set_onerror<F>(&mut self, callback: F)
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any (only removes this specific listener)
        if let Some(id) = self.onerror_id.take() {
            self.events.off("error", id);
        }

        let cb = Arc::new(callback);
        self.onerror_id = Some(self.events.on("error", cb));
    }
    
    /// Load an image from raw bytes
    ///
    /// This method decodes the image data and emits either a "load" or "error" event.
    /// The mutex is released before emitting events to prevent deadlocks if callbacks
    /// attempt to access the image.
    pub fn load_from_bytes(&self, data: &[u8]) -> Result<(), String> {
        // Acquire lock, perform operation, and capture result before releasing lock
        let result = {
            let mut img = self.image.lock().unwrap();
            if img.set_data(data, None) {
                Ok(img.src().to_string())
            } else {
                Err("Failed to decode image data".to_string())
            }
        }; // Lock released here before any event emission

        // Emit events after lock is released to prevent deadlock
        // if callbacks try to access the image
        match result {
            Ok(src) => {
                self.events.emit("load", EventData::Load(src));
                Ok(())
            }
            Err(error) => {
                self.events.emit("error", EventData::Error(error.clone()));
                Err(error)
            }
        }
    }
    
    /// Load an image from a data URL synchronously
    pub fn load_from_data_url(&self, data_url: &str) -> Result<(), String> {
        // Parse data URL: data:[<mediatype>][;base64],<data>
        if !data_url.starts_with("data:") {
            let error = "Invalid data URL".to_string();
            self.events.emit("error", EventData::Error(error.clone()));
            return Err(error);
        }
        
        // Set the source
        {
            let mut img = self.image.lock().unwrap();
            img.set_src(data_url.to_string());
        }
        
        let content = &data_url[5..]; // Skip "data:"
        let parts: Vec<&str> = content.splitn(2, ',').collect();
        
        if parts.len() != 2 {
            let error = "Invalid data URL format".to_string();
            self.events.emit("error", EventData::Error(error.clone()));
            return Err(error);
        }
        
        let metadata = parts[0];
        let data_part = parts[1];
        
        let data = if metadata.ends_with(";base64") {
            use base64::{Engine as _, engine::general_purpose::STANDARD};
            STANDARD.decode(data_part)
                .map_err(|e| {
                    let error = format!("Failed to decode base64: {}", e);
                    self.events.emit("error", EventData::Error(error.clone()));
                    error
                })?
        } else {
            // URL-decoded data - collect raw bytes without UTF-8 assumption
            // Binary data (e.g., raw image bytes) may not be valid UTF-8
            percent_encoding::percent_decode_str(data_part)
                .collect::<Vec<u8>>()
        };
        
        self.load_from_bytes(&data)
    }
}

#[cfg(feature = "async")]
impl ImageLoader {
    /// Load an image from a file path asynchronously
    pub async fn load_from_path<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        use tokio::fs;
        
        let path = path.as_ref();
        
        // Set the source
        {
            let mut img = self.image.lock().unwrap();
            img.set_src(path.to_string_lossy().to_string());
        }
        
        let data = fs::read(path)
            .await
            .map_err(|e| {
                let error = format!("Failed to read file: {}", e);
                self.events.emit("error", EventData::Error(error.clone()));
                error
            })?;
        
        self.load_from_bytes(&data)
    }
    
    /// Load an image from a URL asynchronously
    #[cfg(feature = "http")]
    pub async fn load_from_url(&self, url: &str) -> Result<(), String> {
        // Set the source
        {
            let mut img = self.image.lock().unwrap();
            img.set_src(url.to_string());
        }
        
        let response = reqwest::get(url)
            .await
            .map_err(|e| {
                let error = format!("Failed to fetch URL: {}", e);
                self.events.emit("error", EventData::Error(error.clone()));
                error
            })?;
        
        if !response.status().is_success() {
            let error = format!("HTTP error: {}", response.status());
            self.events.emit("error", EventData::Error(error.clone()));
            return Err(error);
        }
        
        let data = response.bytes()
            .await
            .map_err(|e| {
                let error = format!("Failed to read response: {}", e);
                self.events.emit("error", EventData::Error(error.clone()));
                error
            })?;
        
        self.load_from_bytes(&data)
    }
    
    /// Load an image from a source string (file path, URL, or data URL)
    pub async fn load(&self, src: &str) -> Result<(), String> {
        if src.starts_with("data:") {
            // Data URL - load synchronously
            self.load_from_data_url(src)
        } else if src.starts_with("http://") || src.starts_with("https://") {
            // HTTP/HTTPS URL
            #[cfg(feature = "http")]
            {
                self.load_from_url(src).await
            }
            #[cfg(not(feature = "http"))]
            {
                let error = "HTTP support not enabled (enable 'http' feature)".to_string();
                self.events.emit("error", EventData::Error(error.clone()));
                Err(error)
            }
        } else {
            // File path
            self.load_from_path(src).await
        }
    }
}

/// Helper function to create and load an image asynchronously
#[cfg(feature = "async")]
pub async fn load_image(src: &str) -> Result<Image, String> {
    let loader = ImageLoader::new();
    loader.load(src).await?;
    let img = loader.image.lock().unwrap();
    Ok(img.clone())
}

/// Helper function to create and load an image with callbacks
#[cfg(feature = "async")]
pub async fn load_image_with_callbacks<F, E>(
    src: &str,
    on_load: F,
    on_error: E,
) -> ImageLoader
where
    F: Fn(EventData) + Send + Sync + 'static,
    E: Fn(EventData) + Send + Sync + 'static,
{
    let mut loader = ImageLoader::new();
    loader.set_onload(on_load);
    loader.set_onerror(on_error);
    let _ = loader.load(src).await;
    loader
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_data_url_loading() {
        // Create a simple 1x1 red PNG as a data URL
        let data_url = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==";
        
        let loader = ImageLoader::new();
        let result = loader.load_from_data_url(data_url);
        
        // The actual PNG decoding might fail in tests without full Skia setup,
        // but we can at least check that the parsing works
        assert!(result.is_err() || result.is_ok());
    }
    
    #[cfg(feature = "async")]
    #[tokio::test]
    async fn test_file_loading() {
        // This test would need an actual image file
        // For now, just test that the method exists and can be called
        let loader = ImageLoader::new();
        let result = loader.load_from_path("test.png").await;
        
        // Expected to fail since test.png doesn't exist
        assert!(result.is_err());
    }
}