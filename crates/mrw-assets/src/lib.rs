//! Browser assets compiled into any application that serves the shared interface.

pub mod color;
pub mod text;

/// Theme and component styles for the shared interface.
pub const STYLE: &str = concat!(
    include_str!("../ui-kit.css"), "\n",
    include_str!("../forms-and-reports.css"), "\n",
    include_str!("../app-layout.css"), "\n",
    include_str!("../messages.css"),
);

/// Keeps the application frame in the viewport while its content scrolls.
pub const APP_LAYOUT: &str = include_str!("../app-layout.css");

/// Intrinsic width and wrapping for notices in an application's stylesheet.
pub const MESSAGE_LAYOUT: &str = include_str!("../messages.css");

/// Adds the shared layout rules when an application serves the UI stylesheet separately.
pub fn add_layout(name: &str, data: &mut Vec<u8>) {
    if name == "ui-kit.css" {
        data.push(b'\n');
        data.extend_from_slice(APP_LAYOUT.as_bytes());
    }
    add_message_layout(name, data);
}

/// Adds the shared message rules when an application serves the UI stylesheet separately.
pub fn add_message_layout(name: &str, data: &mut Vec<u8>) {
    if name == "ui-kit.css" {
        data.push(b'\n');
        data.extend_from_slice(MESSAGE_LAYOUT.as_bytes());
    }
}

/// Resolves a shared stylesheet to the bytes the server should publish.
pub fn stylesheet(name: &str) -> Option<&'static str> {
    match name {
        "ui-kit.css" => Some(STYLE),
        "workspace.css" => Some(include_str!("../workspace.css")),
        "api-reference.css" => Some(include_str!("../api-reference.css")),
        "messages.css" => Some(MESSAGE_LAYOUT),
        _ => None,
    }
}
