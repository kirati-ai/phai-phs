//! `phai-tls`: TLS 1.3 (RFC 8446), the asking side, written from the specification on
//! phai-crypto's pieces; X.509 certificate chains (RFC 5280) checked against the machine's roots
//! and the server's name (RFC 6125). Phai's own way to `https://`: phs's curl_* and
//! stream_socket_*, and later Phai Browser and Phai OS (docs/convert-blueprint.md 5).
//!
//! ```no_run
//! use std::io::{Read, Write};
//! let tcp = std::net::TcpStream::connect("example.com:443").unwrap();
//! let mut s = phai_tls::connect(tcp, "example.com", &phai_tls::Config::default()).unwrap();
//! s.write_all(b"GET / HTTP/1.1\r\nHost: example.com\r\nConnection: close\r\n\r\n").unwrap();
//! let mut page = Vec::new();
//! s.read_to_end(&mut page).unwrap();
//! ```

pub mod client;
pub mod der;
pub mod revoke;
pub mod roots;
pub mod x509;

pub use client::{connect, Config, Stream, Suite};
pub use revoke::Revocation;

#[cfg(test)]
mod tests;
