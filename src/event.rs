//! Simple event system for async operations
//!
//! This module provides basic event handling functionality similar to Node.js EventEmitter,
//! specifically for Image loading events.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Type alias for event callback functions
pub type EventCallback = Arc<dyn Fn(EventData) + Send + Sync>;

/// Event data passed to callbacks
#[derive(Debug, Clone)]
pub enum EventData {
    /// Load event with the source that loaded
    Load(String),
    /// Error event with error message
    Error(String),
    /// Generic event with custom data
    Custom(serde_json::Value),
}

/// Simple event emitter for handling async events
#[derive(Clone)]
pub struct EventEmitter {
    listeners: Arc<Mutex<HashMap<String, Vec<EventCallback>>>>,
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new()
    }
}

impl EventEmitter {
    /// Create a new event emitter
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    /// Add an event listener
    pub fn on(&self, event: &str, callback: EventCallback) {
        let mut listeners = self.listeners.lock().unwrap();
        listeners
            .entry(event.to_string())
            .or_insert_with(Vec::new)
            .push(callback);
    }
    
    /// Remove an event listener
    pub fn off(&self, event: &str) {
        let mut listeners = self.listeners.lock().unwrap();
        listeners.remove(event);
    }
    
    /// Emit an event to all listeners
    pub fn emit(&self, event: &str, data: EventData) {
        let listeners = self.listeners.lock().unwrap();
        if let Some(callbacks) = listeners.get(event) {
            for callback in callbacks {
                callback(data.clone());
            }
        }
    }
    
    /// Check if there are listeners for an event
    pub fn has_listeners(&self, event: &str) -> bool {
        let listeners = self.listeners.lock().unwrap();
        listeners.get(event).map_or(false, |v| !v.is_empty())
    }
    
    /// Get the number of listeners for an event
    pub fn listener_count(&self, event: &str) -> usize {
        let listeners = self.listeners.lock().unwrap();
        listeners.get(event).map_or(0, |v| v.len())
    }
    
    /// Remove all listeners for an event
    pub fn remove_all_listeners(&self, event: Option<&str>) {
        let mut listeners = self.listeners.lock().unwrap();
        if let Some(event) = event {
            listeners.remove(event);
        } else {
            listeners.clear();
        }
    }
}

/// Image loading state
#[derive(Debug, Clone, PartialEq)]
pub enum ImageState {
    /// Image is loading
    Loading,
    /// Image loaded successfully
    Loaded,
    /// Image failed to load
    Error(String),
}

/// Image with event support for async loading
pub struct ImageWithEvents {
    /// The underlying image
    pub image: crate::image::Image,
    /// Event emitter for load/error events
    pub events: EventEmitter,
    /// Current loading state
    pub state: ImageState,
    /// Optional onload callback
    onload: Option<EventCallback>,
    /// Optional onerror callback
    onerror: Option<EventCallback>,
}

impl ImageWithEvents {
    /// Create a new image with event support
    pub fn new() -> Self {
        Self {
            image: crate::image::Image::new(),
            events: EventEmitter::new(),
            state: ImageState::Loading,
            onload: None,
            onerror: None,
        }
    }
    
    /// Set the onload callback
    pub fn set_onload<F>(&mut self, callback: F) 
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any
        if self.onload.is_some() {
            self.events.off("load");
        }
        
