use crate::text::{t, tf};
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::JsValue;

#[component]
pub fn WriteOutcome(confirmed: bool, text: String, #[prop(optional_no_strip)] audit: Option<String>) -> impl IntoView {
    let class = if confirmed { "write-outcome message success" } else { "write-outcome message warning" };
    view! {
        <p class=class role="status">{text}</p>
        {audit.map(|text| view! { <p class="write-audit message warning" role="status">{text}</p> })}
    }
}

/// The result of reading a value back after a successful write.
pub enum ReadBack {
    Confirmed(String),
    Differs(String),
    Failed(Option<String>),
}

#[component]
pub fn WriteReadBack(result: ReadBack, #[prop(optional_no_strip)] audit: Option<String>) -> impl IntoView {
    let confirmed = matches!(&result, ReadBack::Confirmed(_));
    let text = match result {
        ReadBack::Confirmed(value) => tf("edit.confirmed", &[("value", value)]),
        ReadBack::Differs(value) => tf("edit.differs", &[("value", value)]),
        ReadBack::Failed(Some(reason)) => tf("edit.readback_failed", &[("reason", reason)]),
        ReadBack::Failed(None) => t("edit.readback_failed_plain"),
    };
    view! { <WriteOutcome confirmed=confirmed text=text audit=audit /> }
}

#[component]
pub fn WriteRefusal(text: String) -> impl IntoView {
    view! { <p class="message error" role="alert">{text}</p> }
}

#[component]
pub fn ReadingTime(at: f64, #[prop(optional)] label: Option<Signal<String>>) -> impl IntoView {
    let label = label.unwrap_or_else(|| Signal::derive(move || tf("value.last_read", &[("time", crate::format::date_time(at))])));
    let iso: String = js_sys::Date::new(&JsValue::from_f64(at * 1000.0)).to_iso_string().into();
    view! { <time class="read-at" datetime=iso>{move || label.get()}</time> }
}

#[component]
pub fn ReadingAge(at: f64, label: Callback<f64, String>) -> impl IntoView {
    let now = RwSignal::new(crate::format::now_seconds());
    if let Ok(timer) = set_interval_with_handle(move || { let _ = now.try_set(crate::format::now_seconds()); }, Duration::from_secs(30)) {
        on_cleanup(move || timer.clear());
    }
    view! { <span class="age">{move || label.run(now.get() - at)}</span> }
}

#[component]
pub fn ReadingCells(text: String, #[prop(optional_no_strip)] unit: Option<String>) -> impl IntoView {
    match unit {
        Some(unit) => view! {
            <span class="num">{text}</span>
            {(!unit.is_empty()).then(|| view! { " " <span class="unit">{unit}</span> })}
        }.into_any(),
        None => view! { <span class="text">{text}</span> }.into_any(),
    }
}

#[component]
pub fn ReadingValue(
    state: &'static str,
    #[prop(optional_no_strip)] diagnostic: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let diagnosed = diagnostic.is_some();
    view! {
        {diagnostic}
        <span class="reading" class:diagnosed=diagnosed data-state=state>{children()}</span>
    }
}

#[component]
pub fn StaleReadingValue(
    at: f64,
    #[prop(optional_no_strip)] diagnostic: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let diagnosed = diagnostic.is_some();
    view! {
        <ReadingValue state="stale" diagnostic=diagnostic>{children()}</ReadingValue>
        <ReadingTime at=at />
        {diagnosed.then(|| view! { <ReadingAge at=at label=Callback::new(crate::format::age_text) /> })}
    }
}

#[component]
pub fn UnavailableReading(text: String) -> impl IntoView {
    view! { <span class="unavailable" data-state="unavailable">{text}</span> }
}

#[component]
pub fn LoadingReading(text: String) -> impl IntoView {
    view! { <span class="loading" data-state="loading">{text}</span> }
}

pub enum HelpTarget {
    Page(String),
    Datapoint(String),
}

#[component]
pub fn HelpLink(href: String, target: HelpTarget, on_follow: Callback<MouseEvent>, children: Children) -> impl IntoView {
    let (page, datapoint) = match target {
        HelpTarget::Page(page) => (Some(page), None),
        HelpTarget::Datapoint(id) => (None, Some(id)),
    };
    view! {
        <a href=href data-page=page data-datapoint=datapoint on:click=move |event| on_follow.run(event)>{children()}</a>
    }
}

#[component]
pub fn LevelSwitchNotice(message: Signal<String>, label: Signal<String>, on_switch: Callback<()>) -> impl IntoView {
    view! {
        <p class="level-note">{move || message.get()}</p>
        <button type="button" class="primary" data-popover-focus="true" on:click=move |_| on_switch.run(())>{move || label.get()}</button>
    }
}
