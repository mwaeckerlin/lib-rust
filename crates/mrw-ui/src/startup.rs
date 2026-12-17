use crate::text::t;
use leptos::prelude::*;

pub fn show(visible: Signal<bool>, failure: Signal<Option<String>>) {
    Effect::new(move |_| {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else { return };
        let Some(shell) = document.get_element_by_id("startup") else { return };
        if !visible.get() {
            let _ = shell.set_attribute("hidden", "");
            return;
        }
        let _ = shell.remove_attribute("hidden");
        if let Some(status) = document.get_element_by_id("startup-status") {
            let (state, role, label) = match failure.get() {
                Some(failure) => ("failed", "alert", failure),
                None => ("loading", "status", t("app.starting")),
            };
            let _ = shell.set_attribute("data-state", state);
            let _ = status.set_attribute("role", role);
            status.set_text_content(Some(&label));
        }
        if let Ok(Some(retry)) = shell.query_selector("button") {
            retry.set_text_content(Some(&t("ui.view.retry")));
        }
    });
}
/// Sends errors from a browser build to its developer console.
pub fn install_console_panic_hook() {
    std::panic::set_hook(Box::new(|info| log_error(&info.to_string())));
}

#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(message: &str);
}
