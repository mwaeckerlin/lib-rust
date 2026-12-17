//! Browser assets compiled into any application that serves the shared interface.

/// Theme and component styles for the shared interface.
pub const STYLE: &str = concat!(include_str!("../ui-kit.css"), "\n", include_str!("../forms-and-reports.css"));

/// Resolves a shared stylesheet to the bytes the server should publish.
pub fn stylesheet(name: &str) -> Option<&'static str> {
    match name {
        "ui-kit.css" => Some(STYLE),
        "workspace.css" => Some(include_str!("../workspace.css")),
        "api-reference.css" => Some(include_str!("../api-reference.css")),
        _ => None,
    }
}
