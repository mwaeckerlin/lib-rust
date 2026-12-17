//! A browser view of a local OpenAPI description and its authenticated request form.

const PAGE: &str = include_str!("api-reference.html");
pub const SCRIPT: &str = include_str!("api-reference.js");

pub struct Reference<'a> {
    pub base: &'a str,
    pub title: &'a str,
    pub intro: &'a str,
    pub spec: &'a str,
    pub session: &'a str,
    pub initial_path: &'a str,
    pub back: &'a str,
}

/// Renders the documentation shell. Paths are relative to the application base.
pub fn page(reference: Reference<'_>) -> String {
    let source = PAGE.split("__");
    let mut html = String::with_capacity(PAGE.len());
    for (index, text) in source.enumerate() {
        if index % 2 == 0 {
            html.push_str(text);
        } else {
            let value = match text {
                "BASE" => reference.base,
                "TITLE" => reference.title,
                "INTRO" => reference.intro,
                "SPEC" => reference.spec,
                "SESSION" => reference.session,
                "PATH" => reference.initial_path,
                "BACK" => reference.back,
                _ => unreachable!("unknown OpenAPI document template field"),
            };
            html.push_str(&crate::startup::escape(value));
        }
    }
    html
}
