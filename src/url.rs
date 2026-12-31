/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Harbor frontend URL policy.
//!
//! Harbor allows HTTP and HTTPS on a Unix socket or named pipe. TCP, Tor, UDP,
//! IP, file, and public URLs are refused. Parsing stays in Rigging: a Unix or
//! pipe URL keeps the usual host and path parse, and `scheme::unix///path`
//! means the host is absent.

use rigging::ParsedUrl;
use thiserror::Error;

/// Why Harbor refused a frontend URL.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum HarborUrlError {
    #[error("Harbor refused URL {url}: {reason}")]
    Refused { url: String, reason: String },
}

/// Parse `url` with Rigging and accept only Harbor's local transports.
pub fn require_harbor_url(url: &str) -> Result<ParsedUrl, HarborUrlError> {
    let parsed = ParsedUrl::parse(url).map_err(|error| HarborUrlError::Refused {
        url: url.to_string(),
        reason: error.to_string(),
    })?;

    if !matches!(parsed.scheme.as_str(), "http" | "https") {
        return Err(refuse(
            url,
            format!(
                "scheme {} is not HTTP or HTTPS on a local transport",
                parsed.scheme
            ),
        ));
    }

    match parsed.egress.as_deref() {
        Some("unix") | Some("pipe") => Ok(parsed),
        Some(egress) => Err(refuse(url, format!("{egress} is not a Harbor transport"))),
        None => Err(refuse(
            url,
            "public and IP URLs are refused; use http::unix or http::pipe",
        )),
    }
}

fn refuse(url: &str, reason: impl Into<String>) -> HarborUrlError {
    HarborUrlError::Refused {
        url: url.to_string(),
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_absolute_url_keeps_absent_host_and_full_path() {
        let parsed = require_harbor_url("http::unix///tmp/app.sock/api/v1").unwrap();
        assert_eq!(parsed.scheme, "http");
        assert_eq!(parsed.egress.as_deref(), Some("unix"));
        assert_eq!(parsed.host, None);
        assert_eq!(parsed.path, "/tmp/app.sock/api/v1");
    }

    #[test]
    fn unix_url_keeps_usual_host_and_path_parse() {
        let parsed = require_harbor_url("http::unix//run/app.sock/api/v1").unwrap();
        assert_eq!(parsed.host.as_deref(), Some("run"));
        assert_eq!(parsed.path, "/app.sock/api/v1");
    }

    #[test]
    fn https_on_unix_and_pipe_are_allowed() {
        require_harbor_url("https::unix///tmp/app.sock/").unwrap();
        require_harbor_url("https::pipe//myapp/api").unwrap();
        require_harbor_url("http::pipe//myapp/").unwrap();
    }

    #[test]
    fn public_https_is_refused() {
        let error = require_harbor_url("https://example.com/").unwrap_err();
        assert!(error.to_string().contains("https://example.com/"));
    }

    #[test]
    fn tcp_tor_udp_file_and_ip_are_refused() {
        for url in [
            "http://localhost/",
            "http://127.0.0.1:8000/",
            "https::tcp//example.com/",
            "https::tor//example.com/",
            "https::udp//example.com/",
            "tor://example.com/",
            "file:///tmp/index.html",
            "http::unix+ssh//bastion.example/var/run/app.sock",
        ] {
            assert!(require_harbor_url(url).is_err(), "{url} should be refused");
        }
    }
}
