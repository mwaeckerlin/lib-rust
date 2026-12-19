use std::collections::BTreeMap;
use std::sync::OnceLock;

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;
use sha2::{Digest, Sha256};

const INDEX: &str = include_str!("startup.html");
const PANEL: &str = include_str!("startup-panel.html");
const BOOT: &str = include_str!("boot.js");

/// Browser entry point for loading a JavaScript module with optional WebAssembly.
pub const SCRIPT: &[u8] = BOOT.as_bytes();

pub(crate) fn script_source() -> &'static str {
    static SOURCE: OnceLock<String> = OnceLock::new();
    SOURCE.get_or_init(|| format!("'sha256-{}'", STANDARD.encode(Sha256::digest(SCRIPT))))
}

/// Application assets and language preferences for the shared startup panel.
pub struct Panel<'a> {
    pub brand: &'a str,
    pub icon: &'a str,
    pub language_key: &'a str,
    pub default_language: &'a str,
    pub browser_languages: bool,
    pub entry: &'a str,
    pub wasm: Option<&'a str>,
}

impl Panel<'_> {
    /// Render the startup panel and its translations for insertion into a page body.
    pub fn render<Language: Copy>(
        &self,
        languages: impl IntoIterator<Item = (&'static str, Language)>,
        translate: impl Fn(Language, &str) -> String,
    ) -> String {
        let labels = languages.into_iter().map(|(code, lang)| (code, json!({
            "loading": translate(lang, "app.starting"),
            "failed": translate(lang, "app.start_failed"),
            "retry": translate(lang, "ui.view.retry"),
        }))).collect::<BTreeMap<_, _>>();
        PANEL
            .replace("__BRAND__", &escape(self.brand))
            .replace("__ICON__", &escape(self.icon))
            .replace("__LANGUAGE_KEY__", &escape(self.language_key))
            .replace("__DEFAULT_LANGUAGE__", &escape(self.default_language))
            .replace("__BROWSER_LANGUAGES__", if self.browser_languages { "true" } else { "false" })
            .replace("__ENTRY__", &escape(self.entry))
            .replace("__WASM__", &escape(self.wasm.unwrap_or_default()))
            .replace("__STARTUP_LANGUAGES__", &json!(labels).to_string().replace('<', "\\u003c"))
    }
}

pub fn asset<Language: Copy>(
    path: &str,
    base: &str,
    brand: &str,
    icon: &str,
    language_key: &str,
    languages: impl IntoIterator<Item = (&'static str, Language)>,
    translate: impl Fn(Language, &str) -> String,
) -> Option<(&'static str, Vec<u8>)> {
    if path == "ui-kit.css" {
        return Some(("ui-kit.css", mrw_assets::STYLE.as_bytes().to_vec()));
    }
    if path == "boot.js" {
        return Some(("boot.js", SCRIPT.to_vec()));
    }
    if path != "index.html" && path != base.trim_start_matches('/') && path.contains('.') {
        return None;
    }
    let panel = Panel {
        brand, icon, language_key, default_language: "de", browser_languages: true,
        entry: "./pkg/frontend.js", wasm: Some("./pkg/frontend_bg.wasm"),
    }.render(languages, translate);
    let html = INDEX
        .replace("__BOOT_SCRIPT__", BOOT)
        .replace("__BASE__", &escape(base))
        .replace("__BRAND__", &escape(brand))
        .replace("__ICON__", &escape(icon))
        .replace("__STARTUP_PANEL__", &panel);
    Some(("index.html", html.into_bytes()))
}

pub(crate) fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Escapes a value for insertion into a quoted HTML attribute.
pub fn escape_attribute(value: &str) -> String {
    escape(value).replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::{Panel, asset};

    #[test]
    fn serves_startup_at_the_root_of_a_dotted_base_path() {
        let read = |path| asset(path, "/pool.v1/", "VistaPool", "mrw-pool.png", "pool.language",
            [("de", ())], |(), key| key.to_owned());
        let (name, body) = read("pool.v1/").expect("the app root serves the startup page");
        assert_eq!(name, "index.html");
        let body = String::from_utf8(body).unwrap();
        assert!(body.contains(r#"<base href="/pool.v1/">"#));
        assert!(body.contains(r#"src="mrw-pool.png""#));
        assert!(body.contains(r#"data-wasm="./pkg/frontend_bg.wasm""#));
        let module = body.split_once(r#"<script type="module">"#).unwrap().1.split_once("</script>").unwrap().0;
        assert_eq!(module.as_bytes(), super::SCRIPT);
        let policy = crate::response::live_content_security_policy("");
        assert!(policy.to_str().unwrap().contains(super::script_source()));
        assert!(!body.contains(r#"src="boot.js""#));
        assert_eq!(read("system").unwrap().1, body.into_bytes());
        let ui_css = read("ui-kit.css").unwrap().1;
        assert_eq!(ui_css, mrw_assets::STYLE.as_bytes());
        let ui_css = String::from_utf8(ui_css).unwrap();
        assert!(ui_css.contains(mrw_assets::APP_LAYOUT));
        assert!(ui_css.ends_with(mrw_assets::MESSAGE_LAYOUT));
        assert!(read("missing.asset").is_none());
    }

    #[test]
    fn embeds_the_panel_with_a_javascript_entry_and_locale() {
        let html = Panel {
            brand: "Tasks & lists",
            icon: "/todo/icon.png",
            language_key: "todo.language",
            default_language: "en",
            browser_languages: false,
            entry: "/todo/assets/main.js",
            wasm: None,
        }.render([("en", ())], |(), _| "</script>".to_owned());

        assert!(html.contains("Tasks &amp; lists"));
        assert!(html.contains(r#"data-default-language="en""#));
        assert!(html.contains(r#"data-browser-languages="false""#));
        assert!(html.contains(r#"data-entry="/todo/assets/main.js" data-wasm="""#));
        assert!(html.contains(r#"\u003c/script>"#));
    }
}
