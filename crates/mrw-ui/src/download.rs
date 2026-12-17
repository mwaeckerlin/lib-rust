use leptos::prelude::*;

#[component]
pub fn DownloadPanel(
    title: Signal<String>,
    heading: &'static str,
    busy: Signal<bool>,
    choices: AnyView,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="export" aria-labelledby=heading>
            <crate::board::CardTitle level=crate::board::CardTitleLevel::Section id=heading>{move || title.get()}</crate::board::CardTitle>
            <div class="export-form">
                <div class="export-choices">
                    <fieldset class="choices" aria-labelledby=heading disabled=move || busy.get()>{choices}</fieldset>
                </div>
                {children()}
            </div>
        </section>
    }
}

#[component]
pub fn DownloadFormat(text: Signal<String>) -> impl IntoView {
    view! { <p data-export="format">{move || crate::text::abbreviated(&text.get())}</p> }
}

#[component]
pub fn DownloadUnavailable(text: String) -> impl IntoView {
    view! { <p class="message info" data-export="needs-database">{crate::text::abbreviated(&text)}</p> }
}

#[component]
pub fn DownloadFile(href: String, label: String, name: String, on_retrieve: Callback<()>) -> impl IntoView {
    view! {
        <a class="export-retrieve" data-export="retrieve" href=href download="" on:click=move |_| on_retrieve.run(())>
            {label} " " {name}
        </a>
    }
}

#[component]
pub fn DownloadFailed(text: String) -> impl IntoView {
    view! { <p class="message error" role="alert" data-export="failed">{text}</p> }
}

#[component]
pub fn DownloadChoice(
    key: &'static str,
    label: ViewFn,
    selected: Signal<bool>,
    disabled: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    view! {
        <label>
            <input type="checkbox" data-export-choice=key prop:checked=move || selected.get()
                disabled=move || disabled.get() on:change=move |event| on_change.run(event_target_checked(&event)) />
            <span>{label.run()}</span>
        </label>
    }
}

#[component]
pub fn DownloadActions(
    label: Signal<String>,
    empty_label: Signal<String>,
    has_selection: Signal<bool>,
    busy: Signal<bool>,
    on_download: Callback<()>,
) -> impl IntoView {
    let actions = NodeRef::<leptos::html::Div>::new();
    let pressed = StoredValue::new(None::<i32>);
    // Keep the native button at the press position while neighbouring content changes height.
    let hold_button = move |event: web_sys::PointerEvent| {
        if !event.is_primary() || event.button() != 0 { return; }
        let Some(row) = actions.get_untracked() else { return };
        let Some(button) = row.first_element_child() else { return };
        if button.has_attribute("disabled") { return; }
        let bounds = button.get_bounding_client_rect();
        let style = web_sys::HtmlElement::style(&row);
        for (property, value) in [("--press-left", bounds.x()), ("--press-top", bounds.y()), ("--press-width", bounds.width()), ("--press-height", bounds.height())] {
            let _ = style.set_property(property, &format!("{value}px"));
        }
        pressed.set_value(Some(event.pointer_id()));
        let _ = row.set_attribute("data-pressed", "");
    };
    let release = move || {
        pressed.set_value(None);
        if let Some(row) = actions.get_untracked() { let _ = row.remove_attribute("data-pressed"); }
    };
    let end_pointer = move |event: web_sys::PointerEvent| {
        if pressed.get_value() == Some(event.pointer_id()) { release(); }
    };
    let up = window_event_listener(leptos::ev::pointerup, end_pointer);
    let cancel = window_event_listener(leptos::ev::pointercancel, end_pointer);
    let blur = window_event_listener(leptos::ev::blur, move |_| release());
    on_cleanup(move || { up.remove(); cancel.remove(); blur.remove(); });

    view! {
        <div class="export-actions" node_ref=actions>
            <button type="button" class="button primary" data-export="download" on:pointerdown=hold_button
                on:click=move |_| on_download.run(()) disabled=move || !has_selection.get() || busy.get()
                aria-busy=move || busy.get().to_string()>{move || label.get()}</button>
            {move || (!has_selection.get() && !busy.get()).then(|| view! { <span data-export="empty">{empty_label.get()}</span> })}
        </div>
    }
}

#[component]
pub fn DownloadMeter(
    phase: Signal<Option<String>>,
    busy: Signal<bool>,
    show_progress: Signal<bool>,
    count: Signal<String>,
    total: Signal<Option<u64>>,
    completed: Signal<Option<u64>>,
    phase_id: &'static str,
) -> impl IntoView {
    view! {
        <div class="export-meter" data-export=move || phase.get().map(|_| if busy.get() { "preparing" } else { "result" })>
            <span id=phase_id class="export-phase" role="status" aria-live="polite" aria-atomic="true">
                {move || phase.get().unwrap_or_default()}
            </span>
            <span class="export-count">{move || count.get()}</span>
            <progress tabindex="0" aria-labelledby=phase_id hidden=move || !show_progress.get()
                aria-valuetext=move || { let text = count.get(); (!text.is_empty()).then_some(text) }
                max=move || total.get().unwrap_or(1).to_string()
                value=move || completed.get().map(|value| value.to_string())></progress>
        </div>
    }
}
