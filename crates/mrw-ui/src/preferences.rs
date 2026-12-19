use crate::board::EditableTitle;
use leptos::attr::any_attribute::AnyAttribute;
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn EditableUnitHeading(value: Signal<String>, on_save: Callback<String>) -> impl IntoView {
    view! { <h1 class="unit-title"><EditableTitle value=value save=on_save /></h1> }
}

/// Saves text after the configured delay and flushes the draft when the field loses focus.
#[component]
pub fn DeviceNameField(
    key: String,
    value: Signal<String>,
    placeholder: Signal<String>,
    label: Signal<String>,
    delay: Duration,
    on_save: Callback<String>,
) -> impl IntoView {
    let field = NodeRef::<leptos::html::Input>::new();
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let focused = RwSignal::new(false);
    let cancel = move || {
        if let Some(Some(handle)) = timer.try_get_value() { handle.clear(); }
        let _ = timer.try_set_value(None);
    };
    on_cleanup(cancel);
    let flush = move || {
        if let Some(input) = field.get_untracked() {
            on_save.run(input.value().trim().to_owned());
        }
    };
    Effect::new(move |_| {
        let saved = value.get();
        if let Some(input) = field.get() && !focused.get_untracked() && input.value() != saved {
            input.set_value(&saved);
        }
    });
    view! {
        <label>{move || label.get()}
            <input type="text" data-unit-name=key node_ref=field placeholder=move || placeholder.get()
                on:focus=move |_| focused.set(true)
                on:input=move |_| {
                    cancel();
                    timer.set_value(set_timeout_with_handle(flush, delay).ok());
                }
                on:blur=move |_| { cancel(); flush(); focused.set(false); }
                on:keydown=move |event| {
                    if event.key() == "Enter" {
                        event.prevent_default();
                        if let Some(input) = field.get_untracked() { let _ = input.blur(); }
                    }
                } />
        </label>
    }
}

#[component]
pub fn PreferenceGroup(title: Signal<String>, #[prop(optional)] attributes: Vec<AnyAttribute>, #[prop(optional)] disabled: Signal<bool>, children: Children) -> impl IntoView {
    view! { <fieldset disabled=move || disabled.get() {..attributes}><legend>{move || title.get()}</legend>{children()}</fieldset> }
}

#[component]
pub fn DevicePreferences(
    heading_id: &'static str,
    heading: AnyView,
    enabled: AnyView,
    disabled: Option<AnyView>,
    disabled_title: String,
) -> impl IntoView {
    view! {
        <section class="source-preferences" aria-labelledby=heading_id
            on:change=|event| event.stop_propagation() on:input=|event| event.stop_propagation()>
            <header class="with-help">{heading}</header>
            <div class="settings-columns">{enabled}</div>
            {disabled.map(|fields| view! {
                <details class="collapsed-settings">
                    <summary>{disabled_title}</summary>
                    <div>{fields}</div>
                </details>
            })}
        </section>
    }
}
