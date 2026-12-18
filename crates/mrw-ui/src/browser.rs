//! Browser bindings for rendering the same widgets from a JavaScript application.

use crate::header::{Header, NavEntry, NavLink, Status, StatusGroup, StatusRow};
use crate::icons::Icon;
use crate::text::{self, Language};
use leptos::prelude::*;
use serde::Deserialize;
use std::fmt::Write;
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum LinkIcon {
    Overview,
    Layers,
    List,
    Calendar,
    History,
    Account,
    Settings,
    External,
    Info,
}

#[derive(Deserialize)]
struct Link {
    label: String,
    href: String,
    icon: LinkIcon,
}

impl Link {
    fn view(&self) -> NavLink {
        let icon = match self.icon {
            LinkIcon::Overview => Icon::Overview,
            LinkIcon::Layers => Icon::Parts,
            LinkIcon::List => Icon::Table,
            LinkIcon::Calendar => Icon::Calendar,
            LinkIcon::History => Icon::Changes,
            LinkIcon::Account => Icon::Account,
            LinkIcon::Settings => Icon::Settings,
            LinkIcon::External => Icon::ExternalLink,
            LinkIcon::Info => Icon::System,
        };
        NavLink { label: self.label.clone(), href: self.href.clone(), icon }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum State {
    Ok,
    Info,
    Loading,
    Warning,
    Error,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HeaderData {
    brand: String,
    user: String,
    current: String,
    navigation: Vec<Link>,
    account: Vec<Link>,
    state: State,
    status: String,
    palette: Option<Palette>,
}

#[derive(Deserialize)]
struct Palette {
    border_color: String,
    statuses: Vec<PaletteStatus>,
    priorities: Vec<PalettePriority>,
}

#[derive(Deserialize)]
struct PaletteStatus {
    id: String,
    color: String,
}

#[derive(Deserialize)]
struct PalettePriority {
    code: String,
    border_width: f64,
}

fn foreground(color: u32) -> &'static str {
    let luminance = [(16, 0.2126), (8, 0.7152), (0, 0.0722)].into_iter().map(|(shift, weight)| {
        let value = f64::from((color >> shift) & 255) / 255.0;
        let channel = if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) };
        channel * weight
    }).sum::<f64>();
    if luminance > 0.179 { "#111111" } else { "#ffffff" }
}

