//! Startup assets and read-only WebSockets for Axum applications.
//!
//! ```
//! let asset = mrw_web::startup::asset(
//!     "index.html", "/pool/", "VistaPool", "pool.png", "pool.language",
//!     [("de", ())], |(), key| key.to_owned(),
//! );
//! let (name, body) = asset.expect("the startup page is available");
//! assert_eq!(name, "index.html");
//! let html = String::from_utf8(body).unwrap();
//! assert!(html.contains(r#"<base href="/pool/">"#));
//! ```

pub use live_server::*;
