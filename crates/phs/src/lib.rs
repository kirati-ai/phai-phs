//! ภาษาไผ่ · PHS: Rust on the web the way PHP is - one `.phs` file a page, HTML with
//! `<?= ?>` and `<?phs ?>`, compiled to Rust and served by Phai's own HTTP server.
//!
//! This crate is what a site runs on: escaping by place ([`esc`]), pages sent as they are made
//! ([`Out`]), requests and replies ([`Request`], [`Reply`]), the routes ([`route`]), the files of
//! `public/` ([`files`]) and the server ([`server`]). The compiler is `phs-compile`; the spec is
//! `docs/phs.md`.

#![forbid(unsafe_code)]

/// musl's own allocator holds one lock for every thread; a site built for musl takes Phai's,
/// which keeps small blocks in shards (crates/phai-alloc). Elsewhere the system's is kept.
#[cfg(all(target_os = "linux", target_env = "musl"))]
#[global_allocator]
static ALLOC: phai_alloc::Shards = phai_alloc::Shards;

pub mod build;
pub mod esc;
pub mod fastcgi;
pub mod files;
pub mod guard;
pub mod lang;
pub mod log;
pub mod out;
pub mod php;
pub mod request;
pub mod route;
pub mod secure;
pub mod server;
pub mod thai;
pub mod upload;
pub mod wall;
pub mod web_app;

pub use build::Build;
pub use esc::ToJson;
pub use out::{render_html, Html, IsHtml, MemoryWire, Out, Wire};
pub use request::{not_found, Body, Error, FieldError, FromField, FromForm, Login, NotFound, Reply, Request, Result};
pub use route::{Route, Seg};
pub use server::{run, run_php, serve, Answer, Config, Server, Site};
pub use thai::{baht, money, t, MoneyText, thai_date, thai_date_of, thai_date_short, thai_digits};
pub use upload::Upload;

/// What every page and its `.rs` see (docs/phs.md 4).
pub mod prelude {
    pub use crate::{baht, money, not_found, phs_put, phs_put_url, t, thai_date, thai_date_of, thai_date_short, thai_digits};
    pub use crate::{form, impl_json, FromForm, Html, Out, Reply, Request, Result, ToJson, Upload};
}