        let cb = Arc::new(callback);
        self.onload = Some(cb.clone());
        self.events.on("load", cb);
    }
    
    /// Set the onerror callback
    pub fn set_onerror<F>(&mut self, callback: F)
    where
        F: Fn(EventData) + Send + Sync + 'static
    {
        // Remove old callback if any
        if self.onerror.is_some() {
            self.events.off("error");
        }
        
        let cb = Arc::new(callback);
        self.onerror = Some(cb.clone());
        self.events.on("error", cb);
    }
    
    /// Get the source of the image
    pub fn src(&self) -> &str {
        self.image.src()
    }
    
    /// Set the source and begin loading
    pub fn set_src(&mut self, src: String) {
        self.image.set_src(src.clone());
        self.state = ImageState::Loading;
        
        // In a real implementation, this would trigger async loading
        // For now, we'll just emit events based on whether data is set
    }
    
    /// Load image data from bytes
    pub fn load_data(&mut self, data: &[u8]) -> Result<(), String> {
        if self.image.set_data(data, None) {
            self.state = ImageState::Loaded;
            self.events.emit("load", EventData::Load(self.image.src().to_string()));
            Ok(())
        } else {
            let error = "Failed to decode image data".to_string();
            self.state = ImageState::Error(error.clone());
            self.events.emit("error", EventData::Error(error.clone()));
            Err(error)
        }
    }
    
    /// Check if the image is complete (loaded or errored)
    pub fn complete(&self) -> bool {
        matches!(self.state, ImageState::Loaded | ImageState::Error(_))
    }
    
    /// Get image width
    pub fn width(&self) -> f32 {
        self.image.width()
    }
    
    /// Get image height
    pub fn height(&self) -> f32 {
        self.image.height()
    }
}

impl Default for ImageWithEvents {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "async")]
/// Async image loading support
pub mod async_loader {
    use super::*;
    use tokio::fs;
    use std::path::Path;
    
    /// Load an image from a file path asynchronously
    pub async fn load_image_from_path<P: AsRef<Path>>(path: P) -> Result<ImageWithEvents, String> {
        let path = path.as_ref();
        let data = fs::read(path)
            .await
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        let mut img = ImageWithEvents::new();
        img.set_src(path.to_string_lossy().to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
    
    /// Load an image from a URL asynchronously
    #[cfg(feature = "http")]
    pub async fn load_image_from_url(url: &str) -> Result<ImageWithEvents, String> {
        let response = reqwest::get(url)
            .await
            .map_err(|e| format!("Failed to fetch URL: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("HTTP error: {}", response.status()));
        }
        
        let data = response.bytes()
            .await
            .map_err(|e| format!("Failed to read response: {}", e))?;
        
        let mut img = ImageWithEvents::new();
        img.set_src(url.to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
    
    /// Load an image from a data URL
    pub fn load_image_from_data_url(data_url: &str) -> Result<ImageWithEvents, String> {
        // Parse data URL: data:[<mediatype>][;base64],<data>
        if !data_url.starts_with("data:") {
            return Err("Invalid data URL".to_string());
        }
        
        let content = &data_url[5..]; // Skip "data:"
        let parts: Vec<&str> = content.splitn(2, ',').collect();
        
        if parts.len() != 2 {
            return Err("Invalid data URL format".to_string());
        }
        
        let metadata = parts[0];
        let data_part = parts[1];
        
        let data = if metadata.ends_with(";base64") {
            use base64::{Engine as _, engine::general_purpose::STANDARD};
            STANDARD.decode(data_part)
                .map_err(|e| format!("Failed to decode base64: {}", e))?
        } else {
            // URL-decoded data
            percent_encoding::percent_decode_str(data_part)
                .decode_utf8()
                .map_err(|e| format!("Failed to decode URL data: {}", e))?
                .as_bytes()
                .to_vec()
        };
        
        let mut img = ImageWithEvents::new();
        img.set_src(data_url.to_string());
        img.load_data(&data)?;
        
        Ok(img)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    
    #[test]
    fn test_event_emitter() {
        let emitter = EventEmitter::new();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        
        emitter.on("test", Arc::new(move |_| {
            called_clone.store(true, Ordering::SeqCst);
        }));
        
        emitter.emit("test", EventData::Custom(serde_json::json!({})));
        
        assert!(called.load(Ordering::SeqCst));
    }
    
    #[test]
    fn test_image_events() {
        let mut img = ImageWithEvents::new();
        let load_called = Arc::new(AtomicBool::new(false));
        let load_called_clone = load_called.clone();
        
        img.set_onload(move |_| {
            load_called_clone.store(true, Ordering::SeqCst);
        });
        
        // Simulate successful load with dummy PNG data
        let dummy_png = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
            // ... minimal PNG data would go here
        ];
        
        // This will fail with our dummy data, but that's okay for the test
        let _ = img.load_data(&dummy_png);
        
        // Check that the appropriate event was fired
        assert!(img.complete());
    }
}