fn selector_key(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

impl Palette {
    fn stylesheet(&self) -> String {
        let border = mrw_assets::color::parse_hex_rgb(&self.border_color).map_or("var(--line)", |_| self.border_color.as_str());
        let mut css = format!("[data-item-style]{{--item-fill:var(--surface);--item-ink:var(--text);--item-border:{border};--item-border-width:.05625rem}}");
        for status in &self.statuses {
            if let Some(color) = mrw_assets::color::parse_hex_rgb(&status.color).filter(|_| selector_key(&status.id)) {
                let _ = write!(css, "[data-item-style][data-status=\"{}\"]{{--item-fill:{};--item-ink:{}}}", status.id, status.color, foreground(color));
            }
        }
        for priority in &self.priorities {
            if selector_key(&priority.code) && priority.border_width.is_finite() && priority.border_width >= 0.0 {
                let _ = write!(css, "[data-item-style][data-priority=\"{}\"]{{--item-border-width:{}rem}}", priority.code, priority.border_width / 16.0);
            }
        }
        css
    }
}

impl HeaderData {
    fn status(&self) -> Status {
        let state = match self.state {
            State::Ok => "ok", State::Info => "info", State::Loading => "loading",
            State::Warning => "warning", State::Error => "error",
        };
        Status {
            state,
            text: self.status.clone(),
            groups: vec![StatusGroup { title: text::t("ui.status.short"), rows: vec![StatusRow { state, text: self.status.clone() }] }],
            ..Status::default()
        }
    }
}

fn browser_text(language: &str, key: &str, args: &[(&str, String)]) -> String {
    const KEYS: [&str; 6] = [
        "ui.nav.account", "ui.nav.label", "ui.nav.language",
        "ui.nav.logout", "ui.nav.menu", "ui.status.short",
    ];
    let words = match language {
        "de" => ["Konto", "Hauptnavigation", "Sprache", "Abmelden", "Menü", "Status"],
        "fr" => ["Compte", "Navigation principale", "Langue", "Se déconnecter", "Menu", "État"],
        "it" => ["Account", "Navigazione principale", "Lingua", "Esci", "Menu", "Stato"],
        _ => ["Account", "Main navigation", "Language", "Sign out", "Menu", "Status"],
    };
    if key == "ui.status.label" {
        return args.iter().find(|(key, _)| *key == "state").map_or_else(|| words[5].into(), |(_, state)| state.clone());
    }
    KEYS.iter().position(|entry| *entry == key).map_or(key, |index| words[index]).into()
}

/// Owns a header mounted by a JavaScript application. Freeing it unmounts the view.
#[wasm_bindgen]
pub struct BrowserHeader {
    data: ArcRwSignal<HeaderData>,
    _mount: Box<dyn std::any::Any>,
}

#[wasm_bindgen]
impl BrowserHeader {
    pub fn update(&self, data: &str) -> Result<(), JsValue> {
        self.data.set(serde_json::from_str(data).map_err(|error| JsValue::from_str(&error.to_string()))?);
        Ok(())
    }
}

/// Renders `Header` and an account sign-out action in a JavaScript application's host element.
#[wasm_bindgen]
pub fn mount_header(
    host: web_sys::HtmlElement,
    home: String,
    brand_image: String,
    data: &str,
    logout: js_sys::Function,
    language: Option<String>,
    language_changed: Option<js_sys::Function>,
) -> Result<BrowserHeader, JsValue> {
    let data = ArcRwSignal::new(serde_json::from_str::<HeaderData>(data)
        .map_err(|error| JsValue::from_str(&error.to_string()))?);
    let state = data.clone();
    let mount = leptos::mount::mount_to(host, move || {
        let language_settings = language_changed.is_some();
        let languages = if language_settings { text::LANGUAGES_CH.to_vec() } else {
            vec![Language { code: "en", locale: "en", name: "English" }]
        };
        text::install(languages, browser_text, "mrw-ui.language");
        if language_settings {
            let initial = language.as_deref().filter(|code| text::LANGUAGES_CH.iter().any(|language| language.code == *code));
            text::set_language(initial.unwrap_or("en"));
            let notify = StoredValue::new_local(language_changed);
            Effect::new(move |_| {
                let code = text::language();
                notify.with_value(|call| {
                    if let Some(call) = call {
                        let _ = call.call1(&JsValue::UNDEFINED, &JsValue::from_str(&code));
                    }
                });
            });
        }
        let logout = StoredValue::new_local(logout);
        let current = state.clone();
        let navigation = state.clone();
        let account = state.clone();
        let status = state.clone();
        let user = state.clone();
        let palette = state.clone();
        view! {
            <Header brand=Signal::derive(move || state.with(|data| data.brand.clone())) brand_image=brand_image home=home
                nav=Signal::derive(move || navigation.with(|data| data.navigation.iter().map(|link| NavEntry::Link(link.view())).collect()))
                account_links=Signal::derive(move || account.with(|data| data.account.iter().map(Link::view).collect()))
                is_current=Callback::new(move |href: String| current.with(|data| data.current == href))
                status=Signal::derive(move || status.with(HeaderData::status))
                user=Signal::derive(move || user.with(|data| data.user.clone()))
                language_settings=language_settings display_settings=false
                on_logout=Callback::new(move |()| { logout.with_value(|call| { let _ = call.call0(&JsValue::UNDEFINED); }); }) />
            <style>{move || palette.with(|data| data.palette.as_ref().map(Palette::stylesheet).unwrap_or_default())}</style>
        }
    });
    Ok(BrowserHeader { data, _mount: Box::new(mount) })
}

#[cfg(test)]
mod tests {
    use super::browser_text;

    #[test]
    fn the_browser_header_translates_the_account_controls() {
        for (language, title, logout) in [
            ("en", "Language", "Sign out"),
            ("de", "Sprache", "Abmelden"),
            ("fr", "Langue", "Se déconnecter"),
            ("it", "Lingua", "Esci"),
        ] {
            assert_eq!(browser_text(language, "ui.nav.language", &[]), title);
            assert_eq!(browser_text(language, "ui.nav.logout", &[]), logout);
            assert_eq!(
                browser_text(language, "ui.status.label", &[("state", "Live".to_owned())]),
                "Live",
            );
        }
    }
}
