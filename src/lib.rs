/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Harbor - Local Desktop App Framework
//!
//! Harbor enables building desktop applications with web frontends that connect
//! to local backend servers (gunicorn, nginx, Flask, etc.) over Unix Domain
//! Sockets (Linux/macOS) or Named Pipes (Windows).
//!
//! # Overview
//!
//! Harbor provides:
//! - Configuration-based app definition (TOML)
//! - Automatic backend server lifecycle management
//! - Servo-powered web view for the frontend
//! - Transport abstraction via Rigging library
//!
//! # Example
//!
//! ```toml
//! # app.toml
//! [app]
//! name = "My App"
//! version = "1.0.0"
//!
//! [backend]
//! command = "gunicorn"
//! args = ["--bind", "unix:/tmp/myapp.sock", "app:create_app()"]
//! socket = "/tmp/myapp.sock"
//!
//! [frontend]
//! url = "http::unix///tmp/myapp.sock/"
//! width = 1200
//! height = 800
//! ```
//!
//! # Platform Support
//!
//! - **Linux/macOS**: Unix Domain Sockets
//! - **Windows**: Named Pipes (planned)

pub mod app;
pub mod backend;
pub mod config;
pub mod url;

pub use app::HarborApp;
pub use config::HarborConfig;
pub use url::{require_harbor_url, HarborUrlError};

// Re-export browser types from Rigging's stable embedding API
// This provides a consistent interface and isolates Harbor from Servo internals
pub use rigging::embed::{BrowserBuilder, BrowserConfig, BrowserEvent, EmbedError as BrowserError};

// Re-export Rigging's parser so callers keep the same host and path parse.
pub use rigging::ParsedUrl;

// Re-export transport types (servo feature only)
#[cfg(feature = "servo")]
pub use rigging::embed::{ComposedConfig, Transport};

/// Restrict a browser config to Harbor's local transports.
///
/// Unix is loaded. TCP, Tor, file, UDP, and WebRTC stay off. Named pipes stay
/// unloaded until Rigging's pipe egress can open a connection.
#[cfg(feature = "servo")]
pub fn harbor_browser_config(config: BrowserConfig) -> Result<BrowserConfig, BrowserError> {
    require_harbor_url(&config.url).map_err(|error| BrowserError::InvalidUrl(error.to_string()))?;
    Ok(config.unix_only())
}

/// Run the browser with the given configuration
///
/// This is a convenience wrapper around Rigging's BrowserBuilder. Harbor
/// validates the URL and asks Rigging for Unix-only policy before Servo starts.
pub fn run_browser(
    config: BrowserConfig,
    event_callback: Option<Box<dyn Fn(BrowserEvent) + Send + 'static>>,
) -> Result<(), BrowserError> {
    #[cfg(feature = "servo")]
    let config = harbor_browser_config(config)?;
    #[cfg(not(feature = "servo"))]
    {
        require_harbor_url(&config.url)
            .map_err(|error| BrowserError::InvalidUrl(error.to_string()))?;
    }

    let mut builder = BrowserBuilder::new().config(config);

    if let Some(callback) = event_callback {
        builder = builder.on_event(callback);
    }

    builder.run()
}

/// Check if browser support is available
///
/// Returns true if Servo browser engine is available.
pub fn is_browser_available() -> bool {
    rigging::embed::is_browser_available()
}